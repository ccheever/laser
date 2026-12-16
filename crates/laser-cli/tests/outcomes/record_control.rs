//! @ref LLP 0046.021#decision-test — both choices must survive together.
use super::{LASER, Trial};
use laser_syntax::compact;
const SRC: &str = include_str!("../../../../examples/direct/results.lsrk");
const DECODE: &str = include_str!("../../../../examples/ibex3/bytecode/decode.lsrk");

#[test]
fn record_hint_preserves_both_native_modes_and_rejects_conflicts() {
    let (beam, variants) = compact::lower_with_asm(SRC).unwrap();
    let (m, _) = laser_ir::elaborate_k("multi", &beam, &[], None);
    let emit = |check, name| {
        laser_emit_c::emit_assembly_with_record(
            &m,
            &variants,
            "arm64",
            check,
            Default::default(),
            Some(name),
        )
    };
    for check in [true, false] {
        let code = emit(check, "decode").unwrap().c_source;
        let hint = "__attribute__((always_inline)) uint32_t laser_decode(";
        assert_eq!(code.matches(hint).count(), 2);
        assert!(code.contains("ubfx x10, x9, #0, #4"));
        assert_eq!(code.contains("differential assembly"), check);
        assert!(
            emit(check, "parts")
                .err()
                .unwrap()
                .contains("assembly function")
        );
        assert!(emit(check, "missing").is_err());
    }
    let t = Trial::new("native-hint");
    t.write("multi.lsrk", SRC);
    let args = [
        "build",
        "multi.lsrk",
        "--release",
        "--inline-record",
        "decode",
        "--emit-abi",
        ".",
        "--json",
        "--check-asm",
    ];
    for option in [
        "--asm",
        "--check-asm",
        "--lean",
        "--inline-records",
        "--guard-loops",
    ] {
        let mut invalid = args.to_vec();
        invalid.push(option);
        t.run(LASER, &invalid, false);
    }
    t.run(LASER, &args[..8], false);
    if cfg!(target_arch = "aarch64") {
        let json = t.run(LASER, &args, true);
        for item in [
            r#""trusted_inline_record_hints":["decode"]"#,
            r#""mode":"differential""#,
            r#""lean_ir":null"#,
            r#""checks_elided":0"#,
        ] {
            assert!(json.contains(item), "{json}");
        }
        t.write(
            "multi.lsrk",
            &SRC.replace(
                "  return parts(desc:)",
                "  certify no_alloc\n  return parts(desc:)",
            ),
        );
        assert!(
            t.run(LASER, &args, false)
                .contains("certification cannot cover")
        );
    }
}

#[test]
fn local_field_membership_consumes_a_shared_record_result() {
    let t = Trial::new("record-use");
    let src = include_str!("../../../../examples/ibex3/bytecode/cache_use.lsrk");
    t.write("cache_use.lsrk", src);
    t.write(
        "decode.lsrk",
        &DECODE.replace("pub record Instruction", "record Instruction"),
    );
    let args = ["build", "cache_use.lsrk", "--release", "--emit-abi", "."];
    let log = t.run(LASER, &args, false);
    assert!(
        log.contains("LSR0203") && log.contains("record result is private"),
        "{log}"
    );
    t.write("decode.lsrk", DECODE);
    t.run(LASER, &args, true);
    t.run(LASER, &["test", "cache_use.lsrk"], true);
}

#[test]
fn native_call_sites_must_exist_and_remain_nonrecursive() {
    let try_source = |src: &str| {
        let (beam, variants) = compact::lower_with_asm(src).unwrap();
        let (m, _) = laser_ir::elaborate_k("multi", &beam, &[], None);
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        laser_emit_c::emit_assembly_with_record(
            &m,
            &variants,
            "arm64",
            false,
            Default::default(),
            Some("decode"),
        )
        .map(|b| b.c_source)
    };
    let recursive = SRC.replace("return parts(desc:)", "return decode(desc:)");
    assert!(try_source(&recursive).unwrap_err().contains("recursive"));
    // No selected assembly body can be the sole caller in the portable IR.
    let caller = SRC
        .replace("let p=decode(desc:0xab32)", "let p=parts(desc:0xab32)")
        .replacen(
            "return Parts(width:desc&15,shape:(desc>>4)&15,opcode:(desc>>8)&255)",
            "return decode(desc:)",
            1,
        );
    assert!(try_source(&caller).is_err());
    let kept = try_source(&SRC.replacen("block inline", "block", 1)).unwrap();
    assert!(kept.contains("static __attribute__((noinline)) uint32_t laser_parts("));
}

#[test]
#[cfg(target_arch = "aarch64")]
fn a_dead_field_still_traps_through_a_named_record_call() {
    let t = Trial::new("native-unused");
    let src = SRC.replace("let p=parts(desc:)", "let p=decode(desc:)");
    t.write(
        "caller.c",
        r#"#include "multi.h"
int main(void) {
    uint64_t width = 99;
    if (laser_only_width(2, &width) || width != 2) return 1;
    width = 99;
    uint32_t status = laser_only_width(0x0996, &width);
    return status != EXPECTED || width != (EXPECTED ? 99 : 6);
}
"#,
    );
    for (mode, expected) in [("--asm", "0"), ("--check-asm", "4")] {
        let text = if expected == "4" {
            src.replacen("x11, x9, #4, #4", "x11, x9, #4, #3", 1)
                .replacen("0xd3441d2b", "0xd344192b", 1)
        } else {
            src.clone()
        };
        t.write("multi.lsrk", &text);
        t.run(
            LASER,
            &[
                "build",
                "multi.lsrk",
                "--release",
                mode,
                "--inline-record",
                "decode",
                "--emit-abi",
                ".",
                "--static-lib",
                "libmulti.a",
            ],
            true,
        );
        t.run(
            "clang",
            &[
                "-O3",
                "-std=c11",
                "caller.c",
                "libmulti.a",
                &format!("-DEXPECTED={expected}"),
                "-o",
                "caller",
            ],
            true,
        );
        t.run("./caller", &[], true);
    }
}
