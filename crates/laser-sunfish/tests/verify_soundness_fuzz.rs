//! Step 4.0 Deletion-Soundness & Verifier-Claim Adversarial Fuzzer (`LLP 0018.000 §1.1`).
//!
//! Compiles adversarial Beam programs using `EmitOptions { audit_deleted_checks: true, .. }`,
//! where EVERY site marked `unchecked = true` by `verify_t1` emits a runtime guard returning
//! `LASER_TRAP_UNSOUND_DELETION (99u)` if violated on valid `@export_abi` inputs!
//!
//! Covers all Step 4.0 adversarial families:
//! 1. False `while` / `for` invariants (true on entry, false on back-edge).
//! 2. Coupled loop invariants (invariant A depends on sibling invariant B that fails preservation!).
//! 3. Private helper `requires:` violated by a caller.
//! 4. `INT_MIN` negation (`-x` on `i32`/`i64`) under `certify: no_trap`.
//! 5. Checked arithmetic inside `PureExpr::Cast` (`as_u32(a + b)`, `as_i32(x / y)`).
//! 6. Signed `WrapSub` (`INT_MAX -% (-1)`).
//! 7. 64-bit (`u64`) slice indices (`1u64 << 32`) testing non-truncating bounds guards.
//! 8. Short-circuit `&&`/`||` with checked arithmetic on RHS and `while` conditions with checked ops.
//! 9. Heap-spilled `Arena`/`Pool` trap-exit LSan leak-freedom test.
//!
//! @ref LLP 0018.000#11-step-40--closing-both-verifier-bug-classes--compiler-seams-structurally — deletion-soundness fuzzer

use std::fmt::Write as _;
use std::process::Command;

use laser_emit_c::{compile_c_to_executable, emit_module, EmitOptions};
use laser_ir::elaborate_source;
use laser_verify::verify_module;

