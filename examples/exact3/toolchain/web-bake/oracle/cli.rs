// Compile the test's authored input with the real Contract entry point.
// The reference executable produces projected source, manifest and plan.
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
fn lit(b: &[u8]) -> String {
    let mut s = String::from("b\"");
    for x in b {
        s += &format!("\\x{x:02x}");
    }
    s.push('"');
    s
}
fn only_dir(path: PathBuf) -> PathBuf {
    let dirs: Vec<_> = fs::read_dir(path)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    assert_eq!(dirs.len(), 1);
    dirs[0].clone()
}
fn run(bin: &Path, app: &Path, target: &Path, argv: &[&str], input: &[u8]) -> Vec<u8> {
    let mut cmd = Command::new(bin);
    cmd.current_dir(app)
        .env("CARGO_TARGET_DIR", target)
        .arg(argv[0])
        .arg(app)
        .args(&argv[1..]);
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
    result.stdout
}
fn main() {
    let root = PathBuf::from(env::var_os("RUST_TREE").unwrap());
    let tests = root.join("toolchain/web-bake/tests");
    let work = env::current_dir().unwrap();
    let stock =
        PathBuf::from(env::var_os("CARGO_TARGET_DIR").unwrap()).join("debug/exact-web-bake");
    let k = work.join("bake");
    let fixture = root.join("apps/web-fixture/data");
    let src = fs::read_to_string(tests.join("cargo_reuse.rs")).unwrap();
    let data = src
        .split_once("const DATA: &str = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    let manifest = src
        .split_once("r#\"[workspace]")
        .unwrap()
        .1
        .split_once("\"#")
        .unwrap()
        .0;
    let pkg = src
        .split_once("const PACKAGE: &str = \"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    let temp = tempfile::tempdir_in(&work).unwrap();
    let app = temp.path();
    fs::create_dir_all(app.join("rust/src")).unwrap();
    fs::write(
        app.join("rust/Cargo.toml"),
        format!("[workspace]{manifest}"),
    )
    .unwrap();
    let file = app.join("rust/src/lib.rs");
    let entry = app.join("app.contract");
    fs::copy(fixture.join("rust/src/lib.rs"), &file).unwrap();
    fs::copy(fixture.join("app.rust.json"), app.join("app.json")).unwrap();
    fs::write(&entry, data).unwrap();
    let source = fs::read(&file).unwrap();
    let target = work.join("reference-cache");
    let other = work.join("adapter-cache");
    for (bin, path) in [(&stock, &target), (&k, &other)] {
        assert!(run(bin, app, path, &["build"], &[]).is_empty());
    }
    let cache = only_dir(target.join("exact-web-bake"));
    let dir = only_dir(cache.clone());
    let selected = fs::read(dir.join("selected.rs")).unwrap();
    let name = cache.file_name().unwrap().to_str().unwrap();
    let wasm_path = target
        .join("wasm32-unknown-unknown/release")
        .join(format!("{name}.wasm"));
    let wasm = fs::read(&wasm_path).unwrap();
    let digest = format!("{:x}", Sha256::digest(&wasm));
    let plan = root.join("plan").canonicalize().unwrap();
    let text = fs::read_to_string(dir.join("Cargo.toml"))
        .unwrap()
        .replace(&format!("{plan:?}"), "\"plan\"");
    let abi = fs::read(root.join("toolchain/web-bake/src/wasm_abi.rs")).unwrap();
    println!("pub fn test_wb_fixture() -> bool:\n\treturn wb_fixture(src: {}, app: {}, pkg: {}, expected: {}, abi: {}, name: {}, manifest: {})",
        lit(&source),lit(&fs::read(app.join("app.json")).unwrap()),lit(pkg.as_bytes()),lit(&selected),lit(&abi),lit(name.as_bytes()),lit(text.as_bytes()));
    for dev in [false, true] {
        let input = contract::compile_path_mapped_with_omissions(&entry, dev)
            .unwrap()
            .0
            .encode();
        let reference = run(&stock, app, &target, &["plan", pkg], &input);
        let adapted = run(&k, app, &other, &["plan", pkg], &input);
        assert_eq!(&reference[..67], format!("\"{digest}\"\n").as_bytes());
        if !dev {
            if let Some(bin) = env::var_os("WB_PROBE") {
                let observe = |skip: &str| {
                    let mut child = Command::new(&bin)
                        .current_dir(app)
                        .env(
                            "CARGO_TARGET_DIR",
                            if skip == "changed" {
                                work.join("probe-empty")
                            } else {
                                other.clone()
                            },
                        )
                        .env("EXACT_WEB_BAKE_TRACE", "1")
                        .env("SKIP", skip)
                        .arg("plan")
                        .arg(app)
                        .arg(pkg)
                        .stdin(Stdio::piped())
                        .stdout(Stdio::piped())
                        .stderr(Stdio::piped())
                        .spawn()
                        .unwrap();
                    child.stdin.take().unwrap().write_all(&input).unwrap();
                    child.wait_with_output().unwrap()
                };
                let baseline = observe("");
                assert!(baseline.status.success(), "{:?}", baseline);
                assert_eq!(baseline.stdout, adapted);
                let mut hooks = vec![
                    "metadata",
                    "export_type",
                    "project",
                    "build",
                    "publish",
                    "line",
                    "changed",
                    "manifest",
                    "sha",
                    "crate",
                ];
                for &hook in &hooks {
                    let output = observe(hook);
                    assert!(
                        !output.status.success() || output.stdout != adapted,
                        "bypass survived {hook}"
                    );
                }
                for (hook, field) in [
                    ("trace_module", "sources"),
                    ("trace_tuple", "answer_bytes"),
                    ("trace_work", "elapsed_us"),
                ] {
                    let key = format!("\"{field}\":");
                    assert!(
                        String::from_utf8_lossy(&baseline.stderr).contains(&key),
                        "{baseline:?}"
                    );
                    let missing = observe(hook);
                    assert!(missing.status.success());
                    assert_eq!(missing.stdout, adapted);
                    assert!(!String::from_utf8_lossy(&missing.stderr).contains(&key));
                    hooks.push(hook);
                }
                let missing = |binary: &Path, skip: &str| {
                    Command::new(binary)
                        .current_dir(app)
                        .env("SKIP", skip)
                        .env("CARGO_TARGET_DIR", &other)
                        .arg("build")
                        .arg(app)
                        .arg(pkg)
                        .arg("nonexistentSource")
                        .output()
                        .unwrap()
                };
                let refused = missing(&stock, "");
                assert!(!refused.status.success());
                assert_eq!(missing(Path::new(&bin), "").stdout, refused.stdout);
                assert_ne!(missing(Path::new(&bin), "dispatch").stdout, refused.stdout);
                hooks.push("dispatch");
                fs::write(work.join("bypasses"), hooks.join(" ")).unwrap();
            }
        }
        let artifacts = fs::read_dir(other.join("wasm32-unknown-unknown/release")).unwrap();
        let guest = artifacts
            .filter_map(Result::ok)
            .map(|f| f.path())
            .find(|path| {
                path.extension().is_some_and(|ext| ext == "wasm")
                    && format!("\"{:x}\"\n", Sha256::digest(fs::read(path).unwrap())).as_bytes()
                        == &adapted[..67]
            })
            .unwrap();
        if !dev {
            fs::write(work.join("guest-path"), guest.to_str().unwrap()).unwrap();
        }
        let trace = Command::new("node")
            .args(["-e", include_str!("guest.js")])
            .arg(&wasm_path)
            .arg(guest)
            .output()
            .unwrap();
        assert!(
            trace.status.success(),
            "{}",
            String::from_utf8_lossy(&trace.stderr)
        );
        if !dev {
            print!("{}", String::from_utf8(trace.stdout).unwrap());
        }
        assert_eq!(&reference[67..], &adapted[67..]);
        let bytes = &reference[67..];
        println!(
            "pub fn test_wb_plan_{dev}() -> bool:\n\treturn wb_digest_case(data: {}, expected: {})",
            lit(bytes),
            lit(format!("\"{:x}\"\n", Sha256::digest(bytes)).as_bytes())
        );
    }
    for json in ["{\"rust\":", "[1,]", "{\n  \"x\":\n  false", "\"\\q\""] {
        fs::write(app.join("app.json"), json).unwrap();
        let run = |bin: &Path| Command::new(bin).arg("build").arg(app).output().unwrap();
        let original = run(&stock);
        let linked = run(&k);
        assert!(!original.status.success() && !linked.status.success());
        assert_eq!(original.stdout, linked.stdout, "{json}");
    }
    for (i, args) in [
        vec![],
        vec!["plan"],
        vec!["build"],
        vec!["plan", "a", "b", "c"],
        vec!["bad"],
    ]
    .iter()
    .enumerate()
    {
        let output = Command::new(&stock).args(args).output().unwrap();
        assert!(!output.status.success());
        let r = Command::new(&k).args(args).output().unwrap();
        assert_eq!(r.stdout, output.stdout);
        assert!(!r.status.success());
        println!("pub fn test_wb_args_{i}() -> bool:\n\treturn wb_cli_error(cmd: {}, argc: {}, line: {})",
            lit(args.first().unwrap_or(&"").as_bytes()),args.len().saturating_sub(1),lit(&output.stdout));
    }
}
