//! @ref LLP 0046.025#revision — keep the portable input fixed.
use super::{LASER, Trial};
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

const RAW: &str = r#"pub fn twice(x:u64)->u64:
  unsafe asm arm64 fixed "add x0, x0, x0" "ret"
  facets no_gc
  certify no_alloc
  return x+%x

pub fn again(x:u64)->u64:
  unsafe asm arm64 fixed "add x0, x0, x0" "ret"
  facets no_gc
  certify no_alloc
  return x+%x

pub fn ordinary()->u32:
  return 1
"#;

fn args<'a>(dir: &'a str, lib: &'a str, flags: &[&'a str]) -> Vec<&'a str> {
    let mut a = vec!["build"];
    a.extend_from_slice(flags);
    a.extend([
        "entry.lsrk",
        "--release",
        "--emit-abi",
        dir,
        "--static-lib",
        lib,
        "--json",
    ]);
    a
}

fn build(t: &Trial, dir: &str, flags: &[&str]) -> String {
    let report = t.run(LASER, &args(dir, &format!("{dir}/lib.a"), flags), true);
    assert_eq!(
        report.trim(),
        fs::read_to_string(t.0.join(dir).join("selection.json")).unwrap()
    );
    report
}

fn fail(t: &Trial, flags: &[&str]) -> String {
    let log = t.run(LASER, &args("fail", "fail/lib.a", flags), false);
    assert!(!t.0.join("fail").exists());
    assert!(!fs::read_dir(&t.0).unwrap().any(|e| {
        e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".laser-inline-")
    }));
    log
}

#[test]
fn only_declared_unique_names_in_proved_builds() {
    let t = Trial::new("only-names");
    t.write("entry.lsrk", RAW);
    for bad in [
        "",
        ",",
        ",again",
        "twice,",
        "twice,,again",
        "again,again",
        "twice, again",
        "*",
        "Twice",
        "ordinary",
        "again,no",
    ] {
        let log = fail(&t, &["--asm-only", bad, "--prove-asm"]);
        assert!(log.contains("--asm-only"), "{log}");
    }
    for flags in [
        &["--asm-only", "again"][..],
        &["--portable-blocks", "--asm-only", "twice"],
        &["--portable-blocks", "--prove-asm"],
        &["--portable-blocks", "--asm"],
        &["--portable-blocks", "--tier1-only"],
        &["--portable-blocks=twice"],
        &["--prove-asm", "--asm-only=again"],
        &["--prove-asm", "--asm-only", "again", "--asm-only", "twice"],
        &["--prove-asm", "--asm-only"],
        &["--prove-asm", "--asm-only-extra", "again"],
    ] {
        fail(&t, flags);
    }
    for flag in ["--asm-only", "--portable-blocks"] {
        t.run(LASER, &["check", "entry.lsrk", flag], false);
    }
}