#[test]
fn step_40_deletion_soundness_and_claim_adversarial_suite() {
    // 1. Adversarial deletion-soundness cases: NONE may return `99` (`LASER_TRAP_UNSOUND_DELETION`)!
    let src = r#"
pub fn adv_while_false_inv(in s: Slice[u8], in n: u32) -> u8
  facets: fuel, no_gc
  requires: s.len >= 1
{
  var i: u32 = 0
  var last: u8 = 0
  while i < n {
    invariant i < s.len
    last = s.at(i)
    i = i +% 10
  }
  return last
}

pub fn adv_for_false_inv(in s: Slice[u8], in n: u32) -> u8
  facets: fuel, no_gc
  requires: s.len >= 1
{
  var k: u32 = 0
  var last: u8 = 0
  for i in 0 .. n {
    invariant k < s.len
    last = s.at(k)
    k = k +% 10
  }
  return last
}

pub fn adv_coupled_inv(in s: Slice[u8], in n: u32) -> u8
  facets: fuel, no_gc
  requires: s.len >= 1
{
  var a: u32 = 0
  var b: u32 = 0
  var last: u8 = 0
  while a < n {
    invariant a <= b
    invariant b < s.len
    last = s.at(a)
    a = b
    b = b +% 10
  }
  return last
}

fn priv_helper(in s: Slice[u8], in idx: u32) -> u8
  facets: no_gc
  requires: idx < s.len
{
  return s.at(idx)
}

pub fn adv_call_bad_priv_req(in s: Slice[u8], in idx: u32) -> u8
  facets: no_gc
{
  return priv_helper(s: s, idx: idx)
}

pub fn adv_u64_trunc_idx(in s: Slice[u8], in big: u64) -> u8
  facets: no_gc
{
  return s.at(big)
}

pub fn adv_short_circuit_div(in x: u32, in y: u32) -> u32
  facets: no_gc
{
  if (y != 0) && ((x / y) > 1) {
    return 1
  }
  return 0
}

pub fn adv_while_cond_checked(in n: u32) -> u32
  facets: fuel, no_gc
{
  var k: u32 = n
  var acc: u32 = 0
  while (k > 0) && ((100 / k) > 0) {
    acc = acc +% 1
    k = k -% 1
  }
  return acc
}

pub fn adv_signed_wrap_sub(in a: i32, in b: i32, in s: Slice[u8]) -> u8
  facets: no_gc
{
  if (b <= a) && ((a -% b) < 4) {
    let diff: i32 = a -% b
    if diff >= 0 {
      return s.at(diff)
    }
  }
  return 0
}
"#;
    let mut m = elaborate_source("adv_del", src);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let _rep = verify_module(&mut m);

    let audit_bundle = emit_module(
        &m,
        EmitOptions {
            force_all_checks: false,
            audit_deleted_checks: true,
            static_internal: true,
            header_inline: false,
            ..EmitOptions::default()
        },
    );

    let driver = r#"
#include <stdio.h>
#include <stdint.h>
int main(void) {
  static const uint8_t data[4] = {10, 20, 30, 40};
  LaserSliceU8 s = { data, 4u };
  uint8_t r8 = 0;
  uint32_t r32 = 0;
  uint32_t st;
  st = laser_adv_while_false_inv(s, 20u, &r8); printf("while_inv %u\n", st);
  st = laser_adv_for_false_inv(s, 5u, &r8); printf("for_inv %u\n", st);
  st = laser_adv_coupled_inv(s, 20u, &r8); printf("coupled_inv %u\n", st);
  st = laser_adv_call_bad_priv_req(s, 99u, &r8); printf("priv_req %u\n", st);
  st = laser_adv_u64_trunc_idx(s, UINT64_C(0x100000000), &r8); printf("u64_idx %u\n", st);
  st = laser_adv_short_circuit_div(10u, 0u, &r32); printf("short_div %u %u\n", st, r32);
  st = laser_adv_while_cond_checked(3u, &r32); printf("while_cond %u %u\n", st, r32);
  st = laser_adv_signed_wrap_sub(INT32_MAX, -1, s, &r8); printf("signed_wrap_sub %u\n", st);
  return 0;
}
"#;

    let tmp = std::env::temp_dir().join(format!("laser_adv_del_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let bin = tmp.join("adv_audit");
    compile_c_to_executable(&format!("{}{driver}", audit_bundle.c_source), &bin, "-O0", true)
        .expect("compile audit binary");
    let out = Command::new(&bin).output().expect("run audit binary");
    let _ = std::fs::remove_dir_all(&tmp);
    assert!(
        out.status.success(),
        "audit binary crashed/ASan failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut bad = Vec::new();
    for line in stdout.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 && parts[1] == "99" {
            bad.push(line.to_string());
        }
    }
    assert!(
        bad.is_empty(),
        "UNSOUND CHECK DELETIONS DETECTED (status 99):\n{}\nFull output:\n{stdout}",
        bad.join("\n")
    );
    // Expected exact outcomes on every case:
    assert!(stdout.contains("while_inv 1\n"), "while_inv must trap BOUNDS (1): {stdout}");
    assert!(stdout.contains("for_inv 1\n"), "for_inv must trap BOUNDS (1): {stdout}");
    assert!(stdout.contains("coupled_inv 1\n"), "coupled_inv must trap BOUNDS (1): {stdout}");
    assert!(stdout.contains("priv_req 4\n") || stdout.contains("priv_req 1\n"), "priv_req must trap CONTRACT (4) or BOUNDS (1): {stdout}");
    assert!(stdout.contains("u64_idx 1\n"), "u64_idx (1<<32) must trap BOUNDS (1), not truncate to 0: {stdout}");
    assert!(stdout.contains("short_div 0 0\n"), "short_div must short-circuit cleanly: {stdout}");
    assert!(stdout.contains("while_cond 0 3\n"), "while_cond must execute 3 iterations cleanly: {stdout}");

    // 2. Claim-soundness regressions (Class B): NONE of these may falsely certify `no_trap` or `PROVED`!
    let claim_src = r#"
pub fn claim_neg_min(in x: i32) -> i32
  facets: no_gc
  certify: no_trap
{
  return -x
}

pub fn claim_cast_arith(in a: u32, in b: u32) -> u64
  facets: no_gc
  certify: no_trap
{
  return as_u64(a + b)
}

pub fn claim_false_ensures(in x: u32) -> u32
  facets: no_gc
  ensures: result < 5
{
  return x
}

pub fn claim_bad_decreases(in n: u32) -> u32
  facets: no_gc
  certify: no_trap
{
  var i: u32 = n
  while i < 10 {
    decreases i
    i = i +% 1
  }
  return i
}
"#;
    let mut cm = elaborate_source("adv_claims", claim_src);
    assert!(!cm.has_errors(), "{:?}", cm.diagnostics);
    let crep = verify_module(&mut cm);
    for (fname, expected_no_trap) in [
        ("claim_neg_min", false),
        ("claim_cast_arith", false),
        ("claim_false_ensures", true), // no trap in body, but MUST fail `ensures` residual!
        ("claim_bad_decreases", false),
    ] {
        let fr = crep.functions.iter().find(|f| f.fn_name == fname).unwrap();
        assert!(
            !fr.residuals.is_empty(),
            "claim function `{fname}` MUST report residual(s), got 0!"
        );
        assert_eq!(
            fr.certified_no_trap, expected_no_trap,
            "claim function `{fname}` certified_no_trap mismatch"
        );
    }

    // 3. Heap-spilled `Arena` + `Pool` trap-exit LSan leak-freedom test!
    let leak_src = r#"
pub record LeakRec {
  x: u64
  y: u64
  z: u64
  w: u64
}

pub fn trap_after_heap_spill(in s: Slice[u8], in idx: u32) -> u8
  facets: fuel
{
  var ar: Arena[u64] = arena_new(0)
  var i: u32 = 0
  while i < 300 {
    let _: bool = ar.push(as_u64(i))
    i = i +% 1
  }
  var pl: Pool[LeakRec] = pool_new(256)
  let _: Handle[LeakRec] = pl.insert(LeakRec(x: 1, y: 2, z: 3, w: 4))
  return s.at(idx)
}
"#;
    let mut lm = elaborate_source("adv_leak", leak_src);
    assert!(!lm.has_errors(), "{:?}", lm.diagnostics);
    let _ = verify_module(&mut lm);
    let lbundle = emit_module(&lm, EmitOptions::default());
    let ldriver = r#"
#include <stdio.h>
int main(void) {
  static const uint8_t d[2] = {1, 2};
  LaserSliceU8 s = { d, 2u };
  uint8_t out = 0;
  uint32_t st = laser_trap_after_heap_spill(s, 99u, &out);
  printf("%u\n", st);
  return 0;
}
"#;
    let ltmp = std::env::temp_dir().join(format!("laser_adv_leak_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&ltmp);
    let lbin = ltmp.join("leak_check");
    compile_c_to_executable(&format!("{}{ldriver}", lbundle.c_source), &lbin, "-O0", true)
        .expect("compile leak binary");
    let lout = Command::new(&lbin).output().expect("run leak binary");
    let _ = std::fs::remove_dir_all(&ltmp);
    assert!(
        lout.status.success(),
        "LSan/ASan leak detected on trap exit:\n{}",
        String::from_utf8_lossy(&lout.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&lout.stdout).trim(), "1");
}

#[test]
fn step_40_random_contracted_deletion_soundness_fuzz() {
    // 100 seeded randomly generated contracted functions with adversarial invariants/calls/casts:
    // assert 0 `LASER_TRAP_UNSOUND_DELETION` (99) hits across 400 executions!
    let mut rng: u64 = 0x40a5_cafe_1337_beef;
    let mut next = || -> u64 {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };

    let mut src = String::from(
        "fn priv_req_helper(in s: Slice[u8], in idx: u32) -> u8\n  facets: no_gc\n  requires: idx < s.len\n{\n  return s.at(idx)\n}\n",
    );
    let mut fn_names = Vec::new();
    for i in 0..100 {
        let name = format!("rf_{i}");
        let k = (next() % 5) + 1;
        let step = (next() % 7) + 1;
        match i % 4 {
            0 => {
                // Adversarial `while` with true-on-entry invariant that breaks on iteration 1!
                let _ = writeln!(
                    src,
                    "pub fn {name}(in s: Slice[u8], in x: u32, in y: i32) -> u32\n  facets: fuel, no_gc\n  requires: s.len >= 1\n{{\n  var p: u32 = 0\n  var last: u32 = 0\n  while p < x {{\n    invariant p < s.len\n    last = as_u32(s.at(p))\n    p = p +% {step}\n  }}\n  return last +% as_u32(y & 255)\n}}"
                );
            }
            1 => {
                // Adversarial private callee `requires:` call + cast-wrapped arithmetic!
                let _ = writeln!(
                    src,
                    "pub fn {name}(in s: Slice[u8], in x: u32, in y: i32) -> u32\n  facets: no_gc\n{{\n  let b: u8 = priv_req_helper(s: s, idx: x)\n  let c: u64 = as_u64(x + {k})\n  return as_u32(b) +% as_u32(c) +% as_u32(y & 15)\n}}"
                );
            }
            2 => {
                // Adversarial `for` with unpreserved invariant + signed negation!
                let _ = writeln!(
                    src,
                    "pub fn {name}(in s: Slice[u8], in x: u32, in y: i32) -> u32\n  facets: fuel, no_gc\n{{\n  var m: u32 = 0\n  for j in 0 .. x {{\n    invariant m < s.len\n    m = m +% {step}\n    if j == 0 {{\n      return as_u32(s.at(m)) +% as_u32(-y)\n    }}\n  }}\n  return 0\n}}"
                );
            }
            _ => {
                // Legitimate safe loop mixed with checked division inside short-circuit `&&`!
                let _ = writeln!(
                    src,
                    "pub fn {name}(in s: Slice[u8], in x: u32, in y: i32) -> u32\n  facets: fuel, no_gc\n{{\n  var acc: u32 = 0\n  var j: u32 = 0\n  while (j < s.len) && (j < x) {{\n    acc = acc +% as_u32(s.at(j))\n    j = j +% 1\n  }}\n  if (x > 0) && ((100 / x) > {k}) {{\n    return acc +% 1\n  }}\n  return acc +% as_u32(y & 7)\n}}"
                );
            }
        }
        fn_names.push(name);
    }

    let mut m = elaborate_source("fuzz_del", &src);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let _ = verify_module(&mut m);
    let audit = emit_module(
        &m,
        EmitOptions {
            force_all_checks: false,
            audit_deleted_checks: true,
            static_internal: true,
            header_inline: false,
            ..EmitOptions::default()
        },
    );

    let mut driver = String::from(
        "\n#include <stdio.h>\n#include <stdint.h>\nint main(void) {\n  static const uint8_t d[4] = {3, 5, 7, 9};\n  LaserSliceU8 s = { d, 4u };\n  uint32_t unsound = 0u;\n",
    );
    let inputs: [(u32, i32); 4] = [(0, 0), (1, i32::MIN), (10, -5), (u32::MAX, 42)];
    for name in &fn_names {
        for &(x, y) in &inputs {
            let _ = writeln!(
                driver,
                "  {{ uint32_t r = 0; uint32_t st = laser_{name}(s, {x}u, ({y}LL), &r); if (st == 99u) {{ printf(\"UNSOUND {name}({x},{y})\\n\"); unsound++; }} }}"
            );
        }
    }
    driver.push_str("  printf(\"UNSOUND_TOTAL=%u\\n\", unsound);\n  return unsound ? 1 : 0;\n}\n");

    let tmp = std::env::temp_dir().join(format!("laser_fuzz_del_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let bin = tmp.join("fuzz_del_bin");
    compile_c_to_executable(&format!("{}{driver}", audit.c_source), &bin, "-O0", true)
        .expect("compile fuzz_del");
    let out = Command::new(&bin).output().expect("run fuzz_del");
    let _ = std::fs::remove_dir_all(&tmp);
    assert!(
        out.status.success(),
        "Adversarial deletion-soundness fuzzer caught UNSOUND DELETION:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("UNSOUND_TOTAL=0"));
}
