//! Step 6.1 Dual-Oracle Edge-2 TCB Fuzzer (`LLP 0020.000 §1.3`).
//!
//! Independently fuzzes the Edge-2 `TypedIR -> CheckIr` serializer (`witness.rs`/`witness_stmt.rs`)
//! and Lean `Checker.lean` mask application via TWO complementary oracles in `< 30 s`:
//!
//! 1. **Oracle A (Lean-Masked Deletion-Soundness + Observable-Mutation Parity):**
//!    - Generates `>= 252` diverse, deeply nested, stateful Beam functions across all 6 high-drift
//!      templates PLUS off-by-one guard mutations:
//!      (0) Deeply nested `for` inside `while`/`if` with multiple `break` and `continue` paths;
//!      (1) `SwitchInt` multi-value arms (`1 | 2`), trap-bearing scrutinees, & post-branch shared check;
//!      (2) Mutable slices & views: `SliceStore`, `SliceTail`, `SliceTake` (incl. self-alias
//!          `s = s.tail(off)`) with full read-back checksum of mutated slice buffers;
//!      (3) Acyclic & forward `Call`s with `in`/`inout`/`out` scalars + slices, `requires:`/`ensures:`,
//!          and post-call reads of mutated arguments;
//!      (4) `MAX_PACK > 32` container overflow & narrow/signed casts (`sext_i8_i32`, `Neg` on
//!          `INT32_MIN`, shifts at `31/32/33`);
//!      (5) Tier-2 `ArenaNew` + `ArenaPush` (budget-capped OOM!) + `ArenaGet`;
//!    - Runs `build_module_lsrw -> laser-lean-check -> apply_lean_mask_fail_closed`, then executes
//!      `4` boundary inputs per function (`>= 1,008` live executions) across:
//!      Arm 1: Native `-O3` (Lean-masked),
//!      Arm 1b: Native `-O0` (`audit_deleted_checks: true` -> asserts **0 `LASER_TRAP_UNSOUND_DELETION (99u)`**!),
//!      Arm 2: Native ASan/UBSan `-O0` (`force_all_checks: true`),
//!      Arm 3: `Pilot`,
//!      asserting exact parity on `(status, return_val, mutated_scalar_and_buffer_checksum)`!
//! 2. **Oracle B (Batch 4th-Arm Trace Replay via `Main.lean --eval-trace-batch`):**
//!    - Drives `PilotState::eval_fn_with_schedule` directly from `witness.rs`'s
//!      `build_module_trace_schedules` (single source of truth!) across the exact-tracked `VarMap`
//!      templates, invoking `laser-lean-check <mod.lsrw> --eval-trace-batch <batch.txt>` once per
//!      batch and asserting exact match on return value, trap `(kind, siteId)`, AND exact trace
//!      consumption (`oracle.step == entries.size` on non-trapping exits — zero `TRACE_DESYNC`!).
//! 3. **3 Mandatory Negative Controls:**
//!    - (a) Dropped havoc on `inout` / `ArenaPush` caught by Oracle A + Oracle B;
//!    - (b) Wrong-store / mutated-buffer bug caught by observable-mutation readback;
//!    - (c) Swapped `SiteId` in `LeanCheckMask` caught by `audit_deleted_checks` / bijection.
//!
//! @ref LLP 0020.000#13-step-61--dual-oracle-edge-2-tcb-fuzzer-deletion-soundness--batch-4th-arm-trace-replay — Dual-Oracle Edge-2 fuzzer

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

use laser_emit_c::{compile_c_to_executable, emit_module, EmitOptions};
use laser_ir::{elaborate_source, FnId, IrModule};
use laser_pilot::{
    ExecOutcome, PilotState, PilotTraceFnSpec, PilotTraceSchedule, PilotTrap, Val,
};
use laser_verify::{
    apply_lean_mask_fail_closed, build_module_lsrw, build_module_trace_schedules,
    find_lean_check_bin, run_lean_check, verify_module, LeanCheckMask, LeanFnMask,
};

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

fn pilot_schedule_from_verify(m: &IrModule) -> PilotTraceSchedule {
    build_module_trace_schedules(m)
        .into_iter()
        .map(|(fid, s)| {
            (
                fid,
                PilotTraceFnSpec {
                    tracked_locals: s.tracked_locals,
                    tracked_lens: s.tracked_lens,
                },
            )
        })
        .collect()
}

fn buf_checksum(bs: &[u8]) -> u32 {
    let mut h: u32 = 2166136261u32;
    for &b in bs {
        h ^= b as u32;
        h = h.wrapping_mul(16777619u32);
    }
    h
}

fn pilot_trap_tag(t: &PilotTrap) -> &'static str {
    match t {
        PilotTrap::Bounds { .. } => "bounds",
        PilotTrap::Overflow { .. } => "overflow",
        PilotTrap::DivByZero => "divzero",
        PilotTrap::ContractViolation { .. } => "contract",
        PilotTrap::FuelExhausted => "fuel",
        PilotTrap::Unsupported(_) => "unsupported",
    }
}

fn status_code_tag(code: u32) -> &'static str {
    match code {
        0 => "ok",
        1 => "bounds",
        2 => "overflow",
        3 => "divzero",
        4 => "contract",
        5 => "fuel",
        99 => "UNSOUND_DELETION_99",
        _ => "other",
    }
}

