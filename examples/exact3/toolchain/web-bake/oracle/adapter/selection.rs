use exact_web_bake::{k, Refusal, Work};
use std::{
    collections::BTreeSet,
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};
const DISPATCH: &str = "web.rust-bake-dispatch";
fn build_error(e: impl std::fmt::Display) -> Refusal {
    Refusal::new(
        "web.rust-bake-build",
        format!("Cannot build the selected Wasm module: {e}"),
    )
}
fn run(cmd: &mut Command) -> Result<Vec<u8>, Refusal> {
    let o = cmd.output().map_err(build_error)?;
    if !o.status.success() {
        return Err(build_error(String::from_utf8_lossy(&o.stderr).trim()));
    }
    Ok(o.stdout)
}
enum Compiler {
    Checkout,
    Packed { bin: PathBuf, evaluator: PathBuf },
}
impl Compiler {
    fn locate() -> Result<Self, Refusal> {
        let Some(bin) = env::var_os("EXACT_WEB_BAKE_RUST_BIN") else {
            return Ok(Self::Checkout);
        };
        let exe = env::current_exe().map_err(build_error)?;
        let evaluator = exe
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| build_error("the evaluator is missing its toolchain directory"))?;
        Ok(Self::Packed {
            bin: bin.into(),
            evaluator: evaluator.into(),
        })
    }
    fn cargo(&self) -> Command {
        match self {
            Self::Checkout => Command::new("cargo"),
            Self::Packed { bin, .. } => {
                let mut cmd = Command::new(bin.join(format!("cargo{}", env::consts::EXE_SUFFIX)));
                cmd.env(
                    "RUSTC",
                    bin.join(format!("rustc{}", env::consts::EXE_SUFFIX)),
                )
                .env("CARGO_NET_OFFLINE", "true")
                .env_remove("RUSTC_WRAPPER")
                .env_remove("RUSTC_WORKSPACE_WRAPPER");
                cmd
            }
        }
    }
    fn wasm_command(&self, root: &Path, directory: &Path, target: &Path) -> Command {
        let raw = directory.to_str().unwrap();
        let base = k::wb_relative(root.to_str().unwrap().as_bytes(), raw.as_bytes()).unwrap();
        let dir = Path::new(&raw[base as usize..]);
        let mut c = self.cargo();
        let verb = if matches!(self, Self::Packed { .. }) {
            "rustc"
        } else {
            "build"
        };
        c.current_dir(root)
            .args([
                verb,
                "--release",
                "--target",
                "wasm32-unknown-unknown",
                "--manifest-path",
            ])
            .arg(dir.join("Cargo.toml"))
            .env("CARGO_TARGET_DIR", target)
            .env("CARGO_INCREMENTAL", "0")
            .env_remove("RUSTFLAGS")
            .env(
                "CARGO_ENCODED_RUSTFLAGS",
                format!(
                    "-C\x1flink-arg=--max-memory=67108864\x1f-C\x1flink-arg={}",
                    directory.join("guest.o").display()
                ),
            );
        if let Self::Packed { evaluator, .. } = self {
            let libs = evaluator.join("lib/wasm32-unknown-unknown");
            c.args(["--", "--extern"])
                .arg(format!(
                    "exact_plan={}",
                    libs.join("libexact_plan.rlib").display()
                ))
                .arg("-L")
                .arg(libs);
            #[cfg(windows)]
            c.arg("--sysroot").arg(evaluator);
        }
        c
    }
    fn metadata(&self, path: &Path) -> Result<Vec<u8>, Refusal> {
        run(self
            .cargo()
            .args([
                "metadata",
                "--no-deps",
                "--format-version=1",
                "--manifest-path",
            ])
            .arg(path))
    }
}
fn find(s: &[u8], name: &str, alias: &str, mode: u32) -> Result<(String, String), Refusal> {
    let (mut a, mut b, mut lens) = (vec![0; s.len()], vec![0; s.len()], [0; 2]);
    let code = k::wb_metadata(
        s,
        name.as_bytes(),
        alias.as_bytes(),
        mode,
        &mut a,
        &mut b,
        &mut lens,
    )
    .unwrap();
    let detail = match code {
        0 => {
            a.truncate(lens[0] as usize);
            b.truncate(lens[1] as usize);
            return Ok((String::from_utf8(a).unwrap(), String::from_utf8(b).unwrap()));
        }
        2 if mode == 1 => "Cargo metadata has no selected data dependency".into(),
        2 => format!("No Cargo package named {name}"),
        3 => format!("No data crate named {alias}"),
        4 => "The data dependency must be inside the app".into(),
        5 => format!("{name} has no library entry"),
        _ => return Err(build_error("invalid Cargo metadata")),
    };
    Err(Refusal::new(DISPATCH, detail))
}
fn read_entry(path: &str, app: &Path) -> Result<Vec<u8>, Refusal> {
    let path = Path::new(path).canonicalize().map_err(build_error)?;
    if !path.starts_with(app) {
        return Err(Refusal::new(
            DISPATCH,
            "The selected Rust library must be inside the app",
        ));
    }
    fs::read(path).map_err(build_error)
}
fn dispatch(code: u32, method: &[u8]) -> Refusal {
    let mut dst = vec![0; method.len() + 256];
    let n = k::wb_dispatch(code, method, &mut dst).unwrap();
    dst.truncate(n as usize);
    Refusal::new(DISPATCH, String::from_utf8(dst).unwrap())
}
pub fn names_bytes(names: &BTreeSet<String>) -> Vec<u8> {
    names.iter().flat_map(|s| s.bytes().chain([0])).collect()
}
fn select(
    compiler: &Compiler,
    app: &Path,
    package: &str,
    names: &BTreeSet<String>,
) -> Result<(Vec<u8>, String), Refusal> {
    let manifest = std::iter::once(app.join("rust/Cargo.toml"))
        .chain(app.ancestors().map(|d| d.join("Cargo.toml")))
        .find(|p| p.is_file())
        .ok_or_else(|| Refusal::new(DISPATCH, "No Cargo manifest declares the Rust module"))?;
    let tree = compiler.metadata(&manifest)?;
    let (path, mut edition) = find(&tree, package, "", 0)?;
    let entry = read_entry(&path, app)?;
    let mut a = [0; 4];
    let code = k::wb_export_type(&entry, &mut a).unwrap();
    if code != 0 {
        return Err(dispatch(code, &[]));
    }
    let alias = std::str::from_utf8(&entry[a[0] as usize..a[1] as usize]).unwrap();
    let ty = &entry[a[2] as usize..a[3] as usize];
    let data;
    let file = if alias.is_empty() {
        &entry
    } else {
        let (name, path) = find(&tree, package, alias, 2)?;
        if !Path::new(&path).starts_with(app) {
            return Err(Refusal::new(
                DISPATCH,
                "The data dependency must be inside the app",
            ));
        }
        let metadata = compiler.metadata(&Path::new(&path).join("Cargo.toml"))?;
        let (lib, ed) = find(&metadata, &name, "", 1)?;
        edition = ed;
        data = read_entry(&lib, app)?;
        &data
    };
    let mut out = vec![0; file.len() * 4 + 2048];
    let mut info = [0; 4];
    let names = names_bytes(names);
    let status = k::wb_project(file, ty, &names, &mut out, &mut info).unwrap();
    if status != 0 {
        let method = if status == 10 {
            &file[info[2] as usize..info[3] as usize]
        } else {
            &[]
        };
        let src = names[info[1] as usize..].split(|x| *x == 0).next().unwrap();
        return Err(dispatch(status, method).at(std::str::from_utf8(src).unwrap()));
    }
    out.truncate(info[0] as usize);
    Ok((out, edition))
}
fn lock_artifact(cache: &Path) -> io::Result<fs::File> {
    let file = fs::File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(cache.join(".lock"))?;
    file.lock()?;
    Ok(file)
}
fn write(path: PathBuf, data: &[u8]) -> io::Result<()> {
    let old = match fs::read(&path) {
        Ok(bytes) => Some(bytes),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    if k::wb_changed(old.is_some(), old.as_deref().unwrap_or_default(), data).unwrap() {
        fs::write(path, data)?
    }
    Ok(())
}
pub fn build(
    app: &Path,
    package: &str,
    names: &BTreeSet<String>,
    work: &Work,
) -> Result<Vec<u8>, Refusal> {
    let compiler = Compiler::locate()?;
    let (source, edition) = select(&compiler, app, package, names)?;
    let packed = matches!(compiler, Compiler::Packed { .. });
    let (root, plan, lock, default) = if packed {
        (
            app.to_owned(),
            PathBuf::new(),
            vec![],
            app.join(".exact/web-bake"),
        )
    } else {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let (plan, workspace) = if let Some(path) = env::var_os("EXACT_WEB_BAKE_PLAN") {
            let path = PathBuf::from(path).canonicalize().map_err(build_error)?;
            let metadata = compiler.metadata(&path.join("Cargo.toml"))?;
            (path, PathBuf::from(find(&metadata, "", "", 3)?.0))
        } else {
            (
                root.join("plan").canonicalize().map_err(build_error)?,
                root.clone(),
            )
        };
        let lock=fs::read(workspace.join("Cargo.lock")).map_err(|e|build_error(format!("Cannot read the plan workspace's Cargo.lock: {e}. Generate that workspace's lockfile and try again")))?;
        (root.clone(), plan, lock, root.join("target/web-bake"))
    };
    let target =
        std::path::absolute(env::var_os("CARGO_TARGET_DIR").map_or(default, PathBuf::from))
            .map_err(build_error)?;
    let guest = include_bytes!("guest.rs").as_slice();
    let obj = include_bytes!(concat!(env!("WB_DIR"), "/guest.o")).as_slice();
    let mut name = [0; 43];
    assert!(k::wb_crate(
        edition.as_bytes(),
        &[guest, obj].concat(),
        &source,
        &mut name
    )
    .unwrap());
    let mut manifest = vec![0; 1024 + plan.as_os_str().len() * 10];
    let n = k::wb_manifest(
        &name,
        edition.as_bytes(),
        plan.to_str().unwrap().as_bytes(),
        &mut manifest,
    )
    .unwrap();
    manifest.truncate(n as usize);
    let mut hash = [0; 64];
    assert!(k::wb_sha(&manifest, &mut hash).unwrap());
    let name = std::str::from_utf8(&name).unwrap();
    let cache = target.join("exact-web-bake").join(name);
    let dir = cache.join(std::str::from_utf8(&hash).unwrap());
    let mut guard = None;
    let mut artifact = vec![];
    let mut step = 0;
    loop {
        let result = match step {
            0 => fs::create_dir_all(&cache),
            1 => lock_artifact(&cache).map(|f| guard = Some(f)),
            2 => fs::create_dir_all(&dir),
            3 => write(dir.join("Cargo.toml"), &manifest),
            4 => write(dir.join("selected.rs"), &source),
            5 => write(dir.join("module.rs"), guest),
            6 => write(dir.join("guest.o"), obj),
            7 => write(dir.join("Cargo.lock"), &lock),
            8 => {
                run(&mut compiler.wasm_command(&root, &dir, &target))?;
                Ok(())
            }
            9 => {
                work.built();
                Ok(())
            }
            10 => fs::read(
                target
                    .join("wasm32-unknown-unknown/release")
                    .join(format!("{name}.wasm")),
            )
            .map(|b| artifact = b),
            11 => {
                drop(guard);
                return Ok(artifact);
            }
            _ => unreachable!(),
        };
        step = k::wb_build(step, packed, result.is_err()).unwrap();
        result.map_err(build_error)?;
    }
}
