//! 1,000-case deterministic 3-arm random differential fuzzer + negative-control soundness suite
//! (`Native -O3` with Tier-1 check deletion == `Native ASan/UBSan` all-checks-forced == `Pilot`).
//!
//! Batches 50 randomly generated Beam functions per C translation unit (20 batches × 50 = 1,000
//! functions × 4 boundary/random input tuples = **4,000 live 3-arm executions**) in ~2 seconds,
//! exercising loops (`for` + `while`), `if`/`else`, `break`/`continue`, `u32`/`i32` checked &
//! wrapping arithmetic, division/remainder, slices, and adversarial loop invariants!

use std::fmt::Write as _;
use std::process::Command;

use laser_emit_c::{compile_c_to_executable, emit_module, EmitOptions};
use laser_ir::{elaborate_source, IrModule};
use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
use laser_verify::verify_module;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn range(&mut self, max: u64) -> u64 {
        if max == 0 { 0 } else { self.next() % max }
    }
}

fn gen_random_fn(idx: usize, rng: &mut Rng) -> String {
    let mut s = String::new();
    let mode = idx % 5;
    match mode {
        0 => {
            // Counted `for` loop with `if`, `break`/`continue`, slice indexing, and checked arithmetic.
            let step = (rng.range(4) + 1) as u32;
            let lim = (rng.range(8) + 1) as u32;
            let brk = (rng.range(5) + 1) as u32;
            let use_continue = rng.range(2) == 0;
            let _ = writeln!(
                s,
                "pub fn f_{idx}(in a: Slice[u32], in x: u32, in y: u32) -> u32\n\
                   requires: a.len >= 4\n\
                 {{\n\
                   var acc: u32 = x\n\
                   var k: u32 = 0\n\
                   for i in 0 .. a.len {{\n\
                     invariant k <= i\n\
                     let v = a.at(i)\n\
                     if v == {brk} {{\n\
                       break\n\
                     }}\n\
                     if (i == {lim}) && (y > 0) {{\n\
                       {ctrl}\n\
                     }}\n\
                     acc = acc +% v\n\
                     if k < a.len {{\n\
                       let w = a.at(k)\n\
                       acc = acc +% (w *% {step})\n\
                       k += 1\n\
                     }}\n\
                   }}\n\
                   return acc +% k\n\
                 }}",
                ctrl = if use_continue { "continue" } else { "acc = acc +% 3" }
            );
        }
        1 => {
            // Signed `i32` checked arithmetic, division, remainder, negation, and edge trapping!
            let op_idx = rng.range(5);
            let op = match op_idx {
                0 => "+",
                1 => "-",
                2 => "*",
                3 => "/",
                _ => "%",
            };
            let add_neg = rng.range(2) == 0;
            let _ = writeln!(
                s,
                "pub fn f_{idx}(in a: Slice[u32], in x: i32, in y: i32) -> i32 {{\n\
                   let q: i32 = x {op} y\n\
                   var r: i32 = q\n\
                   if {cond} {{\n\
                     r = {body}\n\
                   }}\n\
                   return r\n\
                 }}",
                cond = if add_neg { "q > -1000" } else { "x != y" },
                body = if add_neg { "-q" } else { "q +% 7" },
            );
        }
        2 => {
            // `while` loop with mutation, `if`/`else`, `break`, and checked `u32` subtraction!
            let init_c = (rng.range(6) + 1) as u32;
            let _ = writeln!(
                s,
                "pub fn f_{idx}(in a: Slice[u32], in x: u32, in y: u32) -> u32\n\
                   facets: fuel\n\
                 {{\n\
                   var n: u32 = x % 16\n\
                   var acc: u32 = {init_c}\n\
                   while n > 0 {{\n\
                     if n < a.len {{\n\
                       let v = a.at(n)\n\
                       acc = acc +% v\n\
                     }}\n\
                     if acc > y {{\n\
                       break\n\
                     }}\n\
                     n = n - 1\n\
                   }}\n\
                   return acc +% n\n\
                 }}"
            );
        }
        3 => {
            // Checked `u32` addition/subtraction/multiplication/division + branch refinement!
            let c1 = (rng.range(50) + 1) as u32;
            let c2 = (rng.range(10) + 1) as u32;
            let _ = writeln!(
                s,
                "pub fn f_{idx}(in a: Slice[u32], in x: u32, in y: u32) -> u32 {{\n\
                   var r: u32 = 0\n\
                   if (x >= y) && (x <= 100000) {{\n\
                     let d = x - y\n\
                     r = d + {c1}\n\
                   }} else if y != 0 {{\n\
                     r = (x / y) +% (x % y)\n\
                   }} else {{\n\
                     r = x *% {c2}\n\
                   }}\n\
                   if r < a.len {{\n\
                     r = r +% a.at(r)\n\
                   }}\n\
                   return r\n\
                 }}"
            );
        }
        _ => {
            // Nested `for` + `if` modifying outer var + intentional bounds edge check.
            let off = rng.range(3) as u32;
            let _ = writeln!(
                s,
                "pub fn f_{idx}(in a: Slice[u32], in x: u32, in y: u32) -> u32 {{\n\
                   var s: u32 = 0\n\
                   let cap: u32 = x % 8\n\
                   for i in 0 .. cap {{\n\
                     let j = i + {off}\n\
                     if j < a.len {{\n\
                       s = s +% a.at(j)\n\
                     }} else if y > 10 {{\n\
                       s = s +% a.at(j)\n\
                     }}\n\
                   }}\n\
                   return s\n\
                 }}"
            );
        }
    }
    s
}