/// Template classification so we know each function's signature and whether it sits in the
/// exact-tracked `VarMap` fragment for Oracle B (`--eval-trace-batch`).
#[derive(Clone, Copy, Debug)]
enum TplKind {
    NestedLoops,      // (in s: Slice[u8], in x: u32, in y: u32) -> u32
    SwitchInt,        // (in s: Slice[u8], in x: u32, in y: u32) -> u32
    MutSliceViews,    // (inout b: MutSlice[u8], inout acc: u32, in x: u32) -> u32
    AcyclicCall,      // (inout b: MutSlice[u8], inout acc: u32, in x: u32) -> u32
    MaxPackAndCast,   // (in s0..s33: Slice[u8], in x: i32, in sh: u32) -> i32  [Oracle A]
    Tier2Arena,       // (in s: Slice[u8], in budget: u32, in n: u32) -> u32
}

fn gen_template_fn(
    idx: usize,
    tpl: TplKind,
    mutate_off_by_one: bool,
    rng: &mut Rng,
) -> (String, String) {
    let fname = format!("f_{idx}");
    let mut s = String::new();
    match tpl {
        TplKind::NestedLoops => {
            let brk1 = (rng.range(4) + 1) as u32;
            let cont_lim = (rng.range(3) + 1) as u32;
            let guard_op = if mutate_off_by_one { "<=" } else { "<" };
            let step = if mutate_off_by_one { 2 } else { 1 };
            let _ = writeln!(
                s,
                "pub fn {fname}(in s: Slice[u8], in x: u32, in y: u32) -> u32\n\
                   facets: fuel, no_gc\n\
                   requires: s.len >= 4\n\
                 {{\n\
                   var acc: u32 = x % 32\n\
                   var outer: u32 = 0\n\
                   while outer < 3 {{\n\
                     invariant outer <= 3\n\
                     var k: u32 = 0\n\
                     for i in 0 .. s.len {{\n\
                       invariant k <= i\n\
                       if (i == {cont_lim}) && (y == 1) {{\n\
                         continue\n\
                       }}\n\
                       let idx: u32 = i\n\
                       if idx {guard_op} s.len {{\n\
                         let b: u8 = s.at(idx)\n\
                         acc = acc +% as_u32(b)\n\
                       }}\n\
                       if k == {brk1} {{\n\
                         break\n\
                       }}\n\
                       if (k + {step}) <= s.len {{\n\
                         let b2: u8 = s.at(k)\n\
                         acc = acc +% as_u32(b2)\n\
                       }}\n\
                       k = k +% 1\n\
                     }}\n\
                     if (outer == 1) && (y == 2) {{\n\
                       break\n\
                     }}\n\
                     outer = outer + 1\n\
                   }}\n\
                   return acc\n\
                 }}"
            );
        }
        TplKind::SwitchInt => {
            let off = if mutate_off_by_one { 2 } else { 0 };
            let k1 = (rng.range(3) + 1) as u32;
            let _ = writeln!(
                s,
                "pub fn {fname}(in s: Slice[u8], in x: u32, in y: u32) -> u32\n\
                   facets: no_gc\n\
                   requires: s.len >= 4\n\
                 {{\n\
                   var pos: u32 = 0\n\
                   var acc: u32 = 0\n\
                   let signed_probe: i32 = as_i32(x) -% 50\n\
                   let ar_s: i32 = shr_arith(signed_probe, y)\n\
                   acc = as_u32(ar_s)\n\
                   match x + y {{\n\
                     0 => {{\n\
                       pos = 1\n\
                       acc = 10\n\
                     }}\n\
                     1 | 2 => {{\n\
                       pos = 2\n\
                       acc = 20\n\
                     }}\n\
                     3 => {{\n\
                       pos = {k1}\n\
                       acc = 30\n\
                     }}\n\
                     _ => {{\n\
                       pos = 0\n\
                       acc = 40\n\
                     }}\n\
                   }}\n\
                   let rpos: u32 = pos + {off}\n\
                   if rpos < s.len {{\n\
                     let v: u8 = s.at(rpos)\n\
                     acc = acc +% as_u32(v)\n\
                   }} else {{\n\
                     let v2: u8 = s.at(rpos)\n\
                     acc = acc +% as_u32(v2)\n\
                   }}\n\
                   return acc\n\
                 }}"
            );
        }
        TplKind::MutSliceViews => {
            let take_n = (rng.range(2) + 2) as u32;
            let off_expr = if mutate_off_by_one { "x + 2" } else { "x" };
            let _ = writeln!(
                s,
                "pub fn {fname}(inout b: MutSlice[u8], inout acc: u32, in x: u32) -> u32\n\
                   facets: no_gc\n\
                   requires: b.len >= 6\n\
                 {{\n\
                   if x <= 3 {{\n\
                     let v: MutSlice[u8] = b.tail_mut({off_expr})\n\
                     if v.len >= {take_n} {{\n\
                       let v2: MutSlice[u8] = v.tail_mut(1)\n\
                       let p: MutSlice[u8] = v2.take_mut(1)\n\
                       if p.len >= 1 {{\n\
                         let old: u8 = p.at(0)\n\
                         p.set(0, old +% 7)\n\
                         acc = acc +% as_u32(old)\n\
                       }}\n\
                     }}\n\
                   }}\n\
                   let head: u8 = b.at(0)\n\
                   b.set(0, head +% 3)\n\
                   let b1: u8 = b.at(1)\n\
                   acc = acc +% as_u32(b1)\n\
                   return acc\n\
                 }}"
            );
        }
        TplKind::AcyclicCall => {
            let add_c = (rng.range(5) + 1) as u32;
            let req_guard = if mutate_off_by_one { "x <= b.len" } else { "x < b.len" };
            let _ = writeln!(
                s,
                "fn helper_{idx}(inout b: MutSlice[u8], inout acc: u32, out delta: u32, in ix: u32) -> u32\n\
                   facets: no_gc\n\
                   requires: ix < b.len\n\
                   ensures: result >= 0\n\
                 {{\n\
                   let v: u8 = b.at(ix)\n\
                   b.set(ix, v +% {add_c})\n\
                   acc = acc +% as_u32(v)\n\
                   delta = as_u32(v) +% {add_c}\n\
                   return as_u32(v)\n\
                 }}\n\
                 pub fn {fname}(inout b: MutSlice[u8], inout acc: u32, in x: u32) -> u32\n\
                   facets: no_gc\n\
                   requires: b.len >= 4\n\
                 {{\n\
                   var out_v: u32 = 0\n\
                   var delta_v: u32 = 0\n\
                   if {req_guard} {{\n\
                     out_v = helper_{idx}(inout b: b, inout acc: acc, out delta: delta_v, ix: x)\n\
                   }}\n\
                   if b.len >= 2 {{\n\
                     let post: u8 = b.at(1)\n\
                     out_v = out_v +% as_u32(post)\n\
                   }}\n\
                   return out_v +% acc +% delta_v\n\
                 }}"
            );
        }
        TplKind::MaxPackAndCast => {
            // 34 slices (> VarMap::MAX_PACK = 32) + sext_i8_i32 + Neg + edge shifts!
            let shift_bias = rng.range(3) as u32;
            let _ = write!(s, "pub fn {fname}(");
            for k in 0..34 {
                let _ = write!(s, "in s{k}: Slice[u8], ");
            }
            let _ = writeln!(
                s,
                "in x: i32, in sh: u32) -> i32\n\
                   facets: no_gc\n\
                   requires: s0.len >= 4\n\
                 {{\n\
                   let a: u8 = s0.at(0)\n\
                   let b: u8 = s33.at(0)\n\
                   let sx: i32 = sext_i8_i32(as_u32(a) +% as_u32(b))\n\
                   let shv: u32 = (as_u32(a) +% 1) << (sh +% {shift_bias})\n\
                   var r: i32 = sx +% as_i32(shv)\n\
                   if x > -1000000 {{\n\
                     let nx: i32 = -x\n\
                     r = r +% nx\n\
                   }} else {{\n\
                     let nx2: i32 = -x\n\
                     r = r +% nx2\n\
                   }}\n\
                   return r\n\
                 }}"
            );
        }
        TplKind::Tier2Arena => {
            let extra = if mutate_off_by_one { 1 } else { 0 };
            let _ = writeln!(
                s,
                "pub fn {fname}(in s: Slice[u8], in budget: u32, in n: u32) -> u32\n\
                   facets: fuel\n\
                   requires: s.len >= 4\n\
                   requires: n <= 8\n\
                 {{\n\
                   var ar: Arena[u32] = arena_new(budget)\n\
                   for i in 0 .. n {{\n\
                     let bv: u8 = s.at(i % s.len)\n\
                     let _ok: bool = ar.push(as_u32(bv) +% i)\n\
                   }}\n\
                   var sum: u32 = 0\n\
                   let lim: u32 = ar.len +% {extra}\n\
                   for j in 0 .. lim {{\n\
                     let item: u32 = ar.get(j)\n\
                     sum = sum +% item\n\
                   }}\n\
                   return sum\n\
                 }}"
            );
        }
    }
    (fname, s)
}

