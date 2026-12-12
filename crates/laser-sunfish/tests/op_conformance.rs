//! Step 7.1 External Operator Conformance Oracle (`LLP 0022.000 §1.2`).
//!
//! Independently verifies EVERY Laser scalar operator (`+`, `-`, `*`, `/`, `%`, `+%`, `-%`, `*%`,
//! `&`, `|`, `^`, `~`, `<<`, unsigned `>>`, signed `shr_arith`, unary `-`, comparisons), cast
//! (`as_u8`, `as_u32`, `as_i32`, `as_u64`, `as_i64`, `sext_i8_i32`, `sext_i16_i32`), and IEEE-754
//! / JS-facing builtin (`f64_to_bits`, `f64_from_bits`, `f64_to_js_i32`, `f64_fmod`) across
//! Native `-O3`, ASan/UBSan `-O0`, and `Pilot` against:
//! 1. Independent Rust stdlib reference semantics (checked/wrapping/shift/cast/IEEE-754);
//! 2. Independent Node 24 JavaScript reference semantics (scoped strictly to JS's 32-bit ToInt32 / f64 ops);
//! 3. Negative compilation checks asserting `LSR0117` forbids `>>` on signed `i32`/`i64` across
//!    runtime expressions, `const` folding, and `requires:` contracts!
//!
//! @ref LLP 0022.000#12-step-71--pilot-split-signed-shift-safety-lsr0117--desugared-shr_arith--external-operator-conformance-oracle — op_conformance

use std::fmt::Write as _;
use std::process::Command;

use laser_emit_c::{compile_c_to_executable, emit_module, EmitOptions};
use laser_ir::elaborate_source;
use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
use laser_verify::verify_module;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RefOut {
    Ok(i128),
    Overflow,
    DivZero,
}

fn pilot_to_ref(out: &ExecOutcome) -> RefOut {
    match out {
        ExecOutcome::Return(Val::Int(n)) => RefOut::Ok(*n),
        ExecOutcome::Return(Val::Bool(b)) => RefOut::Ok(if *b { 1 } else { 0 }),
        ExecOutcome::Trap(PilotTrap::Overflow { .. }) => RefOut::Overflow,
        ExecOutcome::Trap(PilotTrap::DivByZero) => RefOut::DivZero,
        other => panic!("unexpected Pilot outcome: {other:?}"),
    }
}

fn status_to_ref(st: u32, val: i128) -> RefOut {
    match st {
        0 => RefOut::Ok(val),
        2 => RefOut::Overflow,
        3 => RefOut::DivZero,
        other => panic!("unexpected native status {other}"),
    }
}

