//! Executables reuse the bridge's selected entry and generated host bindings.
//! The scripting toolchain is optional. No user Cargo manifest or build hook
//! is evaluated. Only compiler-owned templates go to rustc.
use super::{
    NativeChecks, Result, kernel_options,
    records::Wire,
    schema::{self, Buffers, Seal},
    signatures::{self, Sig},
};
use std::{
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
    time::SystemTime,
};

#[derive(PartialEq, Eq, Clone, Copy)]
pub(super) enum Action {
    Check,
    Run,
    Build,
}

pub(super) enum Plan {
    Native {
        module: laser_ir::IrModule,
        sig: Sig,
        checks: NativeChecks,
    },
    Project(super::native::Project),
    Script(super::CheckedGraph),
}

pub(super) struct Options<'a> {
    input: &'a Path,
    output: Option<&'a Path>,
    pub(super) entry: &'a str,
    release: bool,
    guard_sums: bool,
    cache_mixed: bool,
    batch: Option<crate::project::Batch<'a>>,
    mode: Option<Buffers>,
    runtime: &'a [String],
}

impl<'a> Options<'a> {
    pub(super) fn parse(args: &'a [String], action: Action) -> Result<Self> {
        let (flags, runtime) = match args.iter().position(|s| s == "--") {
            Some(i) if action == Action::Run => (&args[..i], &args[i + 1..]),
            _ => (args, &args[..0]),
        };
        let (input, flags) = flags.split_first().ok_or("expected an entry file")?;
        let input = Path::new(input);
        if !matches!(
            input.extension().and_then(|s| s.to_str()),
            Some("ts" | "lsrk")
        ) {
            return Err("expected a .ts or .lsrk entry file".into());
        }
        let mut output = None;
        let mut entry = None;
        let mut release = false;
        let mut guard_sums = false;
        let mut cache_mixed = false;
        let mut batch = None;
        let mut mode = None;
        let mut json = false;
        let mut it = flags.iter().map(String::as_str);
        while let Some(flag) = it.next() {
            let mut value = || {
                it.next()
                    .filter(|s| !s.is_empty() && !s.starts_with('-'))
                    .ok_or_else(|| format!("missing value for {flag}"))
            };
            match flag {
                "--exe" if action == Action::Build && output.is_none() => {
                    output = Some(Path::new(value()?))
                }
                "--entry" if entry.is_none() => entry = Some(value()?),
                "--release" if action != Action::Check && !release => release = true,
                _ if flag.starts_with("--buffers=") && mode.is_none() => {
                    mode = Some(Buffers::parse(flag)?)
                }
                _ if action != Action::Check && flag.starts_with("--batch-lean") && batch.is_none() => {
                    batch = Some(crate::project::Batch::parse(flag)?);
                }
                "--cache-mixed" if action != Action::Check && !cache_mixed => cache_mixed = true,
                "--guard-sums" if !guard_sums => guard_sums = true,
                "--json" if action != Action::Run && !json => json = true,
                _ => return Err(format!("unexpected or repeated option {flag}").into()),
            }
        }
        if action == Action::Build && output.is_none() {
            return Err("use --exe <new-file>".into());
        }
        Ok(Self {
            input,
            output,
            entry: entry.unwrap_or("main"),
            release,
            guard_sums,
            cache_mixed,
            batch,
            mode,
            runtime,
        })
    }

