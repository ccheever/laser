//! @ref LLP 0035.002#opt-in-bitcode-archives — no silent native fallback.
use std::{fs, path::PathBuf, process::Command};

const BASE: &[&str] = &[
    "build",
    "read.lsrk",
    "--release",
    "--emit-abi",
    "out",
    "--static-lib",
    "out/libread.a",
    "--json",
    "--thin-lto",
];
const SOURCE: &str =
    "@export_abi\npub fn fetch(xs: Slice[u32], i: u32) -> u32:\n\tfacets no_gc\n\treturn xs[i]\n";

struct Trial(PathBuf);

impl Trial {
    fn new(label: &str) -> Self {
        let path = std::env::temp_dir().join(format!("laser-lto-{label}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        fs::write(path.join("read.lsrk"), SOURCE).unwrap();
        Self(path)
    }

    fn command(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_laser"));
        cmd.current_dir(&self.0)
            .env("LASER_CACHE_DIR", self.0.join("cache"))
            .env(
                "LASER_LEAN_CHECK",
                laser_verify::find_lean_check_bin()
                    .unwrap()
                    .canonicalize()
                    .unwrap(),
            );
        cmd
    }
}

impl Drop for Trial {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(mut cmd: Command, args: &[&str], ok: bool) -> String {
    let out = cmd.args(args).output().unwrap();
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.success(), ok, "{args:?} {log}");
    log
}

#[test]
fn reject_unsupported_modes_without_publishing() {
    let t = Trial::new("modes");
    for extra in [
        "--owner",
        "--paged",
        "--tier1-only",
        "--asm",
        "--check-asm",
        "--target=wasm32",
        "--exe",
        "--inline-export",
        "--dev",
        "--guard-loops",
        "--thin-lto",
        "--thin-lto=1",
        "--emit-inline-header",
        "--",
        "read.lsrk",
    ] {
        let mut args = BASE.to_vec();
        args.push(extra);
        let log = run(t.command(), &args, false);
        assert!(
            log.contains(extra) || log.contains("standalone") || log.contains("use build"),
            "{log}"
        );
    }
    for i in [1, 2, 3, 4, 5, 6] {
        let mut args = BASE.to_vec();
        args.remove(i);
        run(t.command(), &args, false);
    }
    for (i, bad) in [
        (0, "run"),
        (6, "libread.a"),
        (6, "out/bad.o"),
        (1, "read.lsr"),
    ] {
        let mut args = BASE.to_vec();
        args[i] = bad;
        run(t.command(), &args, false);
    }
    assert!(!t.0.join("out").exists());
    fs::create_dir(t.0.join("out")).unwrap();
    fs::write(t.0.join("out/libread.a"), b"existing").unwrap();
    assert!(run(t.command(), BASE, false).contains("new or empty"));
    assert_eq!(fs::read(t.0.join("out/libread.a")).unwrap(), b"existing");
}

#[cfg(unix)]
#[test]
fn failed_tools_leave_no_partial_bundle() {
    use std::os::unix::fs::PermissionsExt;
    let t = Trial::new("failure");
    let path = std::env::join_paths(
        std::iter::once(t.0.clone())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let script = |name: &str, body: &str| {
        let tool = t.0.join(name);
        fs::write(&tool, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
    };
    let check = |message: &str| {
        let mut cmd = t.command();
        cmd.env("PATH", &path);
        let log = run(cmd, BASE, false);
        assert!(log.contains(message), "{log}");
        assert!(!t.0.join("out").exists());
        assert!(fs::read_dir(&t.0).unwrap().all(|e| {
            !e.unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".laser-")
        }));
    };
    script("llvm-ar", "exit 1");
    check("cannot identify llvm-ar");
    script(
        "llvm-ar",
        r#"if [ "$1" = --version ]; then echo 'LLVM version test'; else exit 1; fi"#,
    );
    script(
        "clang",
        r#"case $1 in
        --version) echo 'clang version test';;
        -print-effective-triple) echo mock;;
        *) cat >/dev/null; for last; do :; done; echo native >"$last";;
    esac"#,
    );
    check("did not produce LLVM bitcode");
    fs::remove_file(t.0.join("clang")).unwrap();
    check("llvm-ar rcsD failed");
    script(
        "llvm-ar",
        r#"case $1 in
        --version) echo 'LLVM version test';;
        rcsD) echo bad >"$2";;
        p) echo altered;;
    esac"#,
    );
    check("did not preserve");
    fs::write(
        t.0.join("read.lsrk"),
        SOURCE.trim_start_matches("@export_abi\npub "),
    )
    .unwrap();
    check("at least one exported");
    fs::write(
        t.0.join("read.lsrk"),
        "pub fn grow(edit a: Arena[u32], n: u32) -> bool:\n\tfacets no_gc\n\tcertify no_alloc\n\treturn a.push(n)\n",
    )
    .unwrap();
    check("certification");
}

#[test]
#[ignore = "requires clang with ThinLTO, llvm-ar and llvm-nm"]
fn indexed_bitcode_and_ordinary_cache_are_separate() {
    let t = Trial::new("archive");
    let mut native = BASE[..BASE.len() - 1].to_vec();
    native[4] = "native";
    native[6] = "native/libread.a";
    assert!(run(t.command(), &native, true).contains("\"cache_hit\":false"));
    let original = fs::read(t.0.join("native/libread.a")).unwrap();
    fs::create_dir(t.0.join("out")).unwrap();
    let mut args = BASE.to_vec();
    args.push("--symbol-prefix=alt_");
    let log = run(t.command(), &args, true);
    for key in [
        "\"object_format\":\"llvm-thinlto\"",
        "\"verification_mode\":\"lean4\"",
        "-flto=thin",
        "-fno-strict-aliasing",
        "-ffp-contract=off",
        "-fno-fast-math",
        "\"checks_emitted\":1",
    ] {
        assert!(log.contains(key), "{log}");
    }
    let mut nm = Command::new("llvm-nm");
    nm.current_dir(&t.0);
    let symbols = run(nm, &["--print-armap", "out/libread.a"], true);
    assert!(symbols.contains("alt_fetch in read.o"), "{symbols}");
    assert_eq!(fs::read_dir(t.0.join("out")).unwrap().count(), 5);
    assert!(run(t.command(), &native, true).contains("\"cache_hit\":true"));
    assert_eq!(fs::read(t.0.join("native/libread.a")).unwrap(), original);
}