fn outcome_to_code_val(o: ExecOutcome) -> (u32, i64) {
    match o {
        ExecOutcome::Return(Val::Int(n)) => (0, n as i64),
        ExecOutcome::Trap(PilotTrap::Bounds { .. }) => (1, 0),
        ExecOutcome::Trap(PilotTrap::Overflow { .. }) => (2, 0),
        ExecOutcome::Trap(PilotTrap::DivByZero) => (3, 0),
        ExecOutcome::Trap(PilotTrap::ContractViolation { .. }) => (4, 0),
        ExecOutcome::Trap(PilotTrap::FuelExhausted) => (5, 0),
        _ => (99, 0),
    }
}

#[test]
fn fuzz_1000_functions_3arm_differential_parity() {
    let mut rng = Rng(0x5eed_cafe_1234_5678);
    let total_batches = 20usize;
    let fns_per_batch = 50usize; // 20 * 50 = 1,000 generated functions!
    let mut total_execs = 0usize;
    let mut total_checks_elided = 0u64;
    let mut total_checks_emitted = 0u64;

    let tmp = std::env::temp_dir().join(format!("laser_fuzz_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);

    for batch in 0..total_batches {
        let mut src = String::with_capacity(16_384);
        let base_idx = batch * fns_per_batch;
        for j in 0..fns_per_batch {
            src.push_str(&gen_random_fn(base_idx + j, &mut rng));
            src.push('\n');
        }
        let mut m = elaborate_source(&format!("fuzz_b{batch}"), &src);
        assert!(
            !m.has_errors(),
            "batch {batch} generated invalid Beam: {:?}",
            m.diagnostics
        );
        let _rep = verify_module(&mut m);

        let fast = emit_module(&m, EmitOptions { force_all_checks: false, static_internal: true, header_inline: false, ..EmitOptions::default() });
        let checked = emit_module(&m, EmitOptions { force_all_checks: true, static_internal: true, header_inline: false, ..EmitOptions::default() });
        total_checks_elided += fast.checks_elided as u64;
        total_checks_emitted += fast.checks_emitted as u64;

        // Build deterministic test inputs (including nasty boundaries: 0, 1, INT32_MIN, -1, UINT32_MAX).
        let slice_data: [u32; 6] = [3, 7, 1, 9, 4, 2];
        let u32_cases: [(u32, u32); 4] = [
            (0, 0),
            (5, 2),
            (12, 20),
            (u32::MAX, 1),
        ];
        let i32_cases: [(i32, i32); 4] = [
            (i32::MIN, -1),
            (i32::MAX, 1),
            (42, 0),
            (-17, 5),
        ];

        // Emit C driver executing all 50 functions × 4 cases = 200 executions per batch.
        let mut driver = String::from("\n#include <stdio.h>\nint main(void) {\n");
        let _ = writeln!(driver, "    const uint32_t arr[6] = {{3u, 7u, 1u, 9u, 4u, 2u}};");
        let _ = writeln!(driver, "    LaserSliceU32 sl = {{ arr, 6u }};");
        let mut pilot_expected: Vec<String> = Vec::with_capacity(fns_per_batch * 4);

        for j in 0..fns_per_batch {
            let idx = base_idx + j;
            let fn_name = format!("f_{idx}");
            let is_signed = idx % 5 == 1;
            if is_signed {
                for &(x, y) in &i32_cases {
                    let mut p = PilotState::new(&m, 100_000);
                    let mut args = vec![
                        Val::Slice(slice_data.iter().map(|&v| Val::Int(v as i128)).collect()),
                        Val::Int(x as i128),
                        Val::Int(y as i128),
                    ];
                    let (st, rv) = outcome_to_code_val(p.eval_fn(&fn_name, &mut args));
                    pilot_expected.push(format!("{idx} {st} {rv}"));
                    let _ = writeln!(
                        driver,
                        "    {{ int32_t r = 0; uint32_t st = laser_{fn_name}(sl, {x}, {y}, &r); printf(\"{idx} %u %lld\\n\", st, st == 0u ? (long long)r : 0LL); }}"
                    );
                }
            } else {
                for &(x, y) in &u32_cases {
                    let mut p = PilotState::new(&m, 100_000);
                    let mut args = vec![
                        Val::Slice(slice_data.iter().map(|&v| Val::Int(v as i128)).collect()),
                        Val::Int(x as i128),
                        Val::Int(y as i128),
                    ];
                    let (st, rv) = outcome_to_code_val(p.eval_fn(&fn_name, &mut args));
                    pilot_expected.push(format!("{idx} {st} {rv}"));
                    let _ = writeln!(
                        driver,
                        "    {{ uint32_t r = 0; uint32_t st = laser_{fn_name}(sl, {x}u, {y}u, &r); printf(\"{idx} %u %lld\\n\", st, st == 0u ? (long long)r : 0LL); }}"
                    );
                }
            }
        }
        driver.push_str("    return 0;\n}\n");

        let bin_o3 = tmp.join(format!("b{batch}_o3"));
        let bin_ubsan = tmp.join(format!("b{batch}_ubsan"));
        compile_c_to_executable(&format!("{}{driver}", fast.c_source), &bin_o3, "-O3", false)
            .expect("compile O3 fuzz batch");
        compile_c_to_executable(&format!("{}{driver}", checked.c_source), &bin_ubsan, "-O0", true)
            .expect("compile ASan/UBSan fuzz batch");

        let out_o3 = Command::new(&bin_o3).output().expect("run O3");
        let out_ubsan = Command::new(&bin_ubsan).output().expect("run ubsan");
        assert!(out_o3.status.success(), "O3 crashed on batch {batch}");
        assert!(
            out_ubsan.status.success(),
            "ASan/UBSan tripped on batch {batch}: {}",
            String::from_utf8_lossy(&out_ubsan.stderr)
        );

        let l1: Vec<&str> = std::str::from_utf8(&out_o3.stdout).unwrap().lines().collect();
        let l2: Vec<&str> = std::str::from_utf8(&out_ubsan.stdout).unwrap().lines().collect();
        assert_eq!(l1.len(), pilot_expected.len());
        assert_eq!(l2.len(), pilot_expected.len());
        for k in 0..pilot_expected.len() {
            assert_eq!(
                l1[k], pilot_expected[k],
                "PARITY MISMATCH batch {batch} case {k}: O3=`{}` vs Pilot=`{}`",
                l1[k], pilot_expected[k]
            );
            assert_eq!(
                l2[k], pilot_expected[k],
                "PARITY MISMATCH batch {batch} case {k}: UBSan=`{}` vs Pilot=`{}`",
                l2[k], pilot_expected[k]
            );
            total_execs += 1;
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
    assert_eq!(total_execs, 4_000);
    assert!(
        total_checks_elided > 500,
        "expected Tier-1 to elide >500 checks across 1,000 fuzzed functions (elided={total_checks_elided}, emitted={total_checks_emitted})"
    );
}

#[test]
fn negative_control_catches_unproved_loop_invariant_and_break_mutation() {
    // Seeded adversarial case: user writes a BOGUS loop invariant `count == 0` that fails
    // preservation, plus mutates `x` before `break` in a `for` loop. Verifier MUST reject
    // the bogus invariant and MUST NOT elide bounds check after `break`!
    let src = r#"pub fn sneaky(in a: Slice[u32], in n: u32) -> u32
  requires: a.len >= 2
{
  var idx: u32 = 0
  for i in 0 .. n {
    invariant idx == 0
    idx = 999
    if i == 0 {
      break
    }
  }
  return a.at(idx)
}
"#;
    let mut m: IrModule = elaborate_source("neg_ctrl", src);
    let rep = verify_module(&mut m);
    assert!(
        !rep.repair_queue.is_empty(),
        "verifier MUST report residuals on bogus invariant + OOB break state"
    );
    let fast = emit_module(&m, EmitOptions::default());
    assert!(
        fast.checks_emitted >= 1,
        "bounds check after `break` with `idx = 999` MUST NOT be elided!"
    );
}
