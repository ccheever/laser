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
    let text = fs::read_to_string(t.0.join("ok/selection.lean")).unwrap();
    assert!(text.contains("theorem count_loop"));
    assert!(!text.contains("theorem projection") && !text.contains("theorem peak_lt"));
}

#[test]
fn integer_pairs_observe_word_order_and_view_guards() {
    let t = Trial::new("proof-word-pairs");
    let mut src = String::from(
        r#"pub fn first(data:Slice[u64])->u64:
  unsafe asm arm64 fixed "ldp x0, x1, [x0]" "ret" words 0xa9400400 0xd65f03c0
  facets no_gc
  let a=data[0]
  let b=data[1]
  return a

record Ends:
  lo:u64
  hi:u64

@export_abi
pub fn ends(data:Slice[u64])->Ends:
  unsafe asm arm64 block inputs x12 outputs hi x12 lo x15 "ldp x15, x12, [x12]"
  facets no_gc
  let a=data[0]
  let b=data[1]
  return Ends(lo:a,hi:b)
"#,
    );
    let mut host = String::from(
        r#"#include "entry.h"
int main(void) {
    _Alignas(16) uint64_t storage[10] = {0};
    uint64_t *w = storage + 1;
    for(unsigned i=0;i<9;i++) w[i] = 0x100000000000000ULL * (11 + i*i) + (i+1)*(i+1);
    for(unsigned j=0;j<=8;j++) {
    if(j) w[j-1]^=0x950000000018f7eaULL;
    uint64_t first=0;
    if(laser_first((LaserSliceU64){w,2}, &first) || first!=w[0]) return 3;
    Ends ends = {17, 19};
    if(laser_ends((LaserSliceU64){w,1}, &ends)!=1 || ends.lo!=17 || ends.hi!=19) return 1;
    if(laser_ends((LaserSliceU64){w,2}, &ends) || ends.lo!=w[0] || ends.hi!=w[1]) return 2;
"#,
    );
    for (n, code, expr) in [
        (2, r#""ldp x0, x3, [x0]" "sub x0, x0, x3""#, "a0-%a1"),
        (4, r#""ldp q7, q0, [x0]" "umov w0, v0.b[15]""#, "a3>>56"),
        (
            6,
            r#""ldp q6, q3, [x0, #16]" "ldp x4, x0, [x0]" "umov w5, v6.b[0]" "sub x0, x0, x5""#,
            "a1-%(a2&255)",
        ),
        (
            8,
            r#""ldp x4, x7, [x0, #48]" "ldr q2, [x0]" "ldp q0, q1, [x0, #16]" "sub x0, x7, x4""#,
            "a7-%a6",
        ),
    ] {
        src.push_str(&format!("\npub fn read{n}(data:Slice[u64])->u64:\n  unsafe asm arm64 fixed {code} \"ret\"\n  facets no_gc\n"));
        for j in 0..n {
            src.push_str(&format!("  let a{j}=data[{j}]\n"));
        }
        src.push_str(&format!("  return {expr}\n"));
        let want = ["w[0]-w[1]", "w[3]>>56", "w[1]-(w[2]&255)", "w[7]-w[6]"][n / 2 - 1];
        host.push_str(&format!(
            r#"
    for(unsigned len=0;len<={n}+1;len++) {{
        uint64_t v=42;
        uint32_t st=laser_read{n}((LaserSliceU64){{w,len}}, &v);
        if(len<{n} ? st!=1 || v!=42 : st || v!=({want})) return {n}+10;
    }}
"#
        ));
    }
    host.push_str("if(j) w[j-1]^=0x950000000018f7eaULL; } return 0; }\n");
    let log = reject(&t, &src.replace("x15, x12, [x12]", "x12, x15, [x12]"), &[]);
    assert!(
        log.contains("Lean did not prove the selected computation")
            && log.contains("error:")
            && !log.contains("timeout"),
        "{log}"
    );
    let words = include_str!("../../../../examples/ibex3/bytecode/words.lsrk");
    let wrong = words.replace("orr x9, x9, x10", "eor x9, x9, x10");
    let log = reject(&t, &wrong, &[]);
    assert!(
        log.contains("Lean did not prove the selected computation")
            && log.contains("error:")
            && !log.contains("timeout"),
        "{log}"
    );
    t.write("entry.lsrk", &src);
    let report = t.run(LASER, &args("out", "out/lib.a"), true);
    assert!(report.contains(r#""element_bytes":8,"prefix_elements":6"#));
    assert!(report.contains(r#""displaced_prefix_sites":24"#));
    t.write("word.c", &host);
    t.run(
        "clang",
        &["-Iout", "word.c", "out/lib.a", "-o", "host"],
        true,
    );
    t.run("./host", &[], true);
}

// @ref LLP 0046.031#revision — equal pointers are not equal lengths.
const MIXED: &str = r#"@export_abi
pub fn mixed(bytes:Slice[u8], salt:u64, data:Slice[u64])->u64:
  unsafe asm arm64 fixed "ldp x7, x8, [x2, #16]" "ldp x9, x10, [x2]" "ldp x0, x2, [x0]" "bic x0, x7, x0" "eor x0, x0, x1" "orr x0, x0, x2" "ret"
  facets no_gc
  let a=bytes.read_u64_le(0)
  let b=data[0]
  let c=data[1]
  let d=bytes.read_u64_le(8)
  let e=data[2]
  let f=data[3]
  return ((e&(a^0xffffffffffffffff))^salt)|d

fn inner(left,right:Slice[u64], salt:u64)->u64:
  unsafe asm arm64 block inline inputs x15 x14 x9 output x14 "ldp x1, x15, [x15]" "ldp x3, x4, [x14]" "subs x2, x1, x3" "bic x9, x9, x4" "csel x14, x15, x9, eq"
  facets no_gc
  let a=left[0]
  let b=left[1]
  let c=right[0]
  let d=right[1]
  if a==c:
    return b
  else:
    return salt&(d^0xffffffffffffffff)

@export_abi
pub fn inline_use(a:Slice[u64], b:Slice[u64], x:u64)->u64:
  facets no_gc
  return inner(left:a,right:b,salt:x)^x
"#;

#[test]
fn several_views_preserve_input_identity_and_status() {
    let t = Trial::new("several-views");
    t.write("entry.lsrk", MIXED);
    let report = t.run(LASER, &args("out", "out/lib.a"), true);
    for text in [
        r#""prefix_guards":4"#,
        r#""displaced_prefix_sites":10"#,
        r#""prefix_bytes":16,"guarded_sites":[0, 3]"#,
        r#""prefix_bytes":32,"guarded_sites":[1, 2, 4, 5]"#,
    ] {
        assert!(report.contains(text), "{report}");
    }
    let text = fs::read_to_string(t.0.join("out/selection.lean")).unwrap();
    assert!(
        text.contains("def machine (p : Program)") && text.contains("def portable (p : Program)")
    );
    assert!(!text.contains("theorem count_loop") && !text.contains("theorem peak_lt"));
    let c = fs::read_to_string(t.0.join("out/entry.c")).unwrap();
    let before = c
        .split_once("result = laser___k_fixed_mixed(l_0.ptr, l_1, l_2.ptr)")
        .unwrap()
        .0;
    assert!(before.contains("if (l_0.len < 16u) return LASER_TRAP_BOUNDS;"));
    assert!(before.contains("if (l_2.len < 4u) return LASER_TRAP_BOUNDS;"));
    for r in [9, 14, 15] {
        assert!(c.contains(&format!(r#""+&r"(kr{r})"#)))
    }
    t.write(
        "host.c",
        r#"#include "entry.h"
int main(void) {
    const uint64_t w[]={0x9100123412005001,0x7310,0xa728f91640008008,0x1234005500117021,0xfeff0203};
    uint64_t salt=0x1357986424681357;
    for (unsigned i=0;i<=18;i++) for(unsigned j=0;j<=5;j++) {
        uint64_t out=42;
        unsigned st=laser_mixed((LaserSliceU8){(const uint8_t*)w,i},salt,(LaserSliceU64){w,j},&out);
        if(i<16 || j<4 ? (st!=1||out!=42) : (st||out!=(((w[2]&~w[0])^salt)|w[1]))) return 1;
    }
    for(unsigned k=0;k<3;k++) for(unsigned i=0;i<=3;i++) for(unsigned j=0;j<=3;j++) {
        uint64_t out=42;
        unsigned st=laser_inline_use((LaserSliceU64){w,i},(LaserSliceU64){w+k,j},salt,&out);
        if(i<2 || j<2 ? (st!=1||out!=42) : (st||out!=((k?(salt&~w[k+1]):w[1])^salt))) return 2;
    }
    return 0;
}
"#,
    );
    t.run(
        "clang",
        &["-Iout", "host.c", "out/lib.a", "-o", "host"],
        true,
    );
    t.run("./host", &[], true);
}

#[test]
fn swapped_bases_and_wrong_last_lane_do_not_prove() {
    let t = Trial::new("several-invalid");
    let src = include_str!("../../../../examples/ibex3/bytecode/transfer.lsrk");
    for bad in [
        src.replace("[x8]", "[TEMP]")
            .replace("[x9]", "[x8]")
            .replace("[TEMP]", "[x9]"),
        src.replace("umov x7, v7.d[1]", "umov x7, v7.d[0]"),
        src.replace("bic v0.16b, v0.16b, v2.16b", "bic v0.16b, v2.16b, v0.16b"),
    ] {
        let msg = reject(&t, &bad, &[]);
        assert!(
            msg.contains("Lean did not prove")
                && msg.contains("error:")
                && !msg.contains("timeout"),
            "{msg}"
        );
    }
}

#[test]
fn all_six_views_cover_384_bytes_without_aggregate_truncation() {
    let t = Trial::new("full-extent");
    let mut src = String::from("pub record Wide size 64 align 8:\n");
    let mut map = String::new();
    let mut values = vec![];
    for i in 0..8 {
        src.push_str(&format!("  p{i}:u64 at {}\n", 8 * i));
        map.push_str(&format!(" p{i} x{i}"));
        if i < 5 {
            values.push(format!("p{i}:f{i}^{}0", (b'a' + i as u8) as char));
        } else {
            values.push(format!("p{i}:f{i}"));
        }
    }
    src.push_str("\n@export_abi\npub fn wide(a,b,c,d,e,f:Slice[u64])->Wide:\n  unsafe asm arm64 block inputs x8 x9 x10 x11 x12 x13 outputs");
    src.push_str(&map);
    for r in 8..13 {
        src.push_str(&format!(
            r#" "ldp q0, q1, [x{r}, #32]" "ldr q2, [x{r}, #16]" "ldp x{r}, x15, [x{r}]""#
        ));
    }
    src.push_str(" \"ldp x0, x1, [x13]\" \"ldp x2, x3, [x13, #16]\" \"ldp x4, x5, [x13, #32]\" \"ldp x6, x7, [x13, #48]\"");
    for i in 0..5 {
        src.push_str(&format!(" \"eor x{i}, x{i}, x{}\"", i + 8));
    }
    src.push_str("\n  facets no_gc\n");
    for arg in 'a'..='f' {
        for i in 0..8 {
            src.push_str(&format!("  let {arg}{i}={arg}[{i}]\n"));
        }
    }
    src.push_str(&format!("  return Wide({})\n", values.join(",")));
    t.write("entry.lsrk", &src);
    let report = t.run(LASER, &args("out", "out/lib.a"), true);
    assert!(
        report.contains(r#""prefix_bytes":384"#)
            && report.contains(r#""prefix_guards":6"#)
            && report.contains(r#""displaced_prefix_sites":48"#),
        "{report}"
    );
    t.write(
        "host.c",
        r#"#include "entry.h"
#include <string.h>
int main(void){
    const uint64_t w[8]={1,2,3,4,5,6,7,0xaaaabbbbccccdddd}, other[5][8]={{13},{14},{15},{16},{17}};
    for(unsigned alias=0;alias<2;alias++) for (unsigned i=0;i<=6;i++) {
        Wide out={9,8,7,6,5,4,3,2}, initial=out;
        LaserSliceU64 s[6];
        for(unsigned j=0;j<6;j++)s[j]=(LaserSliceU64){(alias||j==5)?w:other[j],i==j?7:8};
        unsigned st=laser_wide(s[0],s[1],s[2],s[3],s[4],s[5],&out);
        uint64_t expected[8];
        memcpy(expected,w,64);
        for(unsigned j=0;j<5;j++)expected[j]^=s[j].ptr[0];
        if(i<6 ? st!=1||memcmp(&out,&initial,64) : st||memcmp(&out,expected,64))return 1;
    }
    return 0;
}
"#,
    );
    t.run(
        "clang",
        &["-Iout", "host.c", "out/lib.a", "-o", "host"],
        true,
    );
    t.run("./host", &[], true);
}

const LANES: &str = include_str!("../../../../examples/direct/lanes.lsrk");

// @ref LLP 0046.035#revision — only the current call owns its result.
// Failure, including an incorrect last field, cannot publish scratch.
#[test]
fn register_results_and_direct_stores_preserve_publication() {
    let t = Trial::new("result-placement");
    t.write("host.c",r#"#include "entry.h"
#include <string.h>
int main(void){
    const uint64_t w[]={0x9102030405060718,0x9817263544536271,0x7531345138180201};
    const uint64_t tag=0x8712145826387011;
    _Alignas(16) struct { uint64_t left; Triple out; uint64_t right; } s={23,{13,17,19},29};
    if ((uintptr_t)&s.out%16!=8) return 1;
    for(unsigned i=0;i<=3;i++){
        LaserSliceU64 in={w,i};
        for(unsigned j=0;j<=1;j++){
            const Triple old={0xf0000003,0x86ff0130,0xfeb40100};
            s.out=old;
            unsigned status=j?laser_fill(in,tag,&s.out):laser_split(in,tag,&s.out);
            if (s.left!=23 || s.right!=29) return 2;
            if (i<2 || MISMATCH) {
                if(status!=(i<2?LASER_TRAP_BOUNDS:LASER_TRAP_CONTRACT) || memcmp(&old,&s.out,sizeof old)) return 3;
            } else {
                Triple expected=j?(Triple){w[0],w[1],tag}:(Triple){w[1],tag+tag,w[0]};
                if (status || memcmp(&expected,&s.out,sizeof expected)) return 4;
            }
        }
        uint64_t out=57;
        unsigned st=laser_high(in,tag,&out);
        if(i<2 ? st!=1 || out!=57 : st || out!=(w[0]^w[1]^tag))return 5;
        if(laser_folded(tag,&out) || out!=tag*6)return 6;
    }
    return 0;
}
"#);
    let bad = LANES
        .replace(
            "first:hi,middle:tag+%tag,last:lo",
            "first:hi,middle:tag+%tag,last:hi",
        )
        .replace("first:lo,middle:hi,last:tag", "first:lo,middle:hi,last:lo");
    for (dir, flag, mismatch) in [
        ("proved", "--prove-asm", false),
        ("direct", "--asm", false),
        ("portable", "--portable-blocks", false),
        ("checked", "--check-asm", false),
        ("wrong", "--check-asm", true),
    ] {
        t.write("entry.lsrk", if mismatch { &bad } else { LANES });
        let archive = format!("{dir}/lib.a");
        let mut cmd = args(dir, &archive);
        cmd[2] = flag;
        let report = t.run(LASER, &cmd, true);
        if flag == "--prove-asm" {
            assert!(report.contains(r#""output_locations":["v7.d[1]", "x7", "v7.d[0]"]"#));
            assert!(report.contains(r#""output_locations":["x15", "x15", "x15"]"#));
            assert!(report.contains(r#""result_base":"x12","result_stores":2,"write_bytes":24"#));
            let code = fs::read_to_string(t.0.join("proved/entry.c")).unwrap();
            assert_eq!(code.matches(r#""=&w"(kv7)"#).count(), 2);
            assert!(code.contains(r#""+&r"(kr7), "=&w"(kv7)"#));
            assert!(code.contains(r#""=m"(*out_ret) : "r"(kdest)"#));
        }
        t.run(
            "clang",
            &[
                &format!("-I{dir}"),
                "host.c",
                &archive,
                &format!("-DMISMATCH={}", u8::from(mismatch)),
                "-o",
                "host",
            ],
            true,
        );
        t.run("./host", &[], true);
    }
    for wrong in [
        bad,
        LANES.replace(
            "str x7, [x12, #16]",
            "umov x1, v7.d[1]\" \"str x1, [x12, #16]",
        ),
    ] {
        let log = reject(&t, &wrong, &[]);
        assert!(
            log.contains("Lean did not prove") && !log.contains("timeout"),
            "{log}"
        );
    }
}

// @ref LLP 0046.035#revision — even an otherwise contiguous store
// must fit the actual declaration in all modes, without relying on Lean.
#[test]
fn result_extent_cannot_exceed_its_record() {
    let t = Trial::new("result-extent");
    let extra = LANES.replace("str x15, [x8]\"", "str x15, [x8]\" \"str x15, [x8, #24]\"");
    assert_ne!(extra, LANES);
    t.write("entry.lsrk", &extra);
    for flag in ["--prove-asm", "--check-asm", "--asm", "--portable-blocks"] {
        let dir = &flag[2..];
        let lib = format!("{dir}/lib.a");
        let mut a = args(dir, &lib);
        a[2] = flag;
        let log = t.run(LASER, &a, false);
        assert!(log.contains("extra output for Triple"), "{flag} {log}");
        assert!(!t.0.join(lib).exists());
    }
}

// @ref LLP 0046.036#revision — test the bridge with each input short.
// The enclosing graph validator would reject these before reaching changed.
#[test]
fn vector_difference_checks_three_prefixes_and_all_six_fields() {
    let src = include_str!("../../../../examples/ibex3/bytecode/walk.lsrk");
    let t = Trial::new("vector-difference");
    let bad = src.replace("eor v5.16b", "orr v5.16b");
    let msg = reject(&t, &bad, &[]);
    assert!(
        msg.contains("Lean did not prove") && !msg.contains("timeout"),
        "{msg}"
    );
    t.write("entry.lsrk", src);
    t.run(LASER, &args("out", "out/lib.a"), true);
    t.write("host.c",r#"#include "out/entry.c"
#include <string.h>
int main(void){
    uint64_t w[12]={0};
    const Step sent={1,2,3,4,5,6};
    for(unsigned shortarg=0; shortarg<3; ++shortarg){
        LaserSliceU64 v[3]={{w,4},{w+4,4},{w+8,4}};
        for(unsigned i=0;i<4;++i){
            Step out=sent;
            v[shortarg].len=i;
            if (laser_changed(v[0],v[1],v[2],&out)!=LASER_TRAP_BOUNDS ||
                memcmp(&out,&sent,sizeof out)) return 1;
        }
    }
    for(unsigned j=0;j<256;++j){
        const uint64_t high=UINT64_C(1)<<(j%64);
        memset(w,0,sizeof w);
        w[j/64]=high;
        LaserSliceU64 a={w,4}, b={w+4,4}, c={w+8,4};
        Step out=sent;
        if(laser_changed(a,b,c,&out))return 2;
        if(memcmp(&out,w,32) || out.lo!=(j/64%2 ? 0:high) || out.hi!=(j/64%2 ? high:0))return 3;
        if(laser_changed(a,b,a,&out) || out.lo || out.hi)return 4;
        if(laser_changed(a,a,c,&out) || out.a || out.b || out.c || out.d || out.lo || out.hi)return 5;
    }
    return 0;
}
"#);
    t.run("clang", &["-O3", "host.c", "-o", "host"], true);
    t.run("./host", &[], true);
}

// @ref LLP 0046.038#revision — cross the boundary through X and memory.
// A matching lane swap on entry and exit would mask a lowering error.
#[test]
fn paired_lane_inputs_match_external_values() {
    let t = Trial::new("lane-abi");
    let src = include_str!("../../../../examples/direct/arguments.lsrk");
    let bad = src.replacen("v7.d[1] x7 v7.d[0]", "v7.d[0] x7 v7.d[1]", 1);
    assert!(reject(&t, &bad, &[]).contains("Lean did not prove"));
    t.write("entry.lsrk", src);
    let log = t.run(LASER, &args("out", "out/lib.a"), true);
    assert!(log.contains(r#""input_locations":["v7.d[1]", "x7", "v7.d[0]", "x6"]"#));
    let code = fs::read_to_string(t.0.join("out/entry.c")).unwrap();
    for operand in [
        r#""+&w"(kv7)"#,
        r#""+&w"(kv5)"#,
        r#""+&w"(kv6)"#,
        r#""w"(kv1)"#,
    ] {
        assert_eq!(code.matches(operand).count(), 1);
    }
    for line in code.lines().filter(|l| l.contains("__asm__ volatile")) {
        assert!(
            !["\"v7\"", "\"v5\"", "\"v6\"", "\"v1\""]
                .iter()
                .any(|r| line.contains(r))
        );
    }
    t.write("host.c",r#"#include "out/entry.c"
int main(void) {
    uint64_t a[]={0x5555555555555555ULL,0xf010203040506070ULL};
    for(unsigned i=0;i<64;++i) {
        uint64_t h=(uint64_t)1<<i,l=~h,b=0xb7549422,u;
        Pair p={17,19};
        if(laser_scatter(h,(LaserSliceU64){a,1},l,b,&p)!=LASER_TRAP_BOUNDS || p.lo!=17 || p.hi!=19) return 1;
        if(laser_scatter(h,(LaserSliceU64){a,2},l,b,&p) || p.lo!=(l^a[0]) || p.hi!=(h^a[1]^b)) return 2;
        if(laser_save(h,l,&p) || p.lo!=l || p.hi!=h) return 3;
        if(laser_reuse(l,h,&p) || p.lo!=l || p.hi!=h) return 4;
        if(laser_discard(l,h,&u) || u!=h) return 5;
    }
    return 0;
}"#);
    for level in ["-O0", "-O2", "-O3"] {
        t.run("clang", &[level, "host.c", "-o", "host"], true);
        t.run("./host", &[], true);
    }
    let wrong = code.replace("(kpair){l_2, l_0}", "(kpair){l_0, l_2}");
    assert_ne!(wrong, code);
    t.write("out/entry.c", &wrong);
    t.run("clang", &["-O3", "host.c", "-o", "host"], true);
    t.run("./host", &[], false);
}

// @ref LLP 0046.039#revision — independently check every vector
// input and all four output registers through the real inline caller.
#[test]
fn paired_lane_run_matches_scalar_steps() {
    let t = Trial::new("lane-run");
    let src = include_str!("../../../../examples/ibex3/bytecode/carry.lsrk");
    t.write("entry.lsrk", src);
    t.run(LASER, &args("out", "out/lib.a"), true);
    t.write(
        "host.c",
        r#"#include "out/entry.c"
#include <string.h>
int main(void) {
    uint64_t source[33], x[32], y[32], expected[4];
    for (unsigned i=0;i<33;i++) source[i]=0x9e3779b97f4a7c15ULL*(i+1);
    for (unsigned offset=0;offset<2;offset++) for(unsigned n=0;n<=32;n++) {
        for(unsigned z=0;z<5;z++) {
            memset(x,0x55,sizeof x); memset(y,0x77,sizeof y);
            uint64_t ok=9;
            uint32_t status=laser_run((LaserSliceU64){source,n+(z==1)},
                (LaserSliceU64){source+offset,n+(z==2)},
                (LaserMutSliceU64){x,n-(z==3 && n>0)},
                (LaserMutSliceU64){y,n-(z==4 && n>0)},&ok);
            if(status || ok!=(!(n%4) && (z==0 || (n==0 && z>=3)))) return 1;
            for(unsigned j=ok?n:0;j<32;j++)
                if(x[j]!=0x5555555555555555ULL || y[j]!=0x7777777777777777ULL) return 2;
            if(!ok) continue;
            memset(expected,0,sizeof expected);
            for(unsigned i=n;i>0;i-=4) for(unsigned j=0;j<4;j++) {
                unsigned k=i-4+j;
                uint64_t bits=expected[j]&~source[k];
                expected[j]=bits|source[k+offset];
                if(y[k]!=bits || x[k]!=expected[j]) return 3;
            }
        }
    }
    return 0;
}"#,
    );
    for level in ["-O0", "-O2", "-O3"] {
        t.run("clang", &[level, "host.c", "-o", "host"], true);
        t.run("./host", &[], true);
    }
}