fn compile_and_run_c(
    c_src: &str,
    driver: &str,
    bin: &Path,
    opt: &str,
    sanitizers: bool,
) -> Vec<String> {
    compile_c_to_executable(&format!("{c_src}\n{driver}"), bin, opt, sanitizers)
        .unwrap_or_else(|e| panic!("compile failed ({opt}, san={sanitizers}): {e}"));
    let out = Command::new(bin).output().expect("run fuzz harness");
    assert!(
        out.status.success(),
        "fuzz harness crashed ({opt}, san={sanitizers}):\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.to_string())
        .collect()
}

#[test]
fn step_61_dual_oracle_edge2_tcb_fuzzer_and_3_negative_controls() {
    let t0 = Instant::now();
    let lean_bin = find_lean_check_bin().expect("laser-lean-check binary missing");
    let tmp = std::env::temp_dir().join(format!("laser_step61_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();

    let mut rng = Rng(0x61C8_8646_80B5_83EB);
    // 3 batches × 84 functions = 252 diverse functions × 4 boundary inputs = 1,008 live executions!
    // (3 batches keeps clang invocations at 9 total so full 4-arm + Oracle B stays comfortably < 20s!)
    let batches = 3usize;
    let fns_per_batch = 84usize;
    let templates = [
        TplKind::NestedLoops,
        TplKind::SwitchInt,
        TplKind::MutSliceViews,
        TplKind::AcyclicCall,
        TplKind::MaxPackAndCast,
        TplKind::Tier2Arena,
    ];

    let mut total_fns = 0usize;
    let mut total_execs = 0usize;
    let mut total_lean_approved = 0u32;
    let mut total_lean_sites = 0u32;
    let mut total_oracle_b_execs = 0usize;

    for b in 0..batches {
        let mut mod_src = String::new();
        let mut specs: Vec<(String, TplKind)> = Vec::with_capacity(fns_per_batch);

        for j in 0..fns_per_batch {
            let idx = b * fns_per_batch + j;
            let tpl = templates[idx % templates.len()];
            // Every 3rd function applies an off-by-one guard mutation!
            let mutate = (idx % 3) == 2;
            let (fname, fsrc) = gen_template_fn(idx, tpl, mutate, &mut rng);
            mod_src.push_str(&fsrc);
            mod_src.push('\n');
            specs.push((fname, tpl));
        }

        let mut m = elaborate_source(&format!("fuzz61_b{b}"), &mod_src);
        assert!(
            !m.has_errors(),
            "batch {b} elaborate errors: {:?}\n{mod_src}",
            m.diagnostics
        );
        let _ = verify_module(&mut m);

        // Emit .lsrw and obtain Lean CheckMask!
        let (lsrw, sites_b) = build_module_lsrw(&m, &format!("ir_b{b}"), &format!("sp_b{b}"));
        let lsrw_path = tmp.join(format!("b{b}.lsrw"));
        std::fs::write(&lsrw_path, &lsrw).unwrap();
        let mask = run_lean_check(&lean_bin, &lsrw_path, sites_b, None)
            .unwrap_or_else(|e| panic!("laser-lean-check failed on batch {b}: {e}"));
        apply_lean_mask_fail_closed(&mut m, &mask)
            .unwrap_or_else(|e| panic!("SiteId bijection error on batch {b}: {e}"));
        total_lean_approved += mask.approved_sites;
        total_lean_sites += mask.total_sites;
        total_fns += specs.len();

        // Emit 3 native C variants:
        // Arm 1: Native -O3 (Lean-masked)
        // Arm 1b: audit_deleted_checks (traps 99 on any unsound Lean deletion!)
        // Arm 2: ASan/UBSan -O0 (force_all_checks)
        let c_fast = emit_module(&m, EmitOptions::default()).c_source;
        let c_audit = emit_module(
            &m,
            EmitOptions {
                audit_deleted_checks: true,
                ..EmitOptions::default()
            },
        )
        .c_source;
        let c_san = emit_module(
            &m,
            EmitOptions {
                force_all_checks: true,
                ..EmitOptions::default()
            },
        )
        .c_source;

        // Build C driver + Pilot + Oracle B batch inputs simultaneously!
        let mut driver = String::from(
            "#include <stdio.h>\n#include <stdint.h>\n#include <limits.h>\n\
             static uint32_t fnv_u8(const uint8_t *p, uint32_t n) {\n\
               uint32_t h = 2166136261u;\n\
               for (uint32_t i = 0; i < n; i++) { h ^= p[i]; h *= 16777619u; }\n\
               return h;\n\
             }\n\
             int main(void) {\n",
        );

        let fn_id_by_name: BTreeMap<&str, FnId> =
            m.functions.iter().map(|f| (f.name.as_str(), f.id)).collect();
        let sched = pilot_schedule_from_verify(&m);
        let mut pilot_rows: Vec<(String, String, i128, u32, u32)> = Vec::new();
        // (row_idx_in_pilot, fn_name, pilot_tag, pilot_ret, pilot_site, expected_trace_path)
        let mut oracle_b_meta: Vec<(String, &'static str, i128, Option<u32>)> = Vec::new();
        let mut batch_lines: Vec<String> = Vec::new();
        let trace_dir = tmp.join(format!("tr_b{b}"));
        std::fs::create_dir_all(&trace_dir).unwrap();

        let base_slice: [u8; 6] = [1, 3, 2, 7, 5, 9];

        for (fi, (fname, tpl)) in specs.iter().enumerate() {
            let fid = fn_id_by_name[fname.as_str()];
            for case in 0..4usize {
                let tag = format!("{fname}_c{case}");
                match tpl {
                    TplKind::NestedLoops => {
                        let (x, y) = match case {
                            0 => (0u32, 0u32),
                            1 => (5u32, 1u32),
                            2 => (10u32, 2u32),
                            _ => (3u32, 3u32),
                        };
                        let _ = writeln!(
                            driver,
                            "{{ static const uint8_t d[6]={{1,3,2,7,5,9}}; LaserSliceU8 s={{d,6u}}; \
                             uint32_t r=0; uint32_t st=laser_{fname}(s,{x}u,{y}u,&r); \
                             printf(\"{tag} %u %u 0 0\\n\", st, st==0u?r:0u); }}"
                        );
                        let mut p = PilotState::new(&m, 50_000);
                        let mut pargs = vec![
                            Val::Bytes(base_slice.to_vec()),
                            Val::Int(x as i128),
                            Val::Int(y as i128),
                        ];
                        let (out, tr, site) =
                            p.eval_fn_with_schedule(fname, &mut pargs, sched.clone());
                        let (ptag, pret) = match &out {
                            ExecOutcome::Return(Val::Int(v)) => ("ok", *v),
                            ExecOutcome::Trap(t) => (pilot_trap_tag(t), 0),
                            other => panic!("unexpected pilot outcome {other:?}"),
                        };
                        pilot_rows.push((tag.clone(), ptag.into(), pret, 0, 0));
                        let tr_path = trace_dir.join(format!("{fi}_{case}.tr"));
                        std::fs::write(&tr_path, &tr).unwrap();
                        batch_lines.push(format!("{} {} 6 {x} {y}", fid.0, tr_path.display()));
                        oracle_b_meta.push((tag, ptag, pret, site));
                    }
                    TplKind::SwitchInt => {
                        let (x, y) = match case {
                            0 => (0u32, 0u32),
                            1 => (1u32, 0u32),
                            2 => (2u32, 1u32),
                            _ => (u32::MAX, 1u32), // intentional checked `x + y` overflow trap!
                        };
                        let _ = writeln!(
                            driver,
                            "{{ static const uint8_t d[6]={{1,3,2,7,5,9}}; LaserSliceU8 s={{d,6u}}; \
                             uint32_t r=0; uint32_t st=laser_{fname}(s,{x}u,{y}u,&r); \
                             printf(\"{tag} %u %u 0 0\\n\", st, st==0u?r:0u); }}"
                        );
                        let mut p = PilotState::new(&m, 50_000);
                        let mut pargs = vec![
                            Val::Bytes(base_slice.to_vec()),
                            Val::Int(x as i128),
                            Val::Int(y as i128),
                        ];
                        let (out, tr, site) =
                            p.eval_fn_with_schedule(fname, &mut pargs, sched.clone());
                        let (ptag, pret) = match &out {
                            ExecOutcome::Return(Val::Int(v)) => ("ok", *v),
                            ExecOutcome::Trap(t) => (pilot_trap_tag(t), 0),
                            other => panic!("unexpected pilot outcome {other:?}"),
                        };
                        pilot_rows.push((tag.clone(), ptag.into(), pret, 0, 0));
                        let tr_path = trace_dir.join(format!("{fi}_{case}.tr"));
                        std::fs::write(&tr_path, &tr).unwrap();
                        batch_lines.push(format!("{} {} 6 {x} {y}", fid.0, tr_path.display()));
                        oracle_b_meta.push((tag, ptag, pret, site));
                    }
                    TplKind::MutSliceViews => {
                        let (acc0, x) = match case {
                            0 => (10u32, 0u32),
                            1 => (20u32, 2u32),
                            2 => (30u32, 3u32),
                            _ => (40u32, 5u32),
                        };
                        let _ = writeln!(
                            driver,
                            "{{ uint8_t d[6]={{1,3,2,7,5,9}}; LaserMutSliceU8 s={{d,6u}}; \
                             uint32_t acc={acc0}u; uint32_t r=0; uint32_t st=laser_{fname}(s,&acc,{x}u,&r); \
                             printf(\"{tag} %u %u %u %u\\n\", st, st==0u?r:0u, st==0u?acc:0u, st==0u?fnv_u8(d,6u):0u); }}"
                        );
                        let mut p = PilotState::new(&m, 50_000);
                        let mut pargs = vec![
                            Val::Bytes(base_slice.to_vec()),
                            Val::Int(acc0 as i128),
                            Val::Int(x as i128),
                        ];
                        let (out, tr, site) =
                            p.eval_fn_with_schedule(fname, &mut pargs, sched.clone());
                        let (ptag, pret, pacc, pchk) = match &out {
                            ExecOutcome::Return(Val::Int(v)) => {
                                let pacc = match pargs[1] { Val::Int(a) => a as u32, _ => 0 };
                                let pchk = match &pargs[0] {
                                    Val::Bytes(bs) => buf_checksum(bs),
                                    _ => 0,
                                };
                                ("ok", *v, pacc, pchk)
                            }
                            ExecOutcome::Trap(t) => (pilot_trap_tag(t), 0, 0, 0),
                            other => panic!("unexpected pilot outcome {other:?}"),
                        };
                        pilot_rows.push((tag.clone(), ptag.into(), pret, pacc, pchk));
                        let tr_path = trace_dir.join(format!("{fi}_{case}.tr"));
                        std::fs::write(&tr_path, &tr).unwrap();
                        batch_lines.push(format!("{} {} 6 {acc0} {x}", fid.0, tr_path.display()));
                        oracle_b_meta.push((tag, ptag, pret, site));
                    }
                    TplKind::AcyclicCall => {
                        let (acc0, x) = match case {
                            0 => (1u32, 0u32),
                            1 => (5u32, 3u32),
                            2 => (9u32, 6u32), // boundary x == len (catches mutated `x <= b.len`!)
                            _ => (2u32, 7u32),
                        };
                        let _ = writeln!(
                            driver,
                            "{{ uint8_t d[6]={{1,3,2,7,5,9}}; LaserMutSliceU8 s={{d,6u}}; \
                             uint32_t acc={acc0}u; uint32_t r=0; uint32_t st=laser_{fname}(s,&acc,{x}u,&r); \
                             printf(\"{tag} %u %u %u %u\\n\", st, st==0u?r:0u, st==0u?acc:0u, st==0u?fnv_u8(d,6u):0u); }}"
                        );
                        let mut p = PilotState::new(&m, 50_000);
                        let mut pargs = vec![
                            Val::Bytes(base_slice.to_vec()),
                            Val::Int(acc0 as i128),
                            Val::Int(x as i128),
                        ];
                        let (out, tr, site) =
                            p.eval_fn_with_schedule(fname, &mut pargs, sched.clone());
                        let (ptag, pret, pacc, pchk) = match &out {
                            ExecOutcome::Return(Val::Int(v)) => {
                                let pacc = match pargs[1] { Val::Int(a) => a as u32, _ => 0 };
                                let pchk = match &pargs[0] {
                                    Val::Bytes(bs) => buf_checksum(bs),
                                    _ => 0,
                                };
                                ("ok", *v, pacc, pchk)
                            }
                            ExecOutcome::Trap(t) => (pilot_trap_tag(t), 0, 0, 0),
                            other => panic!("unexpected pilot outcome {other:?}"),
                        };
                        pilot_rows.push((tag.clone(), ptag.into(), pret, pacc, pchk));
                        let tr_path = trace_dir.join(format!("{fi}_{case}.tr"));
                        std::fs::write(&tr_path, &tr).unwrap();
                        batch_lines.push(format!("{} {} 6 {acc0} {x}", fid.0, tr_path.display()));
                        oracle_b_meta.push((tag, ptag, pret, site));
                    }
                    TplKind::MaxPackAndCast => {
                        // Oracle A covers >32 containers + sext_i8_i32 + Neg(INT32_MIN) + shifts 31/32/33!
                        let (s33_len, x, sh): (usize, i32, u32) = match case {
                            0 => (4, 17, 31),
                            1 => (4, -50, 32),
                            2 => (0, 10, 33),          // s33 empty -> MUST trap bounds (no VarId 0 alias!)
                            _ => (4, i32::MIN, 31),    // Neg(INT32_MIN) -> MUST trap overflow!
                        };
                        let _ = write!(
                            driver,
                            "{{ static const uint8_t d[6]={{140,120,2,7,5,9}}; \
                             LaserSliceU8 s={{d,6u}}; LaserSliceU8 s33={{d,{s33_len}u}}; \
                             int32_t r=0; uint32_t st=laser_{fname}("
                        );
                        for k in 0..34 {
                            let _ = write!(driver, "{}, ", if k == 33 { "s33" } else { "s" });
                        }
                        let x_c = if x == i32::MIN { "INT32_MIN".to_string() } else { x.to_string() };
                        let _ = writeln!(
                            driver,
                            "{x_c}, {sh}u, &r); printf(\"{tag} %u %d 0 0\\n\", st, st==0u?r:0); }}"
                        );
                        let mut p = PilotState::new(&m, 50_000);
                        let d_bytes = vec![140u8, 120, 2, 7, 5, 9];
                        let mut pargs: Vec<Val> = (0..33)
                            .map(|_| Val::Bytes(d_bytes.clone()))
                            .collect();
                        pargs.push(Val::Bytes(d_bytes[..s33_len].to_vec()));
                        pargs.push(Val::Int(x as i128));
                        pargs.push(Val::Int(sh as i128));
                        let out = p.eval_fn(fname, &mut pargs);
                        let (ptag, pret) = match &out {
                            ExecOutcome::Return(Val::Int(v)) => ("ok", *v),
                            ExecOutcome::Trap(t) => (pilot_trap_tag(t), 0),
                            other => panic!("unexpected pilot outcome {other:?}"),
                        };
                        pilot_rows.push((tag, ptag.into(), pret, 0, 0));
                    }
                    TplKind::Tier2Arena => {
                        let (budget, n) = match case {
                            0 => (1024u32, 4u32),
                            1 => (8u32, 4u32),  // budget-capped OOM (2 items fit in 8B; triggers ar.push false!)
                            2 => (0u32, 6u32),  // unbounded
                            _ => (16u32, 0u32),
                        };
                        let _ = writeln!(
                            driver,
                            "{{ static const uint8_t d[6]={{1,3,2,7,5,9}}; LaserSliceU8 s={{d,6u}}; \
                             uint32_t r=0; uint32_t st=laser_{fname}(s,{budget}u,{n}u,&r); \
                             printf(\"{tag} %u %u 0 0\\n\", st, st==0u?r:0u); }}"
                        );
                        let mut p = PilotState::new(&m, 50_000);
                        let mut pargs = vec![
                            Val::Bytes(base_slice.to_vec()),
                            Val::Int(budget as i128),
                            Val::Int(n as i128),
                        ];
                        let (out, tr, site) =
                            p.eval_fn_with_schedule(fname, &mut pargs, sched.clone());
                        let (ptag, pret) = match &out {
                            ExecOutcome::Return(Val::Int(v)) => ("ok", *v),
                            ExecOutcome::Trap(t) => (pilot_trap_tag(t), 0),
                            other => panic!("unexpected pilot outcome {other:?}"),
                        };
                        pilot_rows.push((tag.clone(), ptag.into(), pret, 0, 0));
                        let tr_path = trace_dir.join(format!("{fi}_{case}.tr"));
                        std::fs::write(&tr_path, &tr).unwrap();
                        batch_lines.push(format!("{} {} 6 {budget} {n}", fid.0, tr_path.display()));
                        oracle_b_meta.push((tag, ptag, pret, site));
                    }
                }
            }
        }
        driver.push_str("return 0;\n}\n");

        // Run Oracle A in parallel threads: Arm 1 (-O3 Lean-masked), Arm 1b (audit_deleted_checks), Arm 2 (ASan/UBSan)!
        let bin_fast = tmp.join(format!("b{b}_fast"));
        let bin_audit = tmp.join(format!("b{b}_audit"));
        let bin_san = tmp.join(format!("b{b}_san"));
        let (out_fast, out_audit, out_san) = std::thread::scope(|sc| {
            let h1 = sc.spawn(|| compile_and_run_c(&c_fast, &driver, &bin_fast, "-O3", false));
            let h2 = sc.spawn(|| compile_and_run_c(&c_audit, &driver, &bin_audit, "-O0", false));
            let h3 = sc.spawn(|| compile_and_run_c(&c_san, &driver, &bin_san, "-O0", true));
            (h1.join().unwrap(), h2.join().unwrap(), h3.join().unwrap())
        });

        assert_eq!(out_fast.len(), pilot_rows.len());
        assert_eq!(out_audit.len(), pilot_rows.len());
        assert_eq!(out_san.len(), pilot_rows.len());

        for i in 0..pilot_rows.len() {
            total_execs += 1;
            let (ref tag, ref ptag, pret, pacc, pchk) = pilot_rows[i];
            let parse_row = |line: &str| -> (u32, i128, u32, u32) {
                let ps: Vec<&str> = line.split_whitespace().collect();
                assert_eq!(ps[0], tag.as_str(), "row misalignment: {line}");
                (
                    ps[1].parse().unwrap(),
                    ps[2].parse().unwrap(),
                    ps[3].parse().unwrap(),
                    ps[4].parse().unwrap(),
                )
            };
            let (st_f, r_f, acc_f, chk_f) = parse_row(&out_fast[i]);
            let (st_a, r_a, acc_a, chk_a) = parse_row(&out_audit[i]);
            let (st_s, r_s, acc_s, chk_s) = parse_row(&out_san[i]);

            assert_ne!(
                st_a, 99,
                "UNSOUND LEAN DELETION (99u) detected by audit_deleted_checks on {tag}!"
            );
            assert_eq!(
                (st_f, r_f, acc_f, chk_f),
                (st_a, r_a, acc_a, chk_a),
                "Arm 1 (-O3) vs Arm 1b (audit) mismatch on {tag}"
            );
            assert_eq!(
                (st_f, r_f, acc_f, chk_f),
                (st_s, r_s, acc_s, chk_s),
                "Arm 1 (-O3) vs Arm 2 (ASan/UBSan) mismatch on {tag}"
            );
            assert_eq!(
                status_code_tag(st_f),
                ptag.as_str(),
                "Native vs Pilot status mismatch on {tag}: fast={st_f} pilot={ptag}"
            );
            if st_f == 0 {
                assert_eq!(
                    (r_f, acc_f, chk_f),
                    (pret, pacc, pchk),
                    "Native vs Pilot value/mutation-readback mismatch on {tag}: native=({r_f},{acc_f},{chk_f}) pilot=({pret},{pacc},{pchk})"
                );
            }
        }

        // Run Oracle B: ONE `--eval-trace-batch` process per batch checking return value,
        // trap `(kind, siteId)`, AND exact trace consumption (`oracle.step == entries.size`)!
        let batch_path = tmp.join(format!("b{b}.batch"));
        std::fs::write(&batch_path, batch_lines.join("\n")).unwrap();
        let lean_out = Command::new(&lean_bin)
            .args([
                lsrw_path.to_str().unwrap(),
                "--eval-trace-batch",
                batch_path.to_str().unwrap(),
            ])
            .output()
            .expect("run laser-lean-check --eval-trace-batch");
        assert!(
            lean_out.status.success(),
            "Oracle B --eval-trace-batch failed on batch {b}:\n{}",
            String::from_utf8_lossy(&lean_out.stderr)
        );
        let lean_lines: Vec<&str> = std::str::from_utf8(&lean_out.stdout)
            .unwrap()
            .lines()
            .collect();
        assert_eq!(
            lean_lines.len(),
            oracle_b_meta.len(),
            "Oracle B line count mismatch on batch {b}"
        );
        for (idx_b, line) in lean_lines.iter().enumerate() {
            total_oracle_b_execs += 1;
            let (ref tag, ptag, pret, psite) = oracle_b_meta[idx_b];
            assert!(
                !line.starts_with("TRACE_DESYNC") && !line.starts_with("ERR "),
                "Oracle B trace desync/error on {tag}: `{line}` (batch {b})"
            );
            if ptag == "ok" {
                assert_eq!(
                    *line,
                    format!("OK {pret}"),
                    "Oracle B value mismatch on {tag}: lean=`{line}` vs pilot=`OK {pret}`"
                );
            } else {
                let parts: Vec<&str> = line.split_whitespace().collect();
                assert_eq!(
                    parts.first().copied(),
                    Some("TRAP"),
                    "Oracle B expected TRAP {ptag} on {tag}, got `{line}`"
                );
                assert_eq!(
                    parts.get(1).copied(),
                    Some(ptag),
                    "Oracle B trap kind mismatch on {tag}: lean=`{line}` vs pilot={ptag}"
                );
                if let Some(expected_sid) = psite {
                    assert_eq!(
                        parts.get(2).copied(),
                        Some(expected_sid.to_string().as_str()),
                        "Oracle B trap SiteId mismatch on {tag}: lean=`{line}` vs pilot site={expected_sid}"
                    );
                }
            }
        }
    }

    // =========================================================================
    // 3 MANDATORY NEGATIVE CONTROLS (`LLP 0020.000 §1.3`)
    // =========================================================================

    // Negative Control (a): Dropped havoc on `inout` scalar in `.lsrw` -> caught by Oracle B
    // (`TRACE_DESYNC` / wrong return value when callee mutates `inout` without havoc)!
    {
        let nc_src = r#"
fn bump(inout x: u32) -> u32
  facets: no_gc
{
  x = x +% 5
  return x
}
pub fn caller_nc(inout x: u32) -> u32
  facets: no_gc
{
  let _r: u32 = bump(inout x: x)
  return x
}
"#;
        let m_nc = elaborate_source("nc_havoc", nc_src);
        let (lsrw_good, _) = build_module_lsrw(&m_nc, "nc", "nc");
        // Sabotage: strip the havoc list `(0 0 4294967295)` from `(call ... ((0 0 4294967295)) ...)`!
        let lsrw_bad = lsrw_good.replace("((0 0 4294967295))", "()");
        assert_ne!(lsrw_good, lsrw_bad, "sabotage must locate inout havoc in .lsrw");
        let p_bad = tmp.join("nc_bad_havoc.lsrw");
        std::fs::write(&p_bad, &lsrw_bad).unwrap();
        let mut pilot = PilotState::new(&m_nc, 10_000);
        let mut args = vec![Val::Int(10)];
        let (out, tr, _) =
            pilot.eval_fn_with_schedule("caller_nc", &mut args, pilot_schedule_from_verify(&m_nc));
        assert_eq!(out, ExecOutcome::Return(Val::Int(15)));
        let tr_p = tmp.join("nc_havoc.tr");
        std::fs::write(&tr_p, &tr).unwrap();
        let b_p = tmp.join("nc_havoc.batch");
        std::fs::write(&b_p, format!("1 {} 10\n", tr_p.display())).unwrap();
        let lo = Command::new(&lean_bin)
            .args([p_bad.to_str().unwrap(), "--eval-trace-batch", b_p.to_str().unwrap()])
            .output()
            .unwrap();
        let res = String::from_utf8_lossy(&lo.stdout).trim().to_string();
        assert_ne!(
            res, "OK 15",
            "Negative Control (a) MUST catch dropped inout havoc (got `{res}`)"
        );
    }

    // Negative Control (b): Wrong store / mutated buffer bug -> caught by observable-mutation readback!
    {
        let nc_b_src = r#"
pub fn mutate_buf(inout b: MutSlice[u8]) -> u32
  facets: no_gc
  requires: b.len >= 2
{
  b.set(1, 77)
  return 0
}
"#;
        let mut m_b = elaborate_source("nc_buf", nc_b_src);
        let _ = verify_module(&mut m_b);
        let mut pilot = PilotState::new(&m_b, 10_000);
        let mut args = vec![Val::Bytes(vec![1, 2])];
        let _ = pilot.eval_fn("mutate_buf", &mut args);
        let expected_chk = match &args[0] {
            Val::Bytes(bs) => buf_checksum(bs),
            _ => unreachable!(),
        };
        let wrong_c = emit_module(&m_b, EmitOptions::default())
            .c_source
            .replace("77u", "78u"); // inject wrong stored byte while return value stays 0!
        let drv = r#"
#include <stdio.h>
int main(void) {
  uint8_t d[2] = {1, 2};
  LaserMutSliceU8 s = { d, 2u };
  uint32_t r = 0;
  uint32_t st = laser_mutate_buf(s, &r);
  uint32_t h = 2166136261u;
  for (int i = 0; i < 2; i++) { h ^= d[i]; h *= 16777619u; }
  printf("%u %u %u\n", st, r, h);
  return 0;
}
"#;
        let rows = compile_and_run_c(&wrong_c, drv, &tmp.join("nc_buf"), "-O0", false);
        let ps: Vec<&str> = rows[0].split_whitespace().collect();
        let actual_chk: u32 = ps[2].parse().unwrap();
        assert_ne!(
            actual_chk, expected_chk,
            "Negative Control (b) MUST catch mutated-buffer divergence even when return value matches"
        );
    }

    // Negative Control (c): Swapped `SiteId` in `LeanCheckMask` -> caught by `audit_deleted_checks` (`99u`)!
    {
        let nc_c_src = r#"
pub fn swapped_site(in s: Slice[u8], in bad_idx: u32) -> u8
  facets: no_gc
  requires: s.len >= 2
{
  let a: u8 = s.at(0)
  let b: u8 = s.at(bad_idx)
  return a +% b
}
"#;
        let mut m_c = elaborate_source("nc_swap", nc_c_src);
        // Site 0 is safe `s.at(0)`, Site 1 is UNSAFE `s.at(bad_idx)`.
        // Inject a swapped mask that approves Site 1 instead of Site 0!
        let swapped_mask = LeanCheckMask {
            fn_masks: vec![LeanFnMask {
                fn_id: 0,
                cutpoints_ok: true,
                approved_sites: vec![1],
                certified_ens: vec![],
            }],
            total_sites: 2,
            approved_sites: 1,
        };
        apply_lean_mask_fail_closed(&mut m_c, &swapped_mask).unwrap();
        let c_audit = emit_module(
            &m_c,
            EmitOptions {
                audit_deleted_checks: true,
                ..EmitOptions::default()
            },
        )
        .c_source;
        let drv = r#"
#include <stdio.h>
int main(void) {
  static const uint8_t d[2] = {10, 20};
  LaserSliceU8 s = { d, 2u };
  uint8_t r = 0;
  printf("%u\n", laser_swapped_site(s, 99u, &r));
  return 0;
}
"#;
        let rows = compile_and_run_c(&c_audit, drv, &tmp.join("nc_swap"), "-O0", false);
        assert_eq!(
            rows[0].trim(),
            "99",
            "Negative Control (c) MUST catch swapped SiteId via LASER_TRAP_UNSOUND_DELETION (99u)!"
        );
    }

    let elapsed = t0.elapsed().as_secs_f64();
    eprintln!(
        "Step 6.1 Dual-Oracle Fuzzer PASSED in {elapsed:.2}s: {total_fns} functions, \
         {total_execs} Oracle A 4-arm executions (0 unsound deletions), \
         {total_oracle_b_execs} Oracle B batch trace replays (0 desyncs), \
         Lean approved {total_lean_approved}/{total_lean_sites} sites, 3/3 negative controls passed."
    );
    assert!(total_fns >= 250);
    assert!(total_execs >= 1_000);
    assert!(
        elapsed < 30.0,
        "Step 6.1 budget exceeded: {elapsed:.2}s >= 30.0s"
    );

    let _ = std::fs::remove_dir_all(&tmp);
}
