//! @ref LLP 0046.022#second-review — use the published objects from actual hosts.
use super::{LASER, Trial};
use std::fs;

const PROVIDER: &str = r#"const OFFSETS:Slice[u8]=b"\x03\x05"
pub record Item:
  value:u32

fn delta(i:u32)->u32:
  return as_u32(OFFSETS[i])

pub fn read_row(code:Slice[u8],i:u32)->Item:
  facets no_gc
  certify no_alloc
  let value=as_u32(code[i])+%delta(i:)
  return Item(value:)

pub fn extra(i:u32)->u32:
  return i+%7
"#;
const CALLER: &str = r#"from "provider.lsrk" import Item, read_row, extra
record Other:
  key:u32

fn delta(i:u32)->u32:
  return i+%2

pub fn consume(code:Slice[u8],i:u32)->u32:
  let item=read_row(code:,i:)
  return item.value+%delta(i:extra(i:))
"#;

fn fixture(label: &str) -> Trial {
    let t = Trial::new(label);
    t.write("provider.lsrk", PROVIDER);
    t.write("caller.lsrk", CALLER);
    t.write(
        "host.c",
        r#"#include "caller.h"
int main(void) {
    const uint8_t data[3] = {10, 20, 30};
    uint32_t value = 99;
    if (Kconsume((LaserSliceU8){data,3},0,&value) || value != EXPECTED) return 1;
    value = 99;
    if (Kconsume((LaserSliceU8){data,3},2,&value) != 1 || value != 99) return 2;
    if (Kconsume((LaserSliceU8){data,0},0,&value) != 1 || value != 99) return 3;
    return 0;
}
"#,
    );
    t
}

fn build(t: &Trial, entry: &str, dir: &str, extra: &[&str], ok: bool) -> String {
    let archive = format!("{dir}/libapp.a");
    let mut args = vec![
        "build",
        entry,
        "--release",
        "--lean",
        "--emit-abi",
        dir,
        "--static-lib",
        &archive,
        "--symbol-prefix",
        "K",
        "--json",
    ];
    args.extend_from_slice(extra);
    t.run(LASER, &args, ok)
}

fn run(t: &Trial, dir: &str, expected: u32) {
    t.run(
        "clang",
        &[
            "-std=c11",
            "-O3",
            "-I",
            dir,
            "host.c",
            &format!("{dir}/libapp.a"),
            &format!("-DEXPECTED={expected}"),
            "-o",
            "host",
        ],
        true,
    );
    t.run("./host", &[], true);
}

const HINT: &[&str] = &["--inline-record", "read_row"];

