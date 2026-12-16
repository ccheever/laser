//! @ref LLP 0046.023#revision — check the actual CLI, including the
//! cases where an invocation must publish no files.
use super::{LASER, Trial};
use std::{fs, process::Command};

const PROGRAM: &str = r#"record Fields:
  width:u64
  opcode:u64

fn parts(n:u64)->Fields:
  unsafe asm arm64 block inline inputs x9 outputs opcode x9 width x10 "ubfx x10, x9, #0, #4" "ubfx x9, x9, #8, #8"
  facets no_gc
  return Fields(opcode:(n>>8)&255,width:n&15)

pub fn width(n:u64)->u64:
  facets no_gc
  certify no_alloc
  let result=parts(n:)
  return result.width
"#;

fn args<'a>(dest: &'a str, lib: &'a str) -> [&'a str; 9] {
    [
        "build",
        "entry.lsrk",
        "--prove-asm",
        "--release",
        "--emit-abi",
        dest,
        "--static-lib",
        lib,
        "--json",
    ]
}

fn reject(t: &Trial, src: &str, extra: &[&str]) -> String {
    t.write("entry.lsrk", src);
    let log = t.run(
        LASER,
        &[args("out", "out/lib.a").as_slice(), extra].concat(),
        false,
    );
    assert!(!t.0.join("out").exists(), "{log}");
    assert!(!fs::read_dir(&t.0).unwrap().any(|p| {
        p.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".laser-inline-")
    }));
    log
}

#[test]
fn conflicts_cannot_drop_a_request() {
    let t = Trial::new("proof-flags");
    for bad in [
        "--asm",
        "--check-asm",
        "--tier1-only",
        "--prove-asm",
        "--dev",
        "--inline-records",
        "--prove-asm=x",
        "--batch-lean",
        "--thin-lto",
    ] {
        reject(&t, PROGRAM, &[bad]);
    }
}

#[test]
fn publication_requires_every_field_and_current_portable_verdict() {
    let t = Trial::new("proof-record");
    t.write("entry.lsrk", PROGRAM);
    let good = t.run(LASER, &args("good", "good/lib.a"), true);
    let report = fs::read_to_string(t.0.join("good/selection.json")).unwrap();
    assert_eq!(report, good.trim());
    for term in [
        r#""linked_verified":false"#,
        r#""caller_verified":false"#,
        r#""output_registers":[10, 9]"#,
    ] {
        assert!(report.contains(term), "{report}");
    }
    for (file, key) in [
        ("lib.a", "archive"),
        ("selection.lean", "theorems"),
        ("portable.lsrw", "witness"),
        ("portable.json", "mask"),
        ("entry.c", "c"),
    ] {
        let bytes = fs::read(t.0.join("good").join(file)).unwrap();
        let digest = laser_sunfish::blake3_hex(&bytes);
        assert!(report.contains(&format!(r#""{key}_blake3":"{digest}""#)));
    }
    assert!(
        fs::read_to_string(t.0.join("good/entry.c"))
            .unwrap()
            .contains(".inst 0xd3400d2a")
    );
    for bad in [
        PROGRAM.replace("#8, #8", "#8, #7"),
        PROGRAM.replace(
            "opcode:(n>>8)&255,width:n&15",
            "width:(n>>8)&255,opcode:n&15",
        ),
    ] {
        let log = reject(&t, &bad, &[]);
        assert!(log.contains("Lean did not prove"), "{log}");
    }
    let err = reject(
        &t,
        &format!("{PROGRAM}\nfn fail_clause()->u32:\n  ensures result==3\n  return 2\n"),
        &["--force-all-checks"],
    );
    assert!(err.contains("failed ensures"), "{err}");
    let err = reject(
        &t,
        &PROGRAM.replace("certify no_alloc", "certify no_trap"),
        &[],
    );
    assert!(
        err.contains("no_alloc certificates") || err.contains("certification failed"),
        "{err}"
    );
    let err = reject(
        &t,
        &PROGRAM.replace(
            "  return Fields",
            "  for i in 0..<2:\n    let x=n\n  for j in 0..<1:\n    let y=n\n  return Fields",
        ),
        &[],
    );
    assert!(err.contains("at most one counted loop"), "{err}");
    let err = reject(&t, PROGRAM, &["--inline-record", "parts"]);
    assert!(err.contains("cannot apply --inline-record"), "{err}");
    let err = reject(
        &t,
        &format!("{PROGRAM}\nowner Directory:\n  pages: u32\n"),
        &[],
    );
    assert!(err.contains("excludes owners"), "{err}");
    assert!(t.0.join("good/lib.a").is_file());
}

#[test]
fn stale_source_checker_output_is_rejected_even_without_sites() {
    use std::os::unix::fs::PermissionsExt;
    let t = Trial::new("binding");
    let checker = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    t.write(
        "checker",
        r#"#!/bin/sh
set -eu
if test ! -e original; then "$REAL" "$@" >original; fi
cat original
"#,
    );
    let wrapper = t.0.join("checker");
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755)).unwrap();
    for (value, name) in [(1, "first"), (2, "second")] {
        let src = format!(
            "pub fn inc(x:u64)->u64:\n  unsafe asm arm64 fixed \"add x0, x0, x0\" \"ret\"\n  facets no_gc\n  return x+%x\n\npub fn value()->u64:\n  return {value}\n"
        );
        t.write("entry.lsrk", &src);
        let res = Command::new(LASER)
            .current_dir(&t.0)
            .env("LASER_LEAN_CHECK", &wrapper)
            .env("REAL", &checker)
            .args(args(name, &format!("{name}/lib.a")))
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&res.stderr);
        assert_eq!(res.status.success(), value == 1, "{err}");
        if value == 2 {
            assert!(err.contains("mismatched Lean batch input"), "{err}");
            assert!(!t.0.join(name).exists());
        }
    }
}