    pub(super) fn prepare(&self, out: &Path) -> Result<Plan> {
        // Resolve the entry once so source discovery, type checking and
        // bytecode packaging agree on both the directory and module name.
        let input = self
            .input
            .canonicalize()
            .map_err(|e| format!("{}: {e}", self.input.display()))?;
        if input.extension() != self.input.extension() {
            return Err("entry alias must preserve its file extension".into());
        }
        let is_k = input.extension().is_some_and(|e| e == "lsrk");
        let source = if is_k { read(&input)? } else { String::new() };
        let header = signatures::import(&source)
            .map_err(|e| super::check::in_file(&input.file_name().unwrap().to_string_lossy(), e))?;
        let native = header.is_none() && is_k && laser_syntax::compact::has_native_import(&source);
        if self.cache_mixed && is_k && header.is_none() {
            return Err("--cache-mixed requires a TypeScript entry or import".into());
        }
        if !native && self.batch.is_some() {
            return Err("--batch-lean requires an entry with native K imports".into());
        }
        let ts = if is_k {
            let src = source.as_str();
            if native {
                if self.mode.is_some() || self.guard_sums {
                    return Err("buffer profiles and --guard-sums are unavailable for native K projects".into());
                }
                let project = super::native::Project::load(self.input, self.entry)?;
                if self.runtime.first().is_some_and(|s| s == "--lines") && !project.sig.bytes() {
                    return Err("--lines requires a byte parameter".into());
                }
                return Ok(Plan::Project(project));
            }
            if let Some(imports) = header {
                let sibling = input.with_file_name(imports.script.file);
                if sibling
                    .canonicalize()
                    .map_err(|e| format!("{}: {e}", sibling.display()))?
                    != sibling
                {
                    return Err("the imported script must be a sibling file".into());
                }
                sibling
            } else {
                if self.mode.is_some() {
                    return Err("buffer profiles require a script boundary".into());
                }
                let name = input.file_name().unwrap().to_string_lossy();
                let (module, sig) = signatures::standalone(src, self.entry)
                    .map_err(|e| super::check::in_file(&name, e))?;
                let mut checks = NativeChecks::default();
                checks.prepare(&name, &module, self.guard_sums)?;
                if self.runtime.first().is_some_and(|s| s == "--lines") && !sig.bytes() {
                    return Err("--lines requires a byte parameter".into());
                }
                return Ok(Plan::Native {
                    module,
                    sig,
                    checks,
                });
            }
        } else {
            input.clone()
        };
        let caller = if is_k {
            let name = input
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or("K module name must be UTF-8")?;
            Some((name, source.as_str()))
        } else {
            None
        };
        let graph = super::prepare(
            &ts,
            caller,
            Some(self.entry),
            out,
            self.guard_sums,
            self.mode.unwrap_or_default(),
        )?;
        Ok(Plan::Script(graph))
    }

    fn compile(
        &self,
        out: &Path,
    ) -> Result<(Option<String>, NativeChecks, laser_sunfish::bridge::Counts)> {
        let graph = match self.prepare(out)? {
            Plan::Script(graph) => graph,
            Plan::Project(project) => {
                let launcher = project.sig.c_main();
                let checks = project.compile(out, self.release, &launcher, self.batch.map(|b| b.workers))?;
                return Ok((None, checks, Default::default()));
            }
            Plan::Native {
                module,
                sig,
                checks,
            } => {
                let opts = kernel_options(self.guard_sums);
                let (mut c, _, _) = laser_emit_c::emit_c_source_only(&module, opts)?;
                c.push_str(&sig.c_main());
                let obj = out.join("program.o");
                laser_emit_c::compile_c_to_object(
                    &c,
                    &obj,
                    if self.release { "-O3" } else { "-O0" },
                    false,
                )?;
                tool(
                    Command::new("clang").current_dir(out).args([
                        "program.o",
                        "-lm",
                        "-o",
                        "program",
                    ]),
                    "native linker",
                )?;
                return Ok((None, checks, Default::default()));
            }
        };
        let is_k = graph.caller.is_some();
        let (api, objects) = graph.emit(out, self.release, true, self.cache_mixed)?;
        let sig = if is_k { &api.entries } else { &api.scripts }
            .iter()
            .find(|s| s.name == self.entry)
            .ok_or_else(|| format!("missing script entry {}", self.entry))?;
        fs::write(out.join("launcher.rs"), sig.rust_main(is_k))?;
        let archive = api.native > 0 || is_k;
        let id = api.runtime.ok_or("missing Ibex runtime identity")?;
        let seal = Seal::create(out, archive, id)?;
        link_script(out, self.release, archive)?;
        Ok((Some(seal.check(out)?.to_owned()), api.checks, objects))
    }