#[test]
fn equal_packets_cannot_exchange_reports_or_bodies() {
    let t = Trial::new("only-identity");
    t.write("entry.lsrk", RAW);
    let first = build(&t, "one", &["--prove-asm", "--asm-only", "twice"]);
    assert!(first.contains(r#""portable":["again"]"#));
    let read = |file: &str| fs::read_to_string(t.0.join(file)).unwrap();
    let c = read("one/entry.c");
    assert!(c.contains("__k_fixed_twice") && !c.contains("__k_fixed_again"));
    let other = build(&t, "two", &["--prove-asm", "--asm-only", "again"]);
    assert!(other.contains(r#""portable":["twice"]"#));
    let other_c = read("two/entry.c");
    assert!(!other_c.contains("__k_fixed_twice") && other_c.contains("__k_fixed_again"));
    let symbols = t.run("nm", &["one/lib.a"], true);
    assert!(symbols.contains("__k_fixed_twice") && !symbols.contains("__k_fixed_again"));
    let portable = build(&t, "ref", &["--portable-blocks"]);
    for file in ["ref/entry.c", "one/entry.c"] {
        let log = t.run("clang", &["-U__ARM_NEON", "-fsyntax-only", file], false);
        assert!(log.contains("Unsupported fixed Arm64 target"), "{log}");
    }
    assert!(portable.contains(r#""mode":"portable","selections":[],"portable":["twice","again"]"#));
    assert!(portable.contains(r#""theorems_blake3":null"#));
    assert!(!t.0.join("ref/selection.lean").exists());
    assert!(!read("ref/entry.c").contains("__k_fixed_"));
    let all = build(&t, "all", &["--prove-asm"]);
    let named = build(&t, "named", &["--asm-only", "again,twice", "--prove-asm"]);
    assert_eq!(
        all.split("\"proof_ms\"").next(),
        named.split("\"proof_ms\"").next()
    );
    for file in [
        "entry.c",
        "entry.h",
        "entry.rs",
        "selection.lean",
        "portable.json",
        "portable.lsrw",
        "lib.a",
    ] {
        let bytes = |dir: &str| fs::read(t.0.join(dir).join(file)).unwrap();
        assert_eq!(bytes("all"), bytes("named"), "{file}");
        if file.starts_with("portable.") {
            assert_eq!(bytes("all"), bytes("one"));
            assert_eq!(bytes("all"), bytes("two"));
            assert_eq!(bytes("all"), bytes("ref"));
        }
    }
    // Supply the previous genuine report to a second single-function
    // invocation. Only the identity of the chosen function differs.
    let line = read("one/selection.lean")
        .lines()
        .find(|s| s.starts_with("#print axioms "))
        .unwrap()
        .to_owned();
    let theorem = line.strip_prefix("#print axioms ").unwrap();
    let tag = format!("'Laser.Machine.{theorem}'");
    let report = first
        .split_once("\"axiom_report\":\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap()
        .replace("\\n", "\n");
    assert!(report.starts_with(&tag));
    t.write("first.txt", &report);
    t.write("lean", "#!/bin/sh\ncat > second.lean\ncat first.txt\n");
    fs::set_permissions(t.0.join("lean"), fs::Permissions::from_mode(0o755)).unwrap();
    let res = Command::new(LASER)
        .current_dir(&t.0)
        .env(
            "LASER_LEAN_CHECK",
            laser_verify::find_lean_check_bin()
                .unwrap()
                .canonicalize()
                .unwrap(),
        )
        .env(
            "PATH",
            format!("{}:{}", t.0.display(), std::env::var("PATH").unwrap()),
        )
        .args(args(
            "swap",
            "swap/lib.a",
            &["--prove-asm", "--asm-only", "again"],
        ))
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&res.stderr);
    assert!(
        !res.status.success() && err.contains("stale machine proof report"),
        "{err}"
    );
    assert!(!t.0.join("swap").exists());
    let packet = |src: String| {
        src.lines()
            .find(|s| s.starts_with("def packet0 "))
            .unwrap()
            .to_owned()
    };
    assert_eq!(
        packet(read("one/selection.lean")),
        packet(read("second.lean"))
    );
}

#[test]
fn portable_body_runs_beside_a_selected_leaf() {
    let t = Trial::new("only-differential");
    let code = RAW.replacen("return x+%x", "return x-%x", 1);
    t.write("entry.lsrk", &code);
    let flags = ["--prove-asm", "--asm-only", "again"];
    build(&t, "ok", &flags);
    t.write(
        "driver.c",
        r#"#include "entry.h"
int main(void) {
    uint64_t a = 27, b = 0;
    return laser_twice(12,&a) || laser_again(12,&b) || a != 0 || b != 24;
}
"#,
    );
    t.run("clang", &["-Iok", "driver.c", "ok/lib.a", "-o", "go"], true);
    t.run("./go", &[], true);
    for bad in [
        &["--prove-asm"][..],
        &["--prove-asm", "--asm-only", "twice"],
    ] {
        assert!(fail(&t, bad).contains("Lean did not prove"));
    }
    t.write(
        "entry.lsrk",
        &code.replace("  return 1", "  ensures result==2\n  return 1"),
    );
    assert!(fail(&t, &flags).contains("failed ensures"));
    let invalid = RAW.replacen("return x+%x", "return x+x", 1);
    t.write("entry.lsrk", &invalid);
    for bad in [&flags[..], &["--portable-blocks"]] {
        let log = fail(&t, bad);
        assert!(log.contains("total unsigned"), "{log}");
    }
    let looped = RAW.replacen(
        "return x+%x",
        "var y=x\n  for i in 0..<1:\n    y=y+%x\n  return y",
        1,
    );
    t.write("entry.lsrk", &looped);
    build(&t, "looped", &flags);
    assert!(fail(&t, &["--prove-asm"]).contains("straight-line"));
}

#[test]
fn an_unselected_view_keeps_its_ordinary_bounds_checks() {
    let t = Trial::new("only-views");
    let view = r#"pub fn view(data:Slice[u8])->u64:
  unsafe asm arm64 block inputs x12 output x12 "ldr q3, [x12]" "umov w12, v3.b[15]"
  facets no_gc
  certify no_alloc
  let a=data.read_u64_le(0)
  let b=data.read_u64_le(8)
  return b>>56
"#;
    t.write(
        "entry.lsrk",
        &format!("{view}\n{}", view.replace("fn view", "fn other")),
    );
    let checked = build(&t, "checked", &["--prove-asm", "--asm-only", "view"]);
    let reference = build(&t, "normal", &["--portable-blocks"]);
    for file in ["portable.json", "portable.lsrw"] {
        let bytes = |dir: &str| fs::read(t.0.join(dir).join(file)).unwrap();
        assert_eq!(bytes("normal"), bytes("checked"));
    }
    for (s, guards, displaced) in [(&checked, 1, 2), (&reference, 0, 0)] {
        let count = |key: &str| -> usize {
            s.split_once(&format!("\"{key}\":"))
                .unwrap()
                .1
                .split(',')
                .next()
                .unwrap()
                .parse()
                .unwrap()
        };
        assert_eq!(
            count("checks_emitted") + count("checks_elided") + displaced,
            4
        );
        assert_eq!(count("prefix_guards"), guards);
        assert_eq!(count("displaced_prefix_sites"), displaced);
    }
    let selected = build(
        &t,
        "mixed",
        &["--prove-asm", "--asm-only", "view", "--force-all-checks"],
    );
    for s in [
        r#""portable":["other"]"#,
        r#""checks_emitted":2,"checks_elided":0,"prefix_guards":1"#,
        r#""displaced_prefix_sites":2"#,
    ] {
        assert!(selected.contains(s), "{selected}");
    }
    t.write(
        "driver.c",
        r#"#include "entry.h"
int main(void) {
    uint8_t bytes[17]={0};
    bytes[16]=73;
    uint64_t a=5, b=7;
    for (unsigned i=0;i<16;i++) {
        LaserSliceU8 input = {bytes+1,i};
        if(laser_view(input,&a)!=1 || laser_other(input,&b)!=1 || a!=5 || b!=7) return 1;
    }
    LaserSliceU8 input={bytes+1,16};
    return laser_view(input,&a) || laser_other(input,&b) || a!=73 || b!=73;
}
"#,
    );
    t.run(
        "clang",
        &["-Imixed", "driver.c", "mixed/lib.a", "-o", "go"],
        true,
    );
    t.run("./go", &[], true);
    for dir in ["normal", "checked"] {
        t.run(
            "clang",
            &[
                &format!("-I{dir}"),
                "driver.c",
                &format!("{dir}/lib.a"),
                "-o",
                "go",
            ],
            true,
        );
        t.run("./go", &[], true);
    }
}

#[test]
fn an_unselected_record_cannot_receive_a_caller_hint() {
    let t = Trial::new("only-hints");
    let pair = r#"record Both:
  a:u64
  b:u64

fn pair(x:u64)->Both:
  unsafe asm arm64 block inline inputs x0 outputs a x0 b x1 "add x1, x0, x0"
  facets no_gc
  return Both(a:x,b:x+%x)

pub fn use_pair(n:u64)->u64:
  let p=pair(x:n)
  return p.a

"#;
    let src = format!("{pair}{RAW}");
    let wrong = src.replace("add x1, x0, x0", "sub x1, x0, x0");
    t.write("entry.lsrk", &wrong);
    assert!(fail(&t, &["--prove-asm", "--asm-only", "pair"]).contains("Lean did not prove"));
    for bad in [
        src.replace("b x1", "bad x1"),
        src.replace(" b:u64\n", "")
            .replace(" b x1 ", " ")
            .replace(",b:x+%x", ""),
    ] {
        t.write("entry.lsrk", &bad);
        for flags in [
            &["--portable-blocks"][..],
            &["--prove-asm", "--asm-only", "twice"],
        ] {
            let log = fail(&t, flags);
            assert!(log.contains("output"), "{log}");
        }
    }
    t.write("entry.lsrk", &src);
    for flags in [
        &["--portable-blocks", "--inline-record", "pair"][..],
        &[
            "--prove-asm",
            "--asm-only",
            "twice",
            "--inline-record",
            "pair",
        ],
    ] {
        let log = fail(&t, flags);
        assert!(log.contains("cannot apply --inline-record"), "{log}");
    }
}