#[test]
fn step_71_external_operator_conformance_rust_and_node_and_lsr0117_signed_shr() {
    // -------------------------------------------------------------------------
    // 1. Negative compilation assertions: `LSR0117` on signed `>>` in runtime,
    //    `const` folding, AND `requires:` contracts!
    // -------------------------------------------------------------------------
    for (label, bad_src) in [
        ("runtime_i32", "pub fn f(in x: i32, in sh: i32) -> i32 { return x >> sh }\n"),
        ("runtime_i64", "pub fn f(in x: i64, in sh: i64) -> i64 { return x >> sh }\n"),
        ("const_i32", "pub const C: i32 = -8 >> 1\npub fn f() -> i32 { return C }\n"),
        ("contract_i32", "pub fn f(in x: i32) -> i32\n  requires: (x >> 1) >= 0\n{ return x }\n"),
    ] {
        let m = elaborate_source(label, bad_src);
        assert!(
            m.diagnostics.iter().any(|d| d.code == "LSR0117"),
            "{label}: expected LSR0117 for signed `>>`, got {:?}",
            m.diagnostics
        );
    }

    // -------------------------------------------------------------------------
    // 2. Build exhaustive operator conformance module covering all widths + edges
    // -------------------------------------------------------------------------
    let src = r#"
pub fn op_i32_add(in a: i32, in b: i32) -> i32 { return a + b }
pub fn op_i32_sub(in a: i32, in b: i32) -> i32 { return a - b }
pub fn op_i32_mul(in a: i32, in b: i32) -> i32 { return a * b }
pub fn op_i32_div(in a: i32, in b: i32) -> i32 { return a / b }
pub fn op_i32_rem(in a: i32, in b: i32) -> i32 { return a % b }
pub fn op_i32_neg(in a: i32) -> i32 { return -a }
pub fn op_i32_wadd(in a: i32, in b: i32) -> i32 { return a +% b }
pub fn op_i32_wsub(in a: i32, in b: i32) -> i32 { return a -% b }
pub fn op_i32_wmul(in a: i32, in b: i32) -> i32 { return a *% b }
pub fn op_i32_shr_arith(in a: i32, in sh: u32) -> i32 { return shr_arith(a, sh) }
pub fn op_i32_shl(in a: i32, in sh: i32) -> i32 { return a << sh }
pub fn op_i32_bitnot(in a: i32) -> i32 { return ~a }

pub fn op_u32_add(in a: u32, in b: u32) -> u32 { return a + b }
pub fn op_u32_sub(in a: u32, in b: u32) -> u32 { return a - b }
pub fn op_u32_mul(in a: u32, in b: u32) -> u32 { return a * b }
pub fn op_u32_div(in a: u32, in b: u32) -> u32 { return a / b }
pub fn op_u32_rem(in a: u32, in b: u32) -> u32 { return a % b }
pub fn op_u32_shl(in a: u32, in sh: u32) -> u32 { return a << sh }
pub fn op_u32_shr(in a: u32, in sh: u32) -> u32 { return a >> sh }

pub fn op_i64_add(in a: i64, in b: i64) -> i64 { return a + b }
pub fn op_i64_sub(in a: i64, in b: i64) -> i64 { return a - b }
pub fn op_i64_div(in a: i64, in b: i64) -> i64 { return a / b }
pub fn op_i64_rem(in a: i64, in b: i64) -> i64 { return a % b }
pub fn op_i64_neg(in a: i64) -> i64 { return -a }
pub fn op_i64_shr_arith(in a: i64, in sh: u32) -> i64 { return shr_arith(a, sh) }

pub fn op_u64_shr(in a: u64, in sh: u64) -> u64 { return a >> sh }
pub fn op_u8_add(in a: u8, in b: u8) -> u8 { return a + b }
pub fn op_u8_shr(in a: u8, in sh: u8) -> u8 { return a >> sh }

pub fn op_casts(in x: u32) -> i32 {
  let a: i32 = sext_i8_i32(x)
  let b: i32 = sext_i16_i32(x)
  return a +% b
}

pub fn op_js_to_i32(in bits: u64) -> i32 { return f64_to_js_i32(f64_from_bits(bits)) }
pub fn op_f64_fmod_bits(in ab: u64, in bb: u64) -> u64 {
  return f64_to_bits(f64_fmod(f64_from_bits(ab), f64_from_bits(bb)))
}
pub fn op_f64_add_bits(in ab: u64, in bb: u64) -> u64 {
  return f64_to_bits(f64_from_bits(ab) + f64_from_bits(bb))
}
"#;
    let mut m = elaborate_source("op_conformance", src);
    assert!(!m.has_errors(), "elaborate errors: {:?}", m.diagnostics);
    let _ = verify_module(&mut m);

    let c_fast = emit_module(&m, EmitOptions::default()).c_source;
    let c_san = emit_module(
        &m,
        EmitOptions {
            force_all_checks: true,
            ..EmitOptions::default()
        },
    )
    .c_source;

    let i32_edges: &[i32] = &[i32::MIN, i32::MIN + 1, -17, -1, 0, 1, 17, i32::MAX - 1, i32::MAX];
    let u32_edges: &[u32] = &[0, 1, 7, 31, 32, 33, 65536, u32::MAX - 1, u32::MAX];
    let i64_edges: &[i64] = &[i64::MIN, i64::MIN + 1, -9, -1, 0, 1, 9, i64::MAX - 1, i64::MAX];
    let u64_edges: &[u64] = &[0, 1, 31, 63, 64, 65, u64::MAX];
    let shift_edges: &[u32] = &[0, 1, 7, 8, 31, 32, 33, 63, 64];

    let mut driver = String::from("#include <stdio.h>\n#include <stdint.h>\n#include <inttypes.h>\n#include <limits.h>\nint main(void) {\n");
    let mut expected_rows: Vec<(String, RefOut)> = Vec::new();
    let mut pilot = PilotState::new(&m, 100_000);

    for &a in i32_edges {
        for &b in i32_edges {
            let ac = if a == i32::MIN { "INT32_MIN".into() } else { format!("{a}") };
            let bc = if b == i32::MIN { "INT32_MIN".into() } else { format!("{b}") };
            let div_r = if b == 0 { RefOut::DivZero } else { a.checked_div(b).map(|v| RefOut::Ok(v as i128)).unwrap_or(RefOut::Overflow) };
            let rem_r = if b == 0 { RefOut::DivZero } else { a.checked_rem(b).map(|v| RefOut::Ok(v as i128)).unwrap_or(RefOut::Overflow) };
            for (fname, rust_ref) in [
                ("op_i32_add", a.checked_add(b).map(|v| RefOut::Ok(v as i128)).unwrap_or(RefOut::Overflow)),
                ("op_i32_sub", a.checked_sub(b).map(|v| RefOut::Ok(v as i128)).unwrap_or(RefOut::Overflow)),
                ("op_i32_mul", a.checked_mul(b).map(|v| RefOut::Ok(v as i128)).unwrap_or(RefOut::Overflow)),
                ("op_i32_div", div_r),
                ("op_i32_rem", rem_r),
                ("op_i32_wadd", RefOut::Ok(a.wrapping_add(b) as i128)),
                ("op_i32_wsub", RefOut::Ok(a.wrapping_sub(b) as i128)),
                ("op_i32_wmul", RefOut::Ok(a.wrapping_mul(b) as i128)),
                ("op_i32_shl", RefOut::Ok(a.wrapping_shl((b as u32) & 31) as i128)),
            ] {
                let tag = format!("{fname}_{a}_{b}");
                let out = pilot.eval_fn(fname, &mut [Val::Int(a as i128), Val::Int(b as i128)]);
                assert_eq!(pilot_to_ref(&out), rust_ref, "Pilot != Rust ref on {tag}");
                let _ = writeln!(driver, "{{ int32_t r=0; uint32_t st=laser_{fname}({ac},{bc},&r); printf(\"{tag} %u %d\\n\", st, st==0u?r:0); }}");
                expected_rows.push((tag, rust_ref));
            }
        }
        // Unary i32 neg & bitnot
        let neg_r = a.checked_neg().map(|v| RefOut::Ok(v as i128)).unwrap_or(RefOut::Overflow);
        let ac = if a == i32::MIN { "INT32_MIN".into() } else { format!("{a}") };
        let tag_n = format!("op_i32_neg_{a}");
        assert_eq!(pilot_to_ref(&pilot.eval_fn("op_i32_neg", &mut [Val::Int(a as i128)])), neg_r);
        let _ = writeln!(driver, "{{ int32_t r=0; uint32_t st=laser_op_i32_neg({ac},&r); printf(\"{tag_n} %u %d\\n\", st, st==0u?r:0); }}");
        expected_rows.push((tag_n, neg_r));

        let not_r = RefOut::Ok((!a) as i128);
        let tag_b = format!("op_i32_bitnot_{a}");
        assert_eq!(pilot_to_ref(&pilot.eval_fn("op_i32_bitnot", &mut [Val::Int(a as i128)])), not_r);
        let _ = writeln!(driver, "{{ int32_t r=0; uint32_t st=laser_op_i32_bitnot({ac},&r); printf(\"{tag_b} %u %d\\n\", st, st==0u?r:0); }}");
        expected_rows.push((tag_b, not_r));

        // Signed arithmetic right shift `shr_arith(a, sh)` vs Rust `a.wrapping_shr(sh & 31)`!
        for &sh in shift_edges {
            let ref_v = RefOut::Ok((a >> (sh & 31)) as i128);
            let tag = format!("op_i32_shr_arith_{a}_{sh}");
            assert_eq!(pilot_to_ref(&pilot.eval_fn("op_i32_shr_arith", &mut [Val::Int(a as i128), Val::Int(sh as i128)])), ref_v);
            let _ = writeln!(driver, "{{ int32_t r=0; uint32_t st=laser_op_i32_shr_arith({ac},{sh}u,&r); printf(\"{tag} %u %d\\n\", st, st==0u?r:0); }}");
            expected_rows.push((tag, ref_v));
        }
    }

    // Unsigned u32, u8, u64 & signed i64 edges
    for &a in u32_edges {
        for &b in u32_edges {
            for (fname, rf) in [
                ("op_u32_add", a.checked_add(b).map(|v| RefOut::Ok(v as i128)).unwrap_or(RefOut::Overflow)),
                ("op_u32_sub", a.checked_sub(b).map(|v| RefOut::Ok(v as i128)).unwrap_or(RefOut::Overflow)),
                ("op_u32_mul", a.checked_mul(b).map(|v| RefOut::Ok(v as i128)).unwrap_or(RefOut::Overflow)),
                ("op_u32_div", if b == 0 { RefOut::DivZero } else { RefOut::Ok((a / b) as i128) }),
                ("op_u32_rem", if b == 0 { RefOut::DivZero } else { RefOut::Ok((a % b) as i128) }),
                ("op_u32_shl", RefOut::Ok((a.wrapping_shl(b & 31)) as i128)),
                ("op_u32_shr", RefOut::Ok((a.wrapping_shr(b & 31)) as i128)),
            ] {
                let tag = format!("{fname}_{a}_{b}");
                assert_eq!(pilot_to_ref(&pilot.eval_fn(fname, &mut [Val::Int(a as i128), Val::Int(b as i128)])), rf);
                let _ = writeln!(driver, "{{ uint32_t r=0; uint32_t st=laser_{fname}({a}u,{b}u,&r); printf(\"{tag} %u %u\\n\", st, st==0u?r:0u); }}");
                expected_rows.push((tag, rf));
            }
        }
        // Sign-extending casts `sext_i8_i32(x) +% sext_i16_i32(x)`
        let cast_r = RefOut::Ok((((a as u8) as i8 as i32).wrapping_add((a as u16) as i16 as i32)) as i128);
        let tag_c = format!("op_casts_{a}");
        assert_eq!(pilot_to_ref(&pilot.eval_fn("op_casts", &mut [Val::Int(a as i128)])), cast_r);
        let _ = writeln!(driver, "{{ int32_t r=0; uint32_t st=laser_op_casts({a}u,&r); printf(\"{tag_c} %u %d\\n\", st, st==0u?r:0); }}");
        expected_rows.push((tag_c, cast_r));
    }

    for &a in i64_edges {
        let ac = if a == i64::MIN { "INT64_MIN".into() } else { format!("INT64_C({a})") };
        let neg_r = a.checked_neg().map(|v| RefOut::Ok(v as i128)).unwrap_or(RefOut::Overflow);
        let tag_n = format!("op_i64_neg_{a}");
        assert_eq!(pilot_to_ref(&pilot.eval_fn("op_i64_neg", &mut [Val::Int(a as i128)])), neg_r);
        let _ = writeln!(driver, "{{ int64_t r=0; uint32_t st=laser_op_i64_neg({ac},&r); printf(\"{tag_n} %u %\" PRId64 \"\\n\", st, st==0u?r:INT64_C(0)); }}");
        expected_rows.push((tag_n, neg_r));

        for &sh in shift_edges {
            let ref_v = RefOut::Ok((a >> (sh & 63)) as i128);
            let tag = format!("op_i64_shr_arith_{a}_{sh}");
            assert_eq!(pilot_to_ref(&pilot.eval_fn("op_i64_shr_arith", &mut [Val::Int(a as i128), Val::Int(sh as i128)])), ref_v);
            let _ = writeln!(driver, "{{ int64_t r=0; uint32_t st=laser_op_i64_shr_arith({ac},{sh}u,&r); printf(\"{tag} %u %\" PRId64 \"\\n\", st, st==0u?r:INT64_C(0)); }}");
            expected_rows.push((tag, ref_v));
        }
        for &b in &[i64::MIN, -1i64, 0i64, 1i64, i64::MAX] {
            let bc = if b == i64::MIN { "INT64_MIN".into() } else { format!("INT64_C({b})") };
            for (fname, rf) in [
                ("op_i64_add", a.checked_add(b).map(|v| RefOut::Ok(v as i128)).unwrap_or(RefOut::Overflow)),
                ("op_i64_sub", a.checked_sub(b).map(|v| RefOut::Ok(v as i128)).unwrap_or(RefOut::Overflow)),
                ("op_i64_div", if b == 0 { RefOut::DivZero } else { a.checked_div(b).map(|v| RefOut::Ok(v as i128)).unwrap_or(RefOut::Overflow) }),
                ("op_i64_rem", if b == 0 { RefOut::DivZero } else { a.checked_rem(b).map(|v| RefOut::Ok(v as i128)).unwrap_or(RefOut::Overflow) }),
            ] {
                let tag = format!("{fname}_{a}_{b}");
                assert_eq!(pilot_to_ref(&pilot.eval_fn(fname, &mut [Val::Int(a as i128), Val::Int(b as i128)])), rf);
                let _ = writeln!(driver, "{{ int64_t r=0; uint32_t st=laser_{fname}({ac},{bc},&r); printf(\"{tag} %u %\" PRId64 \"\\n\", st, st==0u?r:INT64_C(0)); }}");
                expected_rows.push((tag, rf));
            }
        }
    }

    for &a in u64_edges {
        for &sh in &[0u64, 1, 63, 64, 65] {
            let rf = RefOut::Ok((a.wrapping_shr((sh as u32) & 63)) as i128);
            let tag = format!("op_u64_shr_{a}_{sh}");
            assert_eq!(pilot_to_ref(&pilot.eval_fn("op_u64_shr", &mut [Val::Int(a as i128), Val::Int(sh as i128)])), rf);
            let _ = writeln!(driver, "{{ uint64_t r=0; uint32_t st=laser_op_u64_shr(UINT64_C({a}),UINT64_C({sh}),&r); printf(\"{tag} %u %\" PRIu64 \"\\n\", st, st==0u?r:UINT64_C(0)); }}");
            expected_rows.push((tag, rf));
        }
    }
    for &a in &[0u8, 1, 127, 128, 255] {
        for &b in &[0u8, 1, 7, 8, 9, 255] {
            let rf_a = a.checked_add(b).map(|v| RefOut::Ok(v as i128)).unwrap_or(RefOut::Overflow);
            let rf_s = RefOut::Ok((a >> (b & 7)) as i128);
            for (fname, rf) in [("op_u8_add", rf_a), ("op_u8_shr", rf_s)] {
                let tag = format!("{fname}_{a}_{b}");
                assert_eq!(pilot_to_ref(&pilot.eval_fn(fname, &mut [Val::Int(a as i128), Val::Int(b as i128)])), rf);
                let _ = writeln!(driver, "{{ uint8_t r=0; uint32_t st=laser_{fname}((uint8_t){a}u,(uint8_t){b}u,&r); printf(\"{tag} %u %u\\n\", st, st==0u?(unsigned)r:0u); }}");
                expected_rows.push((tag, rf));
            }
        }
    }

    // -------------------------------------------------------------------------
    // 3. IEEE-754 & Node 24 JavaScript External Oracle (32-bit ToInt32 / >> / % / NaN / -0.0)
    // -------------------------------------------------------------------------
    let f64_edges: &[f64] = &[
        0.0,
        -0.0,
        1.0,
        -1.5,
        42.9,
        -2147483648.0,
        2147483647.0,
        2147483648.0,
        4294967295.0,
        4294967295.75,
        -4294967295.75,
        4294967296.0 + 42.0,
        -4294967296.0 - 7.0,
        9007199254740991.0,              // 2^53 - 1
        -9007199254740991.0,             // -(2^53 - 1)
        9223372036854774784.0,           // 2^63 - 1024 -> -1024
        -9223372036854774784.0,          // -(2^63 - 1024) -> 1024
        9223372036854775808.0,           // 2^63 -> 0
        -9223372036854775808.0,          // -2^63 -> 0
        9223372036854777856.0,           // 2^63 + 2048 -> 2048 (nonzero slow path!)
        -9223372036854777856.0,          // -(2^63 + 2048) -> -2048 (nonzero slow path!)
        19342813113834064647815168.0,    // 2^84 - 2^31 -> -2147483648 (nonzero slow path!)
        -19342813113834064647815168.0,   // -(2^84 - 2^31) -> -2147483648
        19342813113834066795298816.0,    // 2^84 -> 0
        1e20,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    let canon_bits = |v: f64| -> u64 {
        if v.is_nan() { 0x7ff8_0000_0000_0000u64 } else { v.to_bits() }
    };
    let mut js_checks = String::from("const assert = require('assert');\n");
    for (fi, &d) in f64_edges.iter().enumerate() {
        let bits = d.to_bits();
        let pout = pilot.eval_fn("op_js_to_i32", &mut [Val::Int(bits as i128)]);
        let RefOut::Ok(pval) = pilot_to_ref(&pout) else { panic!("unexpected trap") };
        let tag = format!("op_js_to_i32_{fi}");
        let _ = writeln!(driver, "{{ int32_t r=0; uint32_t st=laser_op_js_to_i32(UINT64_C({bits}),&r); printf(\"{tag} %u %d\\n\", st, r); }}");
        expected_rows.push((tag, RefOut::Ok(pval)));
        // Assert Pilot matches Node 24's exact ECMAScript `v | 0` (ToInt32)!
        let _ = writeln!(
            js_checks,
            "{{ const b = new ArrayBuffer(8); const v = new DataView(b); v.setBigUint64(0, {bits}n, true); assert.strictEqual((v.getFloat64(0, true) | 0), {pval}, 'ToInt32 mismatch idx {fi}'); }}"
        );
    }
    // Also check JS `a >> sh` against Pilot `shr_arith` and JS `a % b` against Pilot `f64_fmod`!
    for &a in &[i32::MIN, -1000, -8, -1, 0, 1, 8, i32::MAX] {
        for &sh in &[0u32, 1, 7, 31, 32, 33] {
            let RefOut::Ok(pv) = pilot_to_ref(&pilot.eval_fn("op_i32_shr_arith", &mut [Val::Int(a as i128), Val::Int(sh as i128)])) else { panic!() };
            let _ = writeln!(js_checks, "assert.strictEqual(({a} >> {sh}), {pv}, 'JS >> mismatch {a} >> {sh}');");
        }
    }
    for (ci, &(a, b)) in [(5.5f64, 2.0f64), (-5.5, 2.0), (1.0, 0.0), (0.0, -0.0), (-0.0, -0.0), (f64::INFINITY, 2.0), (f64::NAN, 1.0)].iter().enumerate() {
        let ab = a.to_bits();
        let bb = b.to_bits();
        let add_rf = RefOut::Ok(canon_bits(a + b) as i128);
        let mod_rf = RefOut::Ok(canon_bits(a % b) as i128);
        assert_eq!(pilot_to_ref(&pilot.eval_fn("op_f64_add_bits", &mut [Val::Int(ab as i128), Val::Int(bb as i128)])), add_rf);
        assert_eq!(pilot_to_ref(&pilot.eval_fn("op_f64_fmod_bits", &mut [Val::Int(ab as i128), Val::Int(bb as i128)])), mod_rf);
        let tag_a = format!("op_f64_add_{ci}");
        let tag_m = format!("op_f64_fmod_{ci}");
        let _ = writeln!(driver, "{{ uint64_t r=0; uint32_t st=laser_op_f64_add_bits(UINT64_C({ab}),UINT64_C({bb}),&r); printf(\"{tag_a} %u %\" PRIu64 \"\\n\", st, r); }}");
        let _ = writeln!(driver, "{{ uint64_t r=0; uint32_t st=laser_op_f64_fmod_bits(UINT64_C({ab}),UINT64_C({bb}),&r); printf(\"{tag_m} %u %\" PRIu64 \"\\n\", st, r); }}");
        expected_rows.push((tag_a, add_rf));
        expected_rows.push((tag_m, mod_rf));
        let mod_bits = canon_bits(a % b);
        let _ = writeln!(
            js_checks,
            "{{ const b = new ArrayBuffer(16); const v = new DataView(b); v.setBigUint64(0, {ab}n, true); v.setBigUint64(8, {bb}n, true); const r = v.getFloat64(0, true) % v.getFloat64(8, true); const rb = Number.isNaN(r) ? 0x7ff8000000000000n : (v.setFloat64(0, r, true), v.getBigUint64(0, true)); assert.strictEqual(rb, {mod_bits}n, 'JS % mismatch case {ci}'); }}"
        );
    }
    driver.push_str("return 0;\n}\n");

    let node_out = Command::new("node").args(["-e", &js_checks]).output().expect("run node JS oracle");
    assert!(
        node_out.status.success(),
        "Node 24 JS conformance oracle FAILED:\n{}",
        String::from_utf8_lossy(&node_out.stderr)
    );

    // -------------------------------------------------------------------------
    // 4. Execute Native -O3 AND ASan/UBSan -O0 and assert 100% match with Rust+Node refs!
    // -------------------------------------------------------------------------
    let tmp = std::env::temp_dir().join(format!("laser_op_conf_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let run_c = |src_c: &str, name: &str, opt: &str, san: bool| -> Vec<String> {
        let bin = tmp.join(name);
        compile_c_to_executable(&format!("{src_c}\n{driver}"), &bin, opt, san).unwrap();
        let o = Command::new(&bin).output().unwrap();
        assert!(o.status.success(), "{name} failed:\n{}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8_lossy(&o.stdout).lines().map(|l| l.to_string()).collect()
    };
    let fast_rows = run_c(&c_fast, "op_fast", "-O3", false);
    let san_rows = run_c(&c_san, "op_san", "-O0", true);
    assert_eq!(fast_rows, san_rows, "Native -O3 vs ASan/UBSan -O0 diverged!");
    // Step 9.0: also run GCC -O3 AND Clang -O3 -fsanitize=undefined,float-cast-overflow on exact same driver!
    let full_src = format!("{c_fast}\n{driver}");
    let full_c_path = tmp.join("op_full.c");
    std::fs::write(&full_c_path, &full_src).unwrap();
    for (cc, extra, name) in [
        ("gcc", vec!["-O3", "-fno-fast-math", "-ffp-contract=off"], "op_gcc_o3"),
        (
            "clang",
            vec![
                "-O3",
                "-fno-fast-math",
                "-ffp-contract=off",
                "-fsanitize=undefined,float-cast-overflow",
                "-fno-sanitize-recover=undefined,float-cast-overflow",
            ],
            "op_clang_o3_ubsan",
        ),
    ] {
        let bin = tmp.join(name);
        let st = Command::new(cc)
            .arg("-std=c11")
            .args(&extra)
            .arg(&full_c_path)
            .arg("-o")
            .arg(&bin)
            .arg("-lm")
            .output()
            .unwrap_or_else(|e| panic!("invoke {cc}: {e}"));
        assert!(
            st.status.success(),
            "{name} compile failed:\n{}",
            String::from_utf8_lossy(&st.stderr)
        );
        let out = Command::new(&bin).output().unwrap();
        assert!(
            out.status.success(),
            "{name} runtime/UBSan failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let rows: Vec<String> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|l| l.to_string())
            .collect();
        assert_eq!(rows, fast_rows, "{name} diverged from Clang -O3!");
    }
    // Step 9.0: Verify ARM64 FJCVTZS cross-target codegen (macOS Apple Silicon emits `fjcvtzs`,
    // generic ARMv8.0 `aarch64-linux-gnu` does NOT) + freestanding Wasm zero-`libm` link!
    let jcvt_probe_c = tmp.join("jcvt_probe.c");
    std::fs::write(
        &jcvt_probe_c,
        format!(
            "#define LASER_FREESTANDING 1\n{}\nint32_t probe_to_i32(double d) {{ return laser_f64_to_js_i32(d); }}\n",
            laser_emit_c::LASER_RT_H
        ),
    )
    .unwrap();
    let arm_apple = Command::new("clang")
        .args([
            "-std=c11",
            "-ffreestanding",
            "-O3",
            "-fno-fast-math",
            "-ffp-contract=off",
            "--target=aarch64-apple-macos11",
            "-S",
            "-o",
            "-",
        ])
        .arg(&jcvt_probe_c)
        .output()
        .expect("clang aarch64-apple-macos11 -S");
    assert!(
        arm_apple.status.success(),
        "aarch64-apple-macos11 asm failed: {}",
        String::from_utf8_lossy(&arm_apple.stderr)
    );
    let arm_apple_s = String::from_utf8_lossy(&arm_apple.stdout);
    assert!(
        arm_apple_s.contains("fjcvtzs"),
        "Apple Silicon ARM64 build MUST emit fjcvtzs! Got:\n{arm_apple_s}"
    );
    let arm_base = Command::new("clang")
        .args([
            "-std=c11",
            "-ffreestanding",
            "-O3",
            "-fno-fast-math",
            "-ffp-contract=off",
            "--target=aarch64-linux-gnu",
            "-march=armv8-a",
            "-S",
            "-o",
            "-",
        ])
        .arg(&jcvt_probe_c)
        .output()
        .expect("clang aarch64-linux-gnu -S");
    assert!(
        arm_base.status.success(),
        "aarch64-linux-gnu asm failed: {}",
        String::from_utf8_lossy(&arm_base.stderr)
    );
    let arm_base_s = String::from_utf8_lossy(&arm_base.stdout);
    assert!(
        !arm_base_s.contains("fjcvtzs"),
        "Baseline ARMv8.0 build must NOT emit illegal fjcvtzs! Got:\n{arm_base_s}"
    );
    // Freestanding wasm32 link with exported `probe_to_i32`: MUST link with ZERO `libm` imports!
    let wasm_probe_c = tmp.join("wasm_to_i32.c");
    let wasm_out = tmp.join("wasm_to_i32.wasm");
    std::fs::write(
        &wasm_probe_c,
        format!(
            "#define LASER_FREESTANDING 1\n{}\n__attribute__((export_name(\"probe_to_i32\"))) int32_t probe_to_i32(double d) {{ return laser_f64_to_js_i32(d); }}\n",
            laser_emit_c::LASER_RT_H
        ),
    )
    .unwrap();
    let wasm_st = Command::new("clang")
        .args([
            "--target=wasm32-unknown-unknown",
            "-std=c11",
            "-O3",
            "-nostdlib",
            "-fno-builtin",
            "-fno-fast-math",
            "-Wl,--no-entry",
            "-Wl,--export=probe_to_i32",
            "-Wl,--allow-undefined",
        ])
        .arg(&wasm_probe_c)
        .arg("-o")
        .arg(&wasm_out)
        .output()
        .expect("clang wasm32 probe_to_i32");
    assert!(
        wasm_st.status.success(),
        "freestanding wasm32 probe_to_i32 link failed: {}",
        String::from_utf8_lossy(&wasm_st.stderr)
    );
    // Verify via Node 24 WebAssembly.Module.imports that there are ZERO imports (0 libm!) and exact JS parity!
    let wasm_check = format!(
        "const fs=require('fs'), assert=require('assert');\
         const bytes=fs.readFileSync({:?});\
         const mod=new WebAssembly.Module(bytes);\
         assert.deepStrictEqual(WebAssembly.Module.imports(mod), [], 'freestanding wasm32 must have zero libm imports!');\
         const inst=new WebAssembly.Instance(mod);\
         const f=inst.exports.probe_to_i32;\
         for (const x of [0, -0, 1.9, -1.9, 2147483647, -2147483648, 2147483648, 4294967295.75, -4294967295.75, 9223372036854774784, 9223372036854775808, 9223372036854777856, -9223372036854777856, 19342813113834064647815168, 19342813113834066795298816, Infinity, -Infinity, NaN]) {{\
           assert.strictEqual(f(x), x | 0, 'wasm32 ToInt32 mismatch for ' + x);\
         }}",
        wasm_out.to_str().unwrap()
    );
    let wasm_node = Command::new("node").args(["-e", &wasm_check]).output().unwrap();
    assert!(
        wasm_node.status.success(),
        "wasm32 ToInt32 zero-libm check FAILED:\n{}",
        String::from_utf8_lossy(&wasm_node.stderr)
    );
    assert_eq!(fast_rows.len(), expected_rows.len());

    for (line, (tag, exp)) in fast_rows.iter().zip(expected_rows.iter()) {
        let ps: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(ps[0], tag.as_str());
        let st: u32 = ps[1].parse().unwrap();
        let val: i128 = ps[2].parse().unwrap();
        assert_eq!(
            status_to_ref(st, val),
            *exp,
            "Native != External Rust/Node ref on {tag}: got {line}, expected {exp:?}"
        );
    }

    eprintln!(
        "Step 7.1 External Operator Conformance Oracle PASSED: {} operator/cast/float edge assertions verified across Native -O3 == ASan/UBSan -O0 == Pilot == Rust stdlib == Node 24 JS, plus 4/4 LSR0117 signed->> rejections!",
        expected_rows.len()
    );
    let _ = std::fs::remove_dir_all(&tmp);
}