#[test]
fn edits_do_not_reuse_the_previous_body_or_pollute_ordinary_objects() {
    let t = fixture("imported-edits");
    let first = build(&t, "caller.lsrk", "first", HINT, true);
    for word in [
        r#""provider":"provider""#,
        r#""imported_calls":{"caller":1}"#,
        r#""copied_checks_emitted":2"#,
        r#""copied_rom_bytes":2"#,
    ] {
        assert!(first.contains(word), "{first}");
    }
    run(&t, "first", 22);
    let source = fs::read_to_string(t.0.join("first/caller.c")).unwrap();
    assert!(source.contains("static LASER_ALWAYS_INLINE uint32_t ZkCopied_read_row("));
    assert!(source.contains("extern uint32_t Kextra("));
    assert!(!source.contains("extern uint32_t ZkCopied_"));
    let plain = build(&t, "caller.lsrk", "plain", &[], true);
    assert!(plain.contains(r#""cache_hits":1"#), "{plain}");
    run(&t, "plain", 22);
    let warm = build(&t, "caller.lsrk", "warm", HINT, true);
    assert!(warm.contains(r#""cache_hits":1"#), "{warm}");
    run(&t, "warm", 22);

    t.write("provider.lsrk", &PROVIDER.replace(r"\x03", r"\x09"));
    build(&t, "caller.lsrk", "rom", HINT, true);
    run(&t, "rom", 28);
    t.write(
        "provider.lsrk",
        &PROVIDER.replace("as_u32(OFFSETS[i])", "as_u32(OFFSETS[i])+%100"),
    );
    build(&t, "caller.lsrk", "edited", HINT, true);
    run(&t, "edited", 122);
    run(&t, "first", 22);
    let plain = build(&t, "caller.lsrk", "ordinary", &[], true);
    assert!(plain.contains(r#""cache_hits":2"#), "{plain}");
    run(&t, "ordinary", 122);
    t.write(
        "provider.lsrk",
        &PROVIDER.replace(
            "  return as_u32(OFFSETS",
            "  if i>=2: return 0\n  return as_u32(OFFSETS",
        ),
    );
    let safe = build(&t, "caller.lsrk", "guarded", HINT, true);
    assert!(
        safe.contains(r#""copied_checks_emitted":1,"copied_checks_elided":1"#),
        "{safe}"
    );
    t.write("provider.lsrk", PROVIDER);
    let restored = build(&t, "caller.lsrk", "restored", HINT, true);
    assert!(
        restored.contains(r#""copied_checks_emitted":2,"copied_checks_elided":0"#),
        "{restored}"
    );
    run(&t, "restored", 22);
    t.write(
        "provider.lsrk",
        &format!("{PROVIDER}\nfn bad()->u32:\n  ensures result==3\n  return 2\n"),
    );
    let err = build(&t, "caller.lsrk", "broken", HINT, false);
    assert!(err.contains("failed ensures"), "{err}");
    assert!(!t.0.join("broken").exists());
}

#[test]
fn only_real_imports_count_including_multiple_consumers() {
    let t = fixture("imported-group");
    t.write("second.lsrk", &CALLER.replace("consume", "other"));
    t.write("both.lsrk","from \"caller.lsrk\" import consume\nfrom \"second.lsrk\" import other\npub fn both(code:Slice[u8])->u32:\n  return consume(code:,i:0)+%other(code:,i:1)\n");
    let json = build(&t, "both.lsrk", "group", HINT, true);
    assert!(
        json.contains(r#""imported_calls":{"caller":1,"second":1}"#),
        "{json}"
    );
    let huge = format!(
        "  let bytes=b\"{}\"\n  return as_u32(bytes[i])",
        "A".repeat(32769)
    );
    t.write(
        "provider.lsrk",
        &PROVIDER.replace("  return as_u32(OFFSETS[i])", &huge),
    );
    let err = build(&t, "both.lsrk", "large", HINT, false);
    assert!(err.contains("oversized byte literal"), "{err}");
    assert!(!t.0.join("large").exists());
    t.write("provider.lsrk", PROVIDER);
    let many = CALLER.replace(
        "  let item=read_row",
        &((0..8)
            .map(|i| format!("  let v{i}=read_row(code:,i:)\n"))
            .collect::<String>()
            + "  let item=read_row"),
    );
    t.write("caller.lsrk", &many);
    let err = build(&t, "caller.lsrk", "over", HINT, false);
    assert!(err.contains("found 9"), "{err}");
}

#[test]
fn rejects_unsupported_or_conflicting_requests_before_publication() {
    let t = fixture("imported-conflicts");
    for args in [
        &["--inline-record", "extra"][..],
        &["--inline-record", "missing"],
        &["--inline-record", "read_row", "--asm"],
        &["--inline-record", "read_row", "--tier1-only"],
        &["--inline-record", "read_row", "--inline-records"],
    ] {
        build(&t, "caller.lsrk", "out", args, false);
        assert!(!t.0.join("out").exists());
    }
    t.write(
        "provider.lsrk",
        &PROVIDER.replace("fn delta", "pub fn delta"),
    );
    let error = build(&t, "caller.lsrk", "out", HINT, false);
    assert!(error.contains("needs private"), "{error}");
    t.write(
        "provider.lsrk",
        &PROVIDER.replace("const OFFSETS", "pub const OFFSETS"),
    );
    build(&t, "caller.lsrk", "out", HINT, false);
    assert!(!t.0.join("out").exists());
    assert!(!fs::read_dir(&t.0).unwrap().any(|f| {
        f.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".laser-inline-")
    }));
    t.write("provider.lsrk", PROVIDER);
    build(&t, "caller.lsrk", "out", HINT, true);
    build(&t, "caller.lsrk", "out", HINT, false);
    run(&t, "out", 22);
}

#[test]
fn full_decoder_keeps_lean_decisions_and_all_check_override() {
    let t = fixture("imported-checks");
    t.write(
        "cache_use.lsrk",
        include_str!("../../../../examples/ibex3/bytecode/cache_use.lsrk"),
    );
    t.write(
        "decode.lsrk",
        include_str!("../../../../examples/ibex3/bytecode/decode.lsrk"),
    );
    for (dir, emitted, elided) in [("lean", 18, 11), ("forced", 29, 0)] {
        let mut args = vec!["--inline-record", "decode_inst"];
        if dir == "forced" {
            args.push("--force-all-checks");
        }
        let json = build(&t, "cache_use.lsrk", dir, &args, true);
        assert!(
            json.contains(&format!(
                r#""copied_checks_emitted":{emitted},"copied_checks_elided":{elided}"#
            )),
            "{json}"
        );
        let code = fs::read_to_string(t.0.join(dir).join("cache_use.c")).unwrap();
        assert!(!code.contains("Kdecode_inst("));
        assert!(code.contains("ZkCopied_decode_inst("));
    }
}

#[test]
fn caller_certificate_blocks_publication_cold_and_warm() {
    let t = fixture("imported-cert");
    let bad = format!("{CALLER}\nfn check_limit(x:u32)->u32:\n  certify no_trap\n  return x+1\n");
    for dir in ["cold", "warm"] {
        t.write("caller.lsrk", &bad);
        let error = build(&t, "caller.lsrk", dir, HINT, false);
        assert!(error.contains("failed certify no_trap"), "{error}");
        assert!(!t.0.join(dir).exists());
        if dir == "cold" {
            t.write("caller.lsrk", CALLER);
            build(&t, "caller.lsrk", "valid", HINT, true);
        }
    }
    run(&t, "valid", 22);
}

#[test]
fn published_c_has_the_same_behavior_and_the_copy_stays_private() {
    let t = fixture("imported-binding");
    build(&t, "caller.lsrk", "bundle", HINT, true);
    t.run(
        "clang",
        &[
            "-std=c11",
            "-O3",
            "-fno-strict-aliasing",
            "-ffp-contract=off",
            "-fno-fast-math",
            "-I",
            "bundle",
            "host.c",
            "bundle/caller.c",
            "bundle/provider.c",
            "-DEXPECTED=22",
            "-o",
            "rebuilt",
        ],
        true,
    );
    t.run("./rebuilt", &[], true);
    let names = t.run("nm", &["-g", "bundle/libapp.a"], true);
    assert!(!names.contains("ZkCopied_"), "{names}");
    assert_eq!(names.matches("Kread_row").count(), 1, "{names}");
}