    fn execute(self, json: bool) -> Result<i32> {
        let parent = match self.output {
            Some(p) => {
                if p.file_name().is_none()
                    || p.as_os_str()
                        .as_encoded_bytes()
                        .last()
                        .is_some_and(|b| std::path::is_separator(*b as char))
                    || !matches!(fs::symlink_metadata(p), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
                {
                    return Err("choose a fresh executable path".into());
                }
                env::current_dir()?
                    .join(p)
                    .parent()
                    .ok_or("missing output parent")?
                    .to_owned()
            }
            None => env::temp_dir(),
        };
        let staging = Scratch::new(&parent)?;
        let (bundle, checks, objects) = self.compile(&staging.0)?;
        let scripted = bundle.is_some();
        let buffers = if scripted {
            self.mode.unwrap_or_default().name()
        } else {
            "none"
        };
        let binary = staging.0.join("program");
        if let Some(dest) = self.output {
            // Staging is on the same filesystem. Never clobber a file that
            // appeared while clang or rustc was working.
            fs::hard_link(&binary, dest)?;
            if json {
                let mut details = checks.field();
                if self.cache_mixed {
                    details.push_str(&format!(
                        r#","native_objects":{{"total":{},"reused":{}}}"#,
                        objects.total, objects.reused
                    ));
                }
                println!(
                    r#"{{"ok":true,"ibex":{scripted},"buffers":"{buffers}","bundle":{},"entry":{},"exe":{}{}}}"#,
                    bundle
                        .as_deref()
                        .map(crate::jstr)
                        .unwrap_or_else(|| "null".into()),
                    crate::jstr(self.entry),
                    crate::jstr(&dest.to_string_lossy()),
                    details
                );
            } else {
                println!("Built {} ({buffers} buffers)", dest.display());
            }
            Ok(0)
        } else {
            let status = Command::new(&binary).args(self.runtime).status()?;
            Ok(status.code().unwrap_or(1))
        }
    }
}

pub(crate) fn command(args: &[String], run: bool) -> i32 {
    let json = !run && args.iter().any(|s| s == "--json");
    match Options::parse(args, if run { Action::Run } else { Action::Build })
        .and_then(|o| o.execute(json))
    {
        Ok(rc) => rc,
        Err(e) => {
            if json {
                println!(r#"{{"ok":false,"error":{}}}"#, crate::jstr(&e.to_string()))
            } else {
                eprintln!("laser: {e}")
            }
            1
        }
    }
}

fn read(path: &Path) -> Result<String> {
    Ok(fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?)
}

pub(super) struct Scratch(PathBuf);
impl Scratch {
    pub(super) fn path(&self) -> &Path {
        &self.0
    }
    pub(super) fn new(parent: &Path) -> Result<Self> {
        let stamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)?
            .as_nanos();
        Self::at(parent, stamp)
    }

    fn at(parent: &Path, stamp: u128) -> Result<Self> {
        // Concurrent checks in this process can read the same clock tick.
        // The counter distinguishes them. Directory creation stays exclusive.
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = parent.join(format!(".laser-{}-{stamp}-{id}", std::process::id()));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(&dir)?;
        Ok(Self(dir))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn sdk() -> Option<PathBuf> {
    env::var_os("LASER_IBEX_SDK")
        .map(PathBuf::from)
        .or_else(|| Some(env::current_exe().ok()?.parent()?.join("ibex")))
        .and_then(|path| path.canonicalize().ok())
}

pub(super) fn tsc() -> OsString {
    env::var_os("TSC")
        .or_else(|| {
            sdk()
                .map(|p| p.join("tsc"))
                .filter(|p| p.is_file())
                .map(PathBuf::into_os_string)
        })
        .unwrap_or_else(|| "tsc".into())
}

pub(super) fn tool(cmd: &mut Command, name: &str) -> Result<()> {
    let out = cmd.output().map_err(|e| format!("{name}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{name} failed ({})\n{}{}",
            out.status,
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
        .into());
    }
    Ok(())
}

pub(super) fn bytecode(out: &Path, stem: &str, mode: Buffers) -> Result<String> {
    let sdk = sdk().ok_or("set LASER_IBEX_SDK to the Ibex3 release directory")?;
    let id = schema::runtime(&sdk)?;
    if mode == Buffers::Loan {
        schema::validate_loan(&id)?;
    }
    tool(
        Command::new(sdk.join("ibex3c")).current_dir(out).args([
            &format!("{stem}.ts"),
            "--typescript",
            "--return-exports",
            "-o",
            "main.ibc",
        ]),
        "Ibex3 bytecode compiler",
    )?;
    Ok(id)
}

fn link_script(out: &Path, release: bool, archive: bool) -> Result<()> {
    let sdk = sdk().ok_or("set LASER_IBEX_SDK to the Ibex3 release directory")?;
    let mut rust = Command::new(env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()));
    rust.current_dir(out).args([
        "--edition=2024",
        "-C",
        "panic=unwind",
        "-C",
        if release {
            "opt-level=3"
        } else {
            "opt-level=0"
        },
    ]);
    if release {
        rust.args(["-C", "strip=symbols"]);
    }
    for name in ["ibex_vm", "ibex_value", "ibex_heap", "ibex_seam"] {
        let path = sdk.join(format!("lib{name}.rlib"));
        if !path.is_file() {
            return Err(format!("missing {}", path.display()).into());
        }
        let mut arg = OsString::from(format!("{name}="));
        arg.push(path);
        rust.arg("--extern").arg(arg);
    }
    for path in [sdk.clone(), sdk.join("deps")] {
        let mut arg = OsString::from("dependency=");
        arg.push(path);
        rust.arg("-L").arg(arg);
    }
    if archive {
        rust.args(["-L", "native=.", "-l", "static=laser_bridge"]);
    }
    tool(
        rust.args(["launcher.rs", "-o", "program"]),
        "script launcher (use the SDK's matching rustc)",
    )
}

impl Sig {
    pub(super) fn check_cli(&self) -> Result<()> {
        if self.ret != Wire::U32
            || self
                .params
                .iter()
                .any(|(_, t)| !matches!(t, Wire::U32 | Wire::Bytes))
        {
            return Err(format!("CLI entry {} needs u32 or byte arguments and a u32 result. Call record functions inside the program.",self.name).into());
        }
        Ok(())
    }
    fn bytes(&self) -> bool {
        self.params.iter().any(|(_, t)| *t == Wire::Bytes)
    }
    fn arguments(&self, bytes: &str) -> String {
        let mut i = 0;
        self.params
            .iter()
            .map(|(_, t)| {
                if *t == Wire::Bytes {
                    return bytes.to_owned();
                }
                let arg = format!("values[{i}]");
                i += 1;
                arg
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
    fn rust_main(&self, k: bool) -> String {
        let prefix = if k { "k" } else { "ts" };
        let count = self.params.len() - usize::from(self.bytes());
        let call = format!("session.{prefix}_{}({})", self.name, self.arguments("data"));
        include_str!("launcher.rs.in")
            .replace("HAS_DATA", &self.bytes().to_string())
            .replace("ARG_COUNT", &count.to_string())
            .replace("ENTRY_CALL", &call)
    }
    fn c_main(&self) -> String {
        let count = self.params.len() - usize::from(self.bytes());
        let mut args = self.arguments("data");
        if !args.is_empty() {
            args.push_str(", ")
        }
        let call = format!("laser_kernel_{}({args}&result)", self.name);
        include_str!("launcher.c.in")
            .replace("HAS_DATA", if self.bytes() { "1" } else { "0" })
            .replace("ARG_COUNT", &count.to_string())
            .replace("ENTRY_CALL", &call)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn option_values_cannot_consume_other_flags() {
        for text in [
            "x.ts --entry --release",
            "x.ts --exe --json",
            "x.ts --guard-sums --guard-sums",
            "x.ts --cache-mixed --cache-mixed",
            "--exe file",
            "x.ts --asm",
            "x.ts --json",
        ] {
            let args = text.split(' ').map(str::to_owned).collect::<Vec<_>>();
            assert!(Options::parse(&args, Action::Run).is_err(), "{text}");
        }
        let args = ["x.ts", "--entry", "score", "--", "--lines", "45"].map(str::to_owned);
        let opts = Options::parse(&args, Action::Run).unwrap();
        assert_eq!(opts.runtime, ["--lines", "45"]);
        assert_eq!(opts.entry, "score");
        assert!(Options::parse(&args, Action::Build).is_err());
    }

    #[test]
    fn generation_does_not_rewrite_entry_names() {
        let sig = Sig {
            name: "runARG_COUNTHAS_DATA".into(),
            ret: Wire::U32,
            params: vec![
                ("n".into(), Wire::U32),
                ("b".into(), Wire::Bytes),
                ("x".into(), Wire::U32),
            ],
        };
        assert!(
            sig.c_main()
                .contains("laser_kernel_runARG_COUNTHAS_DATA(values[0], data, values[1], &result)")
        );
        assert!(
            sig.rust_main(false)
                .contains("session.ts_runARG_COUNTHAS_DATA(values[0], data, values[1])")
        );
    }

    #[test]
    fn scratch_directories_are_independent_in_one_clock_tick() {
        let root = Scratch::new(&env::temp_dir()).unwrap();
        let first = Scratch::at(root.path(), 42).unwrap();
        let second = Scratch::at(root.path(), 42).unwrap();
        assert_ne!(first.path(), second.path());
        let file = first.path().join("proof");
        fs::write(&file, b"first").unwrap();
        drop(second);
        assert_eq!(fs::read(file).unwrap(), b"first");
        drop(first);
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
    }

    #[test]
    fn standalone_runner_handles_binary_records_and_traps() {
        use std::io::Write;
        use std::process::Stdio;
        let temp = Scratch::new(&env::temp_dir()).unwrap();
        let input = temp.0.join("probe.lsrk");
        fs::write(
            &input,
            include_str!("../../../../examples/scripting/kernel.lsrk"),
        )
        .unwrap();
        let args = [input.to_str().unwrap(), "--entry", "count_byte"].map(str::to_owned);
        let opts = Options::parse(&args, Action::Run).unwrap();
        assert!(opts.compile(&temp.0).unwrap().0.is_none());
        let run = |args: &[&str], bytes: &[u8]| {
            let mut child = Command::new(temp.0.join("program"))
                .args(args)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            child.stdin.take().unwrap().write_all(bytes).unwrap();
            child.wait_with_output().unwrap()
        };
        let output = run(&["--lines", "0"], b"\x00a\x00\n\n\x00");
        assert!(output.status.success());
        assert_eq!(output.stdout, b"2\n0\n1\n");
        assert_eq!(run(&["--lines", "0"], b"").stdout, b"");
        assert_eq!(run(&["0"], b"").stdout, b"0\n");
        assert_eq!(run(&["10"], b"x\n\ny").stdout, b"2\n");
        for arg in ["", "-1", "1.5", "4294967296", "256"] {
            let failed = run(&[arg], b"");
            assert!(!failed.status.success());
            assert!(failed.stdout.is_empty());
        }
    }
}
