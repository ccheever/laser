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
    build(&t, "one_trip", &["--prove-asm"]);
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
        // @ref LLP 0049.008#proposal — the same portable questions
        // have different guard coverage in the two selections.
        assert_eq!(s.matches(r#""disposition":"prefix_guard""#).count(), displaced);
        assert_eq!(s.matches(r#""disposition":"portable""#).count(), 4 - displaced);
        let how = if displaced == 0 { "portable" } else { "prefix_guard" };
        for (name, fid, start, line, kind) in [("view", 0, 0, 5, how), ("other", 1, 2, 13, "portable")] {
            for offset in 0..2 {
                let note = format!(
                    r#""fn":"{name}","fn_id":{fid},"site_id":{},"k_line":{},"disposition":"{kind}","site_kind":"bounds_check","reason_code":"#,
                    start + offset, line + offset,
                );
                assert!(s.contains(&note), "{s}");
            }
        }
    }
    let selected = build(
        &t,
        "mixed",
        &["--prove-asm", "--asm-only", "view", "--force-all-checks"],
    );
    for s in [
        r#""portable":["other"]"#,
        r#""k_line":5,"disposition":"prefix_guard""#,
        r#""k_line":13,"disposition":"portable""#,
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

// @ref LLP 0046.042#revision — run the caller against a third,
// scalar oracle. Invalid spans reach the private implementation.
const REVERSE: &str = include_str!("../../../../examples/direct/reverse.lsrk");

#[test]
fn reverse_results_and_edits_survive_caller_elision() {
    let t = Trial::new("reverse-result");
    t.write("entry.lsrk", REVERSE);
    t.write(
        "driver.c",
        r#"#include "entry.h"
#include <string.h>
#include <assert.h>
int main(void) {
    uint64_t data[21], want[21];
    for(unsigned lo=0; lo<=20; ++lo) for(unsigned hi=0; hi<=20; ++hi)
    for(unsigned seed=0; seed<19; ++seed) for(unsigned high=0; high<=1; ++high) {
        for(unsigned j=0; j<21; ++j) {
            uint64_t top=high ? UINT64_C(0x83f6c19400000000)*(j+1) : 0;
            data[j]=want[j]=top|((j*31u + seed*23u) & 15);
        }
        uint64_t first=seed|(high ? UINT64_C(0x890acfe000000000) : 0);
        uint64_t second=(73+seed)|(high ? UINT64_C(0xe93afcb000000000) : 0);
        uint64_t a=first, b=second, result=0;
        if(lo<=hi && hi<=19 && (hi-lo)%4==0) {
            for(unsigned end=hi;end>lo;end-=4) {
                uint64_t *r=&want[1+end-4];
                a=r[0]=(r[0]^a)|r[2];
                b=r[1]=(r[1]^b)|r[3];
            }
        }
        uint64_t j=a&255;
        if(j<19) b^=want[1+j];
        assert(laser_pick((LaserMutSliceU64){data+1,19},lo,hi,first,second,&result)==0);
        assert(result==b && memcmp(want,data,sizeof(data))==0);
    }
    uint64_t result=0;
    data[0]=11;
    assert(laser_pick((LaserMutSliceU64){data,19},0,4,1,2,data)==LASER_TRAP_CONTRACT);
    assert(data[0]==11);
    assert(!laser_pick((LaserMutSliceU64){0,0},0,0,1,2,&result) && result==2);
    assert(!laser_pick((LaserMutSliceU64){0,0},0,UINT32_MAX,1,2,&result) && result==2);
    return 0;
}
"#,
    );
    for (dir, flags) in [
        ("plain", &["--portable-blocks"][..]),
        ("proved", &["--prove-asm"]),
        ("forced", &["--prove-asm", "--force-all-checks"]),
    ] {
        let report = build(&t, dir, flags);
        let read = |d: &str, file: &str| fs::read_to_string(t.0.join(d).join(file)).unwrap();
        for file in ["portable.json", "portable.lsrw"] {
            assert_eq!(read("plain", file), read(dir, file));
        }
        if dir != "plain" {
            assert!(report.contains(r#""evidence":"reverse_call_model""#));
            assert!(report.contains(r#""caller_verified":false,"linked_verified":false"#));
            assert!(read(dir, "selection.lean").contains("Laser.Reverse.Claim reverse0"));
            let c = read(dir, "entry.c");
            assert_eq!(c.contains("return LASER_TRAP_BOUNDS;"), dir == "forced");
        }
        t.run(
            "clang",
            &[
                "-O3",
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
fn reverse_batches_bind_every_alternative() {
    let t = Trial::new("reverse-bind");
    let src = format!("{REVERSE}\n{RAW}");
    t.write("entry.lsrk", &src);
    let report = build(&t, "mixed", &["--prove-asm"]);
    assert!(report.contains("Laser.Machine.result2_"));
    let report = build(&t, "only", &["--prove-asm", "--asm-only", "update"]);
    assert!(report.contains(r#""portable":["twice","again"]"#));
    assert!(!report.contains("Laser.Machine.result1_"));
    let report = build(&t, "others", &["--prove-asm", "--asm-only", "twice"]);
    assert!(report.contains(r#""portable":["update","again"]"#));
    assert!(
        !fs::read_to_string(t.0.join("others/selection.lean"))
            .unwrap()
            .contains("namespace Laser.Reverse")
    );
    for name in ["twice", "update"] {
        t.run(
            LASER,
            &["query", "machine", "entry.lsrk", name, "--json"],
            true,
        );
    }
    for flag in [
        &["--prove-asm", "--inline-record", "update"][..],
        &["--prove-asm", "--pilot-fuel", "20"],
    ] {
        fail(&t, flag);
    }
    for (old, new) in [
        ("while i>lo", "while i>lo+4"),
        ("q=data[i+1]", "q=data[i]"),
        ("stp q0, q3", "stp q3, q0"),
        ("subs x1", "sub x1"),
        ("fixed \"add x0, x0, x0\" \"ret\"", "\"mov {out}, {x}\""),
    ] {
        let bad = src.replacen(old, new, 1);
        assert_ne!(bad, src);
        t.write("entry.lsrk", &bad);
        fail(&t, &["--prove-asm", "--asm-only", "again"]);
    }
}

#[test]
fn reverse_indexed_reads_see_the_current_subview() {
    let t = Trial::new("indexed-row");
    let src = include_str!("../../../../examples/ibex3/bytecode/join.lsrk");
    t.write("entry.lsrk", src);
    t.write(
        "driver.c",
        r#"#include "entry.h"
#include <assert.h>
#include <string.h>
int main(void) {
    uint64_t d[10]={0}, u[10]={0,0,0,0,0,1,2,4,8,0};
    uint64_t raw[12]={77,88,0,0,0,16,128,128,128,0,99,111};
    uint64_t y[10]={0}, s[8]={0}, ok=9;
    uint32_t g[10]={0,4,0,0,0,0,UINT32_MAX,0,0,0};
    LaserSliceU64 defs={d,10}, uses={u,10};
    LaserMutSliceU64 incoming={raw+1,10}, after={y,10}, state={s,8};
    LaserSliceU32 graph={g,10}, aliased={(uint32_t *)(raw+2),10};
    LaserSliceU64 overlap={raw+2,10};
    assert(laser_try_rows(defs,uses,incoming,after,aliased,1,9,state,&ok)==LASER_TRAP_CONTRACT);
    assert(laser_try_rows(overlap,uses,incoming,after,graph,1,9,state,&ok)==LASER_TRAP_CONTRACT);
    assert(laser_try_rows(defs,uses,incoming,after,graph,1,9,state,raw+4)==LASER_TRAP_CONTRACT);
    assert(ok==9 && raw[6]==128 && !y[2] && !s[0]);
    graph.len=8;
    assert(!laser_try_rows(defs,uses,incoming,after,graph,1,9,state,&ok));
    assert(ok==0 && raw[6]==128 && !y[2] && !s[0]);
    graph.len=10;
    assert(!laser_try_rows(defs,uses,incoming,after,graph,1,9,state,&ok));
    // At i=1, word 4 is old, words 5..7 are freshly stored.
    uint64_t want[8]={17,3,6,12,17,3,6,12};
    assert(ok==1 && !memcmp(want,s,sizeof s));
    assert(!memcmp(raw+2,want,32) && !memcmp(raw+6,u+5,32));
    assert(!memcmp(y+1,want,32) && !y[5] && !y[8]);
    assert(raw[0]==77 && raw[1]==88 && raw[10]==99 && raw[11]==111);
}
"#,
    );
    for (dir, flags) in [
        ("plain", &["--portable-blocks"][..]),
        ("selected", &["--prove-asm"]),
        ("forced", &["--prove-asm", "--force-all-checks"]),
    ] {
        let report = build(&t, dir, flags);
        // The reverse model covers the checked decrement as well as
        // indexed accesses. It cannot be reduced to a single length test.
        let expected = if dir == "plain" { 0 } else { 23 };
        assert_eq!(report.matches(r#""disposition":"reverse_model""#).count(), expected);
        if dir != "plain" {
            assert!(report.contains(r#""indexed_column":2,"indexed_base":"x6","capacity":"w7""#));
            assert!(
                fs::read_to_string(t.0.join(dir).join("selection.lean"))
                    .unwrap()
                    .contains("Laser.Reverse.Indexed.Claim reverse0")
            );
        }
        t.run(
            "clang",
            &[
                "-O3",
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