#[test]
fn short_views_report_the_bounds_trap_before_publishing_a_result() {
    let t = Trial::new("proof-view");
    let mut src = String::new();
    let mut host = String::from("#include \"entry.h\"\nint main(void) { uint8_t b[65]={0};\n");
    for len in [16, 32, 48, 64] {
        let mut ops = String::from(r#""ldr q3, [x12]""#);
        for offset in (16..len).step_by(16) {
            ops.push_str(&format!(r#" "ldr q3, [x12, #{offset}]""#));
        }
        src.push_str(&format!(
            r#"pub fn last{len}(data:Slice[u8])->u64:
  unsafe asm arm64 block inputs x12 output x12 {ops} "umov w12, v3.b[15]"
  facets no_gc
  certify no_alloc
"#
        ));
        for offset in (0..len).step_by(8) {
            src.push_str(&format!("  let w{offset}=data.read_u64_le({offset})\n"));
        }
        src.push_str(&format!("  return w{}>>56\n\n", len - 8));
        host.push_str(&format!(
            r#"
        {{
            uint64_t result = 99;
            for (unsigned i=0;i<{len};i++)
                if(laser_last{len}((LaserSliceU8){{0,i}},&result)!=1 || result!=99) return 1;
            b[{len}]={len};
            if(laser_last{len}((LaserSliceU8){{b+1,{len}}},&result) || result!={len}) return 2;
        }}
"#
        ));
    }
    t.write("entry.lsrk", &src);
    let json = t.run(LASER, &args("out", "out/lib.a"), true);
    for term in [
        r#""prefix_bytes":16,"guarded_sites":[0, 1]"#,
        r#""displaced_prefix_sites":20"#,
        r#""prefix_guards":4"#,
    ] {
        assert!(json.contains(term), "{json}");
    }
    host.push_str("return 0; }\n");
    t.write("view.c", &host);
    t.run(
        "clang",
        &["-Iout", "view.c", "out/lib.a", "-o", "view"],
        true,
    );
    t.run("./view", &[], true);
}

#[test]
fn checker_cannot_replace_the_artifacts_after_reporting() {
    use std::os::unix::fs::PermissionsExt;
    let t = Trial::new("proof-inputs");
    let checker = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    let wrapper = t.0.join("checker");
    t.write(
        "checker",
        r#"#!/bin/sh
set -eu
"$REAL" "$@"
case "$CHANGE" in
    source) echo '// new source' >>entry.lsrk ;;
    witness) echo invalid >"$2" ;;
esac
"#,
    );
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755)).unwrap();
    for kind in ["source", "witness"] {
        t.write("entry.lsrk", PROGRAM);
        let result = Command::new(LASER)
            .current_dir(&t.0)
            .env("LASER_LEAN_CHECK", &wrapper)
            .env("REAL", &checker)
            .env("CHANGE", kind)
            .args(args("out", "out/lib.a"))
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&result.stderr);
        assert!(
            !result.status.success() && log.contains(&format!("{kind} changed")),
            "{log}"
        );
        assert!(!t.0.join("out").exists());
    }
}

#[test]
fn wrong_trip_counts_and_byte_overflow_cannot_publish() {
    let t = Trial::new("ordered-loop-selection");
    const LIVE: &str = include_str!("../../../../examples/ibex3/bytecode/live.lsrk");
    for src in [
        LIVE.replace("0..<64", "0..<63"),
        LIVE.replace("uaddlv h0", "addv b0")
            .replace("v0.h[0]", "v0.b[0]"),
        LIVE.replace("(d&1)", "(c&1)"),
    ] {
        let log = reject(&t, &src, &[]);
        assert!(log.contains("Lean did not prove"), "{log}");
    }
    t.write("entry.lsrk", LIVE);
    let report = t.run(LASER, &args("ok", "ok/lib.a"), true);
    assert!(report.contains(r#""guarded_sites":[0, 1, 2, 3]"#));
    assert!(report.contains(r#""prefix_guards":1"#));
    assert!(report.contains(r#""checks_emitted":0"#));
    assert!(report.contains("0x6e303800"));
    assert!(report.contains("0x0e023c0a"));
}
