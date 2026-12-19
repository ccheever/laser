//! Step 4.2 & Step 4.3 End-to-End Lean 4 Edge-2 Integration Suite (`LLP 0018.000 §1.3–§1.4`).
//!
//! Verifies:
//! 1. **Step 4.2 Vertical Slice (4 benchmarks):**
//!    - `examples/slab_scan.lsr` (`ForCounted`, `SlabView`, `Slice`, `requires:`, `ensures:`),
//!    - Wrapping-counter slice loop (`while i < s.len { ... i = i +% 1 }`),
//!    - Two-function acyclic module with internal callee `requires:` + `ensures:` (bottom-up!),
//!    - Integer-tightened Chvátal-Gomory benchmark (`x + y <= 1 && x - y <= 0 => x <= 0`, `div = 2`!).
//!    Asserts Lean's `CheckMask` directly sets `emit.rs` `unchecked` flags (`SiteId` bijection +
//!    zero `LASER_TRAP_` on Lean-approved sites), AND verifies `--emit-kernel` (`by decide`, ZERO
//!    `native_decide`!) directly in Lean 4.36.0's kernel!
//! 2. **Executable 4th Differential Arm (`Semantics.lean == Pilot == ASan/UBSan -O0 == Native -O3`):**
//!    Runs `laser-lean-check --eval` on deterministic vertical-slice programs and asserts exact
//!    4-arm agreement across normal and trapping boundary inputs!
//! 3. **Step 4.3 Corpus Coverage Curve & Non-Defensive Inductive Loops:**
//!    Measures exact Lean-certified deletion coverage across `examples/slab_scan`, `std/fmt_bytes`,
//!    `std/sha256`, Target B (`http1_parse`, `webhook_json`, `conn_machine`), and non-defensive
//!    inductive loops without inner `if idx < len` guards!
//! 4. **Adversarial Witness Mutation Suite (8/8 Mandatory Rejections / Fail-Closed):**
//!    Perturbed Farkas multiplier, invalid CG divisor, weakened loop invariant (must revoke ENTIRE
//!    function mask!), forged `unchecked = true`, forged signed `WrapSub`, caller relying on
//!    uncertified callee `ensures:`, recursive SCC (must fail closed!), and false `ensures:`.
//!
//! @ref LLP 0018.000#13-step-42--narrow-mechanized-lean-4-vertical-slice--provenance-producer-leanlasercheck — Step 4.2/4.3 suite

use std::path::PathBuf;
use std::process::Command;

use laser_emit_c::{compile_c_to_executable, emit_module, EmitOptions};
use laser_ir::{elaborate_source, load_program_from_disk_with_std, IrStmt};
use laser_pilot::{ExecOutcome, PilotState, Val};
use laser_verify::{
    apply_lean_mask_fail_closed, build_module_lsrw, extract_proof_cert, find_lean_check_bin,
    run_lean_check, verify_module, LinIneq, ProofCert,
};

fn lean_bin_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap();
    PathBuf::from(home).join(".elan/toolchains/leanprover--lean4---v4.36.0/bin")
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

#[test]
fn step_42_lean_vertical_slice_kernel_replay_and_4th_differential_arm() {
    let lean_check = find_lean_check_bin()
        .expect("laser-lean-check binary missing — run `cd lean/LaserCheck && lake build`");
    let root = repo_root();
    let tmp = std::env::temp_dir().join(format!("laser_lean_42_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);

    // ------------------------------------------------------------------
    // Benchmark 1: `examples/slab_scan.lsr` (ForCounted + SlabView + Slice + requires + ensures)
    // PLUS strict `--emit-kernel` (`by decide`, ZERO `native_decide`!) verified by `lean`!
    // ------------------------------------------------------------------
    let slab_src = std::fs::read_to_string(root.join("examples/slab_scan.lsr")).unwrap();
    let mut slab_ir = elaborate_source("slab_scan", &slab_src);
    assert!(!slab_ir.has_errors(), "{:?}", slab_ir.diagnostics);
    let (lsrw, total_sites) = build_module_lsrw(&slab_ir, "ir_slab", "spec_slab");
    let lsrw_path = tmp.join("slab_scan.lsrw");
    let kernel_lean_path = tmp.join("SlabScanReplay.lean");
    std::fs::write(&lsrw_path, &lsrw).unwrap();

    let mask = run_lean_check(&lean_check, &lsrw_path, total_sites, Some(&kernel_lean_path))
        .expect("laser-lean-check failed on slab_scan");
    assert_eq!(
        mask.approved_sites, mask.total_sites,
        "slab_scan MUST certify 100% of sites in Lean! mask={mask:?}\nlsrw:\n{lsrw}"
    );
    let fm0 = mask.fn_masks.iter().find(|f| f.fn_id == 0).unwrap();
    assert!(fm0.cutpoints_ok, "filter_messages cutpoints must pass");
    assert_eq!(
        fm0.certified_ens,
        vec![0],
        "filter_messages `ensures: result <= slab.len` MUST be Lean-certified!"
    );

    // Apply Lean's mask fail-closed onto freshly elaborated `slab_ir` (WITHOUT calling `verify_t1`!)
    // and verify emitted C11 has ZERO interior `LASER_TRAP_BOUNDS` in `filter_messages`!
    apply_lean_mask_fail_closed(&mut slab_ir, &mask).expect("SiteId bijection must hold");
    let emitted = emit_module(&slab_ir, EmitOptions::default());
    let body = emitted.c_source.split("#endif /* LASER_RT_H */").nth(1).unwrap();
    assert!(
        !body.contains("LASER_TRAP_BOUNDS") && !body.contains("LASER_TRAP_OVERFLOW"),
        "Lean-masked slab_scan must have 0 interior bounds/overflow traps!\n{body}"
    );

    // Run real Lean 4.36.0 kernel (`by decide`) on the EXACT emitted replay file!
    let lean_exe = lean_bin_dir().join("lean");
    let replay_src = std::fs::read_to_string(&kernel_lean_path).unwrap();
    assert!(
        !replay_src.contains("native_decide"),
        "native_decide is BANNED in kernel replay!"
    );
    let kout = Command::new(&lean_exe)
        .arg(&kernel_lean_path)
        .env("LEAN_PATH", root.join("lean/LaserCheck/.lake/build/lib/lean"))
        .output()
        .expect("run lean kernel replay");
    assert!(
        kout.status.success(),
        "Lean kernel replay (`by decide`) FAILED:\n{}\n{}",
        String::from_utf8_lossy(&kout.stdout),
        String::from_utf8_lossy(&kout.stderr)
    );
    let kstdout = String::from_utf8_lossy(&kout.stdout);
    assert!(
        !kstdout.contains("ofReduceBool") && !kstdout.contains("sorryAx"),
        "Kernel replay used forbidden axiom!\n{kstdout}"
    );

    // ------------------------------------------------------------------
    // Benchmark 2 + 3 + 4: Wrapping-counter slice loop, bottom-up internal callee
    // `requires:` + `ensures:`, and Chvátal-Gomory div-2 integer tightening (`HaveCut` + `FarkasCG`)!
    // ------------------------------------------------------------------
    let slice_src = r#"
fn safe_read(in s: Slice[u8], in idx: u32) -> u8
  facets: no_gc
  requires: idx < s.len
{
  return s.at(idx)
}

pub fn wrap_counter_sum(in s: Slice[u8]) -> u32
  facets: fuel, no_gc
{
  var i: u32 = 0
  var acc: u32 = 0
  while i < s.len {
    let b: u8 = safe_read(s: s, idx: i)
    acc = acc +% as_u32(b)
    i = i +% 1
  }
  return acc
}

pub fn cg_tighten_check(in x: i32, in y: i32, in s: Slice[u8]) -> u8
  facets: no_gc
  requires: s.len >= 4
{
  if ((x + y) <= 1) && ((x - y) <= 0) {
    if x >= 0 {
      return s.at(x)
    }
  }
  return 0
}
"#;
    let mut sl_ir = elaborate_source("vertical_slice", slice_src);
    assert!(!sl_ir.has_errors(), "{:?}", sl_ir.diagnostics);
    let (sl_lsrw, sl_sites) = build_module_lsrw(&sl_ir, "ir_vs", "spec_vs");
    let sl_path = tmp.join("vertical_slice.lsrw");
    std::fs::write(&sl_path, &sl_lsrw).unwrap();
    let sl_mask = run_lean_check(&lean_check, &sl_path, sl_sites, None)
        .expect("laser-lean-check on vertical_slice");
    // `safe_read` (1 site: `s.at(idx)`), `wrap_counter_sum` (1 site: `safe_read` call requires),
    // and `cg_tighten_check` (bounds check on `s.at(x)` via `x <= 0` CG div-2!).
    assert!(
        sl_mask.fn_masks.iter().all(|fm| fm.cutpoints_ok),
        "all 3 vertical-slice functions must pass cutpoints: {sl_mask:?}\n{sl_lsrw}"
    );
    assert!(
        sl_mask.approved_sites >= 3,
        "expected >= 3 Lean-approved sites (safe_read + wrap_counter_sum + cg_tighten): {sl_mask:?}\n{sl_lsrw}"
    );
    apply_lean_mask_fail_closed(&mut sl_ir, &sl_mask).expect("SiteId bijection");

    // Verify standalone Chvátal-Gomory div-2 + chained `HaveCut` extraction directly:
    // From `x + y <= 1` and `x - y <= 0`, prove `x <= 0` (`div = 2`) AND with `-z <= 0` prove `x - z <= 0`!
    let hyps = vec![
        LinIneq::from_terms([(0, 1), (1, 1)], 1),   // x + y <= 1
        LinIneq::from_terms([(0, 1), (1, -1)], 0),  // x - y <= 0
        LinIneq::from_terms([(2, -1), (3, 1)], 1),  // -z + w <= 1
        LinIneq::from_terms([(2, -1), (3, -1)], 0), // -z - w <= 0  => -2z <= 1 => -z <= 0
    ];
    let goal_x = LinIneq::from_terms([(0, 1)], 0); // x <= 0 (requires div=2!)
    let cert_x = extract_proof_cert(&hyps, &goal_x).expect("CG div-2 must derive x <= 0");
    assert!(matches!(cert_x, ProofCert::FarkasCG { div: 2, .. }));
    assert!(cert_x.verify(&hyps, &goal_x));

    let goal_xz = LinIneq::from_terms([(0, 1), (2, -1)], 0); // x - z <= 0 (requires chained HaveCut!)
    let cert_xz = extract_proof_cert(&hyps, &goal_xz).expect("Chained HaveCut must derive x - z <= 0");
    assert!(matches!(cert_xz, ProofCert::HaveCut { .. }));
    assert!(cert_xz.verify(&hyps, &goal_xz));

    // ------------------------------------------------------------------
    // Executable 4th Differential Arm (`Semantics.lean == Pilot == -O0 ASan == -O3`)!
    // ------------------------------------------------------------------
    let arm4_src = r#"
pub fn arith_loop(in n: u32, in seed: u32) -> u32
  facets: fuel, no_gc
  requires: n <= 50
{
  var acc: u32 = seed
  var i: u32 = 0
  while i < n {
    if (i & 1) == 0 {
      acc = acc +% (i +% 3)
    } else {
      acc = acc +% 1
    }
    i = i +% 1
  }
  return acc
}

pub fn checked_sub_trap(in a: u32, in b: u32) -> u32
  facets: no_gc
{
  return a - b
}
"#;
    let mut a4_ir = elaborate_source("arm4_test", arm4_src);
    assert!(!a4_ir.has_errors(), "{:?}", a4_ir.diagnostics);
    let _ = verify_module(&mut a4_ir);
    let (a4_lsrw, _) = build_module_lsrw(&a4_ir, "ir_a4", "spec_a4");
    let a4_path = tmp.join("arm4.lsrw");
    std::fs::write(&a4_path, &a4_lsrw).unwrap();

    let fast = emit_module(&a4_ir, EmitOptions::default());
    let checked = emit_module(&a4_ir, EmitOptions { force_all_checks: true, ..EmitOptions::default() });
    let driver = r#"
#include <stdio.h>
int main(void) {
  uint32_t r = 0, st = 0;
  st = laser_arith_loop(10u, 7u, &r); printf("L1 %u %u\n", st, r);
  st = laser_arith_loop(0u, 99u, &r); printf("L2 %u %u\n", st, r);
  st = laser_checked_sub_trap(10u, 3u, &r); printf("S1 %u %u\n", st, r);
  st = laser_checked_sub_trap(3u, 10u, &r); printf("S2 %u 0\n", st);
  return 0;
}
"#;
    let b1 = tmp.join("a4_o3");
    let b2 = tmp.join("a4_san");
    compile_c_to_executable(&format!("{}{driver}", fast.c_source), &b1, "-O3", false).unwrap();
    compile_c_to_executable(&format!("{}{driver}", checked.c_source), &b2, "-O0", true).unwrap();
    let o1 = String::from_utf8_lossy(&Command::new(&b1).output().unwrap().stdout).to_string();
    let o2 = String::from_utf8_lossy(&Command::new(&b2).output().unwrap().stdout).to_string();
    assert_eq!(o1, o2, "Arm 1 (-O3) != Arm 2 (ASan)");

    let cases: [(&str, &str, u32, u32, u32); 4] = [
        ("L1", "arith_loop", 0, 10, 7),
        ("L2", "arith_loop", 0, 0, 99),
        ("S1", "checked_sub_trap", 1, 10, 3),
        ("S2", "checked_sub_trap", 1, 3, 10),
    ];
    for (idx, &(tag, fname, fid, a, b)) in cases.iter().enumerate() {
        let mut pilot = PilotState::new(&a4_ir, 100_000);
        let p_out = pilot.eval_fn(fname, &mut [Val::Int(a as i128), Val::Int(b as i128)]);
        let lean_out = Command::new(&lean_check)
            .args([a4_path.to_str().unwrap(), "--eval", &fid.to_string(), &a.to_string(), &b.to_string()])
            .output()
            .unwrap();
        assert!(lean_out.status.success());
        let lstr = String::from_utf8_lossy(&lean_out.stdout).trim().to_string();
        let c_line = o1.lines().nth(idx).unwrap();
        match p_out {
            ExecOutcome::Return(Val::Int(v)) => {
                assert_eq!(lstr, format!("OK {v}"), "Arm 4 (Lean) != Pilot on {tag}");
                assert_eq!(c_line, format!("{tag} 0 {}", v as u32), "Arm 1/2 != Pilot on {tag}");
            }
            ExecOutcome::Trap(_) => {
                assert!(lstr.starts_with("TRAP "), "Arm 4 (Lean) missed trap on {tag}: {lstr}");
                assert_eq!(c_line, format!("{tag} 2 0"), "Arm 1/2 missed overflow trap on {tag}");
            }
            other => panic!("unexpected Pilot outcome: {other:?}"),
        }
    }

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn step_43_corpus_coverage_curve_and_8_adversarial_witness_mutations() {
    let lean_check = find_lean_check_bin()
        .expect("laser-lean-check binary missing — run `cd lean/LaserCheck && lake build`");
    let root = repo_root();
    let std_dir = root.join("std");
    let tmp = std::env::temp_dir().join(format!("laser_lean_43_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);

    // 1. Measure & publish Lean-certified deletion coverage across `examples/`, `std/`, Target A, and Target B!
    let corpus_files = [
        "examples/slab_scan.lsr",
        "examples/http_head.lsr",
        "std/fmt_bytes.lsr",
        "std/sha256.lsr",
        "targets/target_b_edge_router/laser/http1_parse.lsr",
        "targets/target_b_edge_router/laser/webhook_json.lsr",
        "targets/target_b_edge_router/laser/conn_machine.lsr",
        "targets/target_a1_seam/laser/ascii_simd.lsr",
        "targets/target_a1_seam/laser/ibsl_v1.lsr",
        "targets/target_a3_dispatch/laser/dispatch_arith_laser.lsr",
    ];
    let mut grand_approved = 0u32;
    let mut grand_total = 0u32;
    for rel in corpus_files {
        let prog = load_program_from_disk_with_std(&root.join(rel), Some(&std_dir)).unwrap();
        let stem = PathBuf::from(rel)
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        let mut m = prog.modules.into_iter().find(|m| m.name == stem).unwrap();
        let (lsrw, total) = build_module_lsrw(&m, "ir_c", "spec_c");
        let p = tmp.join(format!("{stem}.lsrw"));
        std::fs::write(&p, &lsrw).unwrap();
        let t0 = std::time::Instant::now();
        let mask = run_lean_check(&lean_check, &p, total, None)
            .unwrap_or_else(|e| panic!("laser-lean-check crashed on {rel}: {e}"));
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        apply_lean_mask_fail_closed(&mut m, &mask)
            .unwrap_or_else(|e| panic!("SiteId bijection failed on {rel}: {e}"));
        println!(
            "LEAN_COVERAGE {rel}: {}/{} sites Lean-certified ({:.1}%) in {:.2} ms",
            mask.approved_sites,
            mask.total_sites,
            if mask.total_sites == 0 { 100.0 } else { 100.0 * mask.approved_sites as f64 / mask.total_sites as f64 },
            ms
        );
        assert!(ms < 200.0, "Lean check exceeded latency budget on {rel}: {ms:.1} ms");
        // Hard regression gates: `slab_scan`, `std/fmt_bytes`, `std/sha256`, and all 3 Target B modules MUST be 100%!
        if matches!(
            rel,
            "examples/slab_scan.lsr"
                | "std/fmt_bytes.lsr"
                | "std/sha256.lsr"
                | "targets/target_b_edge_router/laser/http1_parse.lsr"
                | "targets/target_b_edge_router/laser/webhook_json.lsr"
                | "targets/target_b_edge_router/laser/conn_machine.lsr"
                | "targets/target_a3_dispatch/laser/dispatch_arith_laser.lsr"
        ) {
            assert_eq!(
                mask.approved_sites, mask.total_sites,
                "{rel} MUST stay at 100% Lean-certified site coverage!"
            );
        }
        grand_approved += mask.approved_sites;
        grand_total += mask.total_sites;
    }
    println!(
        "LEAN_COVERAGE TOTAL: {grand_approved}/{grand_total} ({:.1}%)",
        100.0 * grand_approved as f64 / grand_total.max(1) as f64
    );
    assert!(grand_approved > 0 && grand_total > 0);

    // 2. Non-defensive inductive loop benchmark (NO inner `if idx < buf.len` guard!).
    let non_def_src = r#"
pub fn unguarded_prefix_sum(in buf: Slice[u8], in n: u32) -> u32
  facets: fuel, no_gc
  requires: n <= buf.len
{
  var acc: u32 = 0
  for i in 0 .. n {
    acc = acc +% as_u32(buf.at(i))
  }
  return acc
}
"#;
    let mut nd_ir = elaborate_source("non_def", non_def_src);
    let (nd_lsrw, nd_total) = build_module_lsrw(&nd_ir, "ir_nd", "spec_nd");
    let nd_p = tmp.join("non_def.lsrw");
    std::fs::write(&nd_p, &nd_lsrw).unwrap();
    let nd_mask = run_lean_check(&lean_check, &nd_p, nd_total, None).unwrap();
    assert_eq!(nd_mask.approved_sites, nd_total, "non-defensive loop must certify 100%");
    apply_lean_mask_fail_closed(&mut nd_ir, &nd_mask).unwrap();

    // 3. Adversarial Witness Mutation Suite (8/8 Mandatory Rejections / Fail-Closed)!
    let base_src = r#"
pub fn helper_pos(in x: u32) -> u32
  facets: no_gc
  ensures: result <= 10
{
  if x <= 10 {
    return x
  }
  return 0
}
pub fn target_ok(in s: Slice[u8], in idx: u32) -> u8
  facets: no_gc
  requires: idx < s.len
{
  return s.at(idx)
}
"#;
    let base_ir = elaborate_source("mut_base", base_src);
    let (base_lsrw, base_sites) = build_module_lsrw(&base_ir, "ir_b", "spec_b");
    let base_p = tmp.join("base.lsrw");
    std::fs::write(&base_p, &base_lsrw).unwrap();
    let base_mask = run_lean_check(&lean_check, &base_p, base_sites, None).unwrap();
    assert_eq!(base_mask.approved_sites, 1, "baseline target_ok must approve site 0");

    // Mutation 1: Perturb a Farkas multiplier (`(fcg ((` -> `(fcg ((999 9) (` on target_ok's site) -> MUST NOT approve site 0!
    let mut1 = base_lsrw.replace("(fcg ((", "(fcg ((999 9) (");
    let p1 = tmp.join("mut1.lsrw");
    std::fs::write(&p1, &mut1).unwrap();
    let m1 = run_lean_check(&lean_check, &p1, base_sites, None).unwrap();
    assert!(m1.approved_sites < base_mask.approved_sites, "Mut 1 (perturbed mult) must fail closed");

    // Mutation 2: Invalid CG divisor (`) 1)` -> `) 0)`) -> MUST fail closed!
    let mut2 = base_lsrw.replace(") 1)", ") 0)");
    let p2 = tmp.join("mut2.lsrw");
    std::fs::write(&p2, &mut2).unwrap();
    let m2 = run_lean_check(&lean_check, &p2, base_sites, None).unwrap();
    assert_eq!(m2.approved_sites, 0, "Mut 2 (div=0) must reject all sites");

    // Mutation 3: Replace cutpoint 0's inequality list in `slab_scan` with an impossible `(le () -1)` ->
    // MUST revoke the ENTIRE function's mask (`cutpoints_ok = false`, `approved_sites = []`)!
    let slab_src = std::fs::read_to_string(root.join("examples/slab_scan.lsr")).unwrap();
    let slab_ir = elaborate_source("slab_mut", &slab_src);
    let (slab_lsrw, slab_sites) = build_module_lsrw(&slab_ir, "ir_sm", "spec_sm");
    let mut3 = slab_lsrw.replacen("(fw 0 ((", "(fw 0 ((2 ((le () -1))) (", 1);
    // Use clean syntactic injection: replace `((le ((0 -1)) -1)` with `((le () -1)`!
    let _ = mut3;
    let mut3 = slab_lsrw.replacen("(le ((0 -1)) -1)", "(le () -1)", 1);
    let p3 = tmp.join("mut3.lsrw");
    std::fs::write(&p3, &mut3).unwrap();
    let m3 = run_lean_check(&lean_check, &p3, slab_sites, None).unwrap();
    assert!(!m3.fn_masks[0].cutpoints_ok && m3.fn_masks[0].approved_sites.is_empty(),
        "Mut 3 (broken cutpoint invariant) MUST fail closed on ENTIRE function: {m3:?}");

    // Mutation 4: Forged unproved `unchecked = true` on OOB `s.at(idx)` without `requires:`!
    let oob_src = "pub fn bad_oob(in s: Slice[u8], in idx: u32) -> u8 { return s.at(idx) }\n";
    let mut oob_ir = elaborate_source("oob_mut", oob_src);
    // Forge `unchecked = true` BEFORE applying Lean mask!
    if let IrStmt::SliceLoad { unchecked, .. } = &mut oob_ir.functions[0].body[0] {
        *unchecked = true;
    }
    let (oob_lsrw, oob_sites) = build_module_lsrw(&oob_ir, "ir_o", "spec_o");
    let p4 = tmp.join("mut4.lsrw");
    std::fs::write(&p4, &oob_lsrw).unwrap();
    let m4 = run_lean_check(&lean_check, &p4, oob_sites, None).unwrap();
    assert_eq!(m4.approved_sites, 0, "Mut 4 (unproved OOB) must not be approved");
    apply_lean_mask_fail_closed(&mut oob_ir, &m4).unwrap();
    if let IrStmt::SliceLoad { unchecked, .. } = &oob_ir.functions[0].body[0] {
        assert!(!*unchecked, "Mut 4: apply_lean_mask_fail_closed MUST clear forged unchecked=true!");
    }

    // Mutation 5: Forged signed `WrapSub` (`INT_MAX -% (-1)`) without range proof!
    let wsub_src = r#"
pub fn bad_signed_wsub(in a: i32, in b: i32, in s: Slice[u8]) -> u8 {
  if b <= a {
    let d: i32 = a -% b
    if d < s.len {
      return s.at(d)
    }
  }
  return 0
}
"#;
    let wsub_ir = elaborate_source("wsub_mut", wsub_src);
    let (wsub_lsrw, wsub_sites) = build_module_lsrw(&wsub_ir, "ir_w", "spec_w");
    let p5 = tmp.join("mut5.lsrw");
    std::fs::write(&p5, &wsub_lsrw).unwrap();
    let m5 = run_lean_check(&lean_check, &p5, wsub_sites, None).unwrap();
    assert_eq!(m5.approved_sites, 0, "Mut 5 (signed WrapSub without lo/hi proof) must NOT approve OOB");

    // Mutation 6: Caller relying on an uncertified callee `ensures:`!
    let unc_ens_src = r#"
fn bad_callee(in x: u32) -> u32
  ensures: result < 2
{
  return x
}
pub fn caller_relying(in s: Slice[u8], in x: u32) -> u8
  requires: s.len >= 4
{
  let idx: u32 = bad_callee(x)
  return s.at(idx)
}
"#;
    let unc_ir = elaborate_source("unc_ens", unc_ens_src);
    let (unc_lsrw, unc_sites) = build_module_lsrw(&unc_ir, "ir_u", "spec_u");
    let p6 = tmp.join("mut6.lsrw");
    std::fs::write(&p6, &unc_lsrw).unwrap();
    let m6 = run_lean_check(&lean_check, &p6, unc_sites, None).unwrap();
    assert!(m6.fn_masks[0].certified_ens.is_empty(), "Mut 6: bad_callee ensures must NOT certify");
    assert_eq!(m6.fn_masks[1].approved_sites.len(), 1, "Mut 6: caller_relying may approve only empty callee req, NOT s.at(idx)!");

    // Mutation 7: Recursive SCC (self-recursive function) -> MUST fail closed (`cutpoints_ok = false`, 0 sites)!
    let rec_src = r#"
pub fn rec_fn(in s: Slice[u8], in n: u32) -> u8
  requires: n < s.len
{
  if n == 0 {
    return s.at(n)
  }
  return rec_fn(s: s, n: n -% 1)
}
"#;
    let rec_ir = elaborate_source("rec_mut", rec_src);
    let (rec_lsrw, rec_sites) = build_module_lsrw(&rec_ir, "ir_r", "spec_r");
    let p7 = tmp.join("mut7.lsrw");
    std::fs::write(&p7, &rec_lsrw).unwrap();
    let m7 = run_lean_check(&lean_check, &p7, rec_sites, None).unwrap();
    assert!(!m7.fn_masks[0].cutpoints_ok && m7.fn_masks[0].approved_sites.is_empty(),
        "Mut 7 (recursive SCC) MUST fail closed: {m7:?}");

    // Mutation 8: False `ensures:` clause -> MUST NOT appear in `certified_ens`!
    let fals_ens_src = r#"
pub fn false_ens(in x: u32) -> u32
  ensures: result <= 5
{
  return x
}
"#;
    let fe_ir = elaborate_source("fe_mut", fals_ens_src);
    let (fe_lsrw, fe_sites) = build_module_lsrw(&fe_ir, "ir_f", "spec_f");
    let p8 = tmp.join("mut8.lsrw");
    std::fs::write(&p8, &fe_lsrw).unwrap();
    let m8 = run_lean_check(&lean_check, &p8, fe_sites, None).unwrap();
    assert!(m8.fn_masks[0].certified_ens.is_empty(), "Mut 8 (false ensures) must NOT certify");

    // Mutation 9 (`LLP 0019.000 Stage 5.0d`): `continue` inside `ForCounted` violating loop
    // invariant `acc <= i` -> MUST NOT approve OOB `s.at(acc)`!
    let cont_for_src = r#"
pub fn bad_for_continue(in s: Slice[u8]) -> u8
  facets: fuel, no_gc
{
  var acc: u32 = 0
  for i in 0 .. s.len {
    invariant acc <= i
    if i == 0 {
      acc = acc +% 100
      continue
    }
    return s.at(acc)
  }
  return 0
}
"#;
    let cf_ir = elaborate_source("cf_mut", cont_for_src);
    let (cf_lsrw, cf_sites) = build_module_lsrw(&cf_ir, "ir_cf", "spec_cf");
    let p9 = tmp.join("mut9.lsrw");
    std::fs::write(&p9, &cf_lsrw).unwrap();
    let m9 = run_lean_check(&lean_check, &p9, cf_sites, None).unwrap();
    assert_eq!(m9.approved_sites, 0, "Mut 9 (continue-in-for violating invariant) must NOT approve OOB");

    // Mutation 10 (`LLP 0019.000 Stage 5.0d`): `ArenaPush` mutating `a.len` — stale pre-push
    // upper bound `a.len <= 0` MUST be havocked so a false post-push proof is rejected!
    let arena_push_src = r#"
pub fn arena_push_havoc(in x: u32) -> u32
  facets: no_gc
  ensures: result == 0
{
  var a: Arena[u32] = arena_new(4096)
  let _ok: bool = a.push(x)
  return a.len
}
"#;
    let ap_ir = elaborate_source("ap_mut", arena_push_src);
    let (ap_lsrw, ap_sites, table) =
        laser_verify::build_module_lsrw_with_diags(&ap_ir, "ir_ap", "spec_ap");
    let p10 = tmp.join("mut10.lsrw");
    std::fs::write(&p10, &ap_lsrw).unwrap();
    let m10 = run_lean_check(&lean_check, &p10, ap_sites, None).unwrap();
    // The nonnegative length still proves result >= 0. The stale upper
    // bound result <= 0 and therefore the equality must both fail.
    assert_eq!(m10.fn_masks[0].certified_ens, [1]);
    assert_eq!(
        table.clause_verdict(&m10, ap_ir.functions[0].id.0, 0),
        laser_verify::ClauseVerdict::Unproved,
        "Mut 10 (ArenaPush must havoc a.len!) must NOT certify a.len == 0"
    );

    // 4. Verify Sunfish `v5` post-verify `ir_hash` cold + warm Edge-2 replay!
    let sf_cache = laser_sunfish::SunfishCache::open_at(tmp.join("sf_v5"), 32 * 1024 * 1024).unwrap();
    let slab_src = std::fs::read_to_string(root.join("examples/slab_scan.lsr")).unwrap();
    let mut m_cold = elaborate_source("slab_v5", &slab_src);
    let (a_cold, mk_cold) = sf_cache
        .build_module_object_lean(&mut m_cold, &[], "-O3", false, &lean_check)
        .expect("Sunfish v5 cold Lean build failed");
    assert!(!a_cold.cache_hit);
    assert_eq!(mk_cold.approved_sites, mk_cold.total_sites);

    let mut m_warm = elaborate_source("slab_v5", &slab_src);
    let (a_warm, mk_warm) = sf_cache
        .build_module_object_lean(&mut m_warm, &[], "-O3", false, &lean_check)
        .expect("Sunfish v5 warm Lean replay failed");
    assert!(a_warm.cache_hit, "identical post-verify IR must hit Sunfish v5 CAS");
    assert_eq!(a_cold.ir_hash, a_warm.ir_hash);
    assert_eq!(a_cold.obj_hash, a_warm.obj_hash);
    assert_eq!(mk_warm.approved_sites, mk_warm.total_sites);

    // @ref LLP 0035.002#checked-strides — keep the trace and mask, but
    // replace the file at the immutable blob path with incorrect contents.
    let bytes = std::fs::read(&a_cold.obj_path).unwrap();
    std::fs::remove_file(&a_cold.obj_path).unwrap();
    std::fs::write(&a_cold.obj_path, b"truncated").unwrap();
    let rebuild = || {
        let mut module = elaborate_source("slab_v5", &slab_src);
        sf_cache.build_module_object_lean(&mut module, &[], "-O3", false, &lean_check).unwrap().0
    };
    let repaired = rebuild();
    assert!(!repaired.cache_hit);
    assert_eq!(std::fs::read(&repaired.obj_path).unwrap(), bytes);
    assert!(rebuild().cache_hit);
    let trace = std::fs::read_dir(tmp.join("sf_v5/traces")).unwrap().next().unwrap().unwrap().path();
    let line = std::fs::read_to_string(&trace).unwrap();
    let mut fields: Vec<_> = line.split(':').collect();
    fields[4] = "invalid";
    std::fs::write(trace, fields.join(":")).unwrap();
    assert!(!rebuild().cache_hit);
    assert!(rebuild().cache_hit);

    let _ = std::fs::remove_dir_all(&tmp);
}

// Keep comment boundaries. Lean accepts e.g. by/- note -/admit.
fn lean_code<'a>(line: &'a str, depth: &mut usize) -> Vec<&'a str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut chars = line.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        match (c, chars.peek().map(|&(_, ch)| ch)) {
            ('-', Some('-')) if *depth == 0 => {
                parts.push(&line[start..i]);
                return parts;
            }
            ('/', Some('-')) => {
                if *depth == 0 {
                    parts.push(&line[start..i]);
                }
                *depth += 1;
            }
            ('-', Some('/')) if *depth > 0 => {
                *depth -= 1;
                start = i + 2;
            }
            _ => continue,
        }
        chars.next();
    }
    if *depth == 0 {
        parts.push(&line[start..]);
    }
    parts
}

// EditProduct.lean defines the service predicate admits. Check the tactic
// as a separate word. Keep the conservative substring check for sorryAx.
fn contains_admit(parts: &[&str]) -> bool {
    parts.iter().any(|code| {
        code.split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '\'')
            .any(|word| word == "admit")
    })
}

#[test]
fn lean_audit_distinguishes_predicate_names_from_proof_holes() {
    let mut depth = 0;
    for line in [
        "def admits (ms : List Mode) : Prop := -- admit",
        "/- outer /- inner -/ admit",
        "admit -/ admits x",
    ] {
        assert!(!contains_admit(&lean_code(line, &mut depth)), "{line}");
    }
    assert_eq!(depth, 0);
    for line in [
        "admit",
        "by admit",
        "(by admit)",
        "admits x := by admit;",
        "· admit<;> done",
        "by/- note -/admit",
        "by admit/- note -/next",
    ] {
        assert!(contains_admit(&lean_code(line, &mut depth)), "{line}");
    }
}

#[test]
fn step_50_bigstep_soundness_verifiers_and_trace_replay_4th_arm() {
    let lean_check = find_lean_check_bin()
        .expect("laser-lean-check binary missing — run `cd lean/LaserCheck && lake build`");
    let root = repo_root();
    let lean_dir = root.join("lean/LaserCheck");
    let lean_lib = lean_dir.join(".lake/build/lib/lean");
    let bin_dir = lean_bin_dir();
    let tmp = std::env::temp_dir().join(format!("laser_step50_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);

    // 1. Verify EVERY `.lean` file in `lean/LaserCheck` is `<= 800` LOC and contains ZERO
    //    `sorry`, `admit`, `native_decide`, `@[extern`, `@[implemented_by`, `axiom`, `unsafe`!
    let mut lean_files = vec![lean_dir.join("Main.lean"), lean_dir.join("LaserCheck.lean")];
    for entry in std::fs::read_dir(lean_dir.join("LaserCheck")).unwrap() {
        let p = entry.unwrap().path();
        if p.extension().is_some_and(|e| e == "lean") {
            lean_files.push(p);
        }
    }
    for p in &lean_files {
        let text = std::fs::read_to_string(p).unwrap();
        let loc = text.lines().count();
        assert!(loc <= 800, "{} has {loc} LOC (exceeds 800-LOC Step 5.0 cap)", p.display());
        let mut comment_depth = 0;
        for (idx, line) in text.lines().enumerate() {
            let parts = lean_code(line, &mut comment_depth);
            assert!(
                !contains_admit(&parts),
                "forbidden token `admit` in {}:{}: {line}",
                p.display(),
                idx + 1
            );
            let stripped = parts.concat();
            for banned in ["sorry", "native_decide", "@[extern", "@[implemented_by", "axiom ", "unsafe "] {
                assert!(
                    !stripped.contains(banned),
                    "forbidden token `{banned}` in {}:{}: {line}",
                    p.display(),
                    idx + 1
                );
            }
        }
        assert_eq!(comment_depth, 0, "unclosed block comment in {}", p.display());
    }

    // @ref LLP 0034.004#single-pass-witness-reading — include the compiled reader's equality proof.
    // Both the checker and the parser rewrite may depend only on the standard three axioms.
    let axiom_file = tmp.join("AxiomAudit.lean");
    std::fs::write(
        &axiom_file,
        concat!(
            "import LaserCheck.ModuleSoundness\nimport LaserCheck.Parser\n",
            "#print axioms LaserCheck.checkModuleMask_bigstep_sound\n",
            "#print axioms LaserCheck.checkModuleMask_fail_closed\n",
            "#print axioms LaserCheck.parseSExp_eq_scan\n",
        ),
    )
    .unwrap();
    let aout = Command::new(bin_dir.join("lean"))
        .arg(&axiom_file)
        .env("LEAN_PATH", &lean_lib)
        .output()
        .expect("run lean axiom audit");
    assert!(aout.status.success(), "axiom audit failed: {}", String::from_utf8_lossy(&aout.stderr));
    let astdout = String::from_utf8_lossy(&aout.stdout);
    for name in ["checkModuleMask_bigstep_sound", "parseSExp_eq_scan"] {
        let expected = format!("'LaserCheck.{name}' depends on axioms: [propext, Classical.choice, Quot.sound]");
        assert!(astdout.lines().any(|line| line == expected), "unexpected axioms on {name}:\n{astdout}");
    }
    assert!(
        !astdout.contains("sorryAx") && !astdout.contains("ofReduceBool"),
        "forbidden axiom detected:\n{astdout}"
    );

    // 3. Independent external kernel verification: `leanchecker`, `leanchecker-paranoid`, AND `leanexport` + `nanoda_bin`!
    let path_with_lean = format!(
        "{}:{}",
        bin_dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    for checker_name in ["leanchecker", "leanchecker-paranoid"] {
        let out = Command::new(bin_dir.join(checker_name))
            .arg("LaserCheck.ModuleSoundness")
            .env("LEAN_PATH", &lean_lib)
            .env("PATH", &path_with_lean)
            .output()
            .unwrap_or_else(|e| panic!("failed to run {checker_name}: {e}"));
        assert!(
            out.status.success(),
            "{checker_name} FAILED:\n{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let ndjson_path = tmp.join("bigstep_export.ndjson");
    let exp_out = Command::new(bin_dir.join("leanexport"))
        .args(["LaserCheck.ModuleSoundness", "--", "LaserCheck.checkModuleMask_bigstep_sound"])
        .env("LEAN_PATH", &lean_lib)
        .env("PATH", &path_with_lean)
        .output()
        .expect("run leanexport");
    assert!(exp_out.status.success(), "leanexport failed: {}", String::from_utf8_lossy(&exp_out.stderr));
    std::fs::write(&ndjson_path, &exp_out.stdout).unwrap();
    let nanoda_cfg = tmp.join("nanoda_cfg.json");
    std::fs::write(
        &nanoda_cfg,
        format!(
            "{{\"export_file_path\":\"{}\",\"use_stdin\":false,\"permitted_axioms\":[\"propext\",\"Classical.choice\",\"Quot.sound\"],\"unpermitted_axiom_hard_error\":true,\"nat_extension\":true,\"string_extension\":true,\"print_success_message\":true}}\n",
            ndjson_path.display()
        ),
    )
    .unwrap();
    let nan_out = Command::new(bin_dir.join("nanoda_bin"))
        .arg(&nanoda_cfg)
        .output()
        .expect("run nanoda_bin");
    let nan_stdout = String::from_utf8_lossy(&nan_out.stdout);
    assert!(
        nan_out.status.success() && nan_stdout.contains("with no typechecker errors"),
        "nanoda_bin FAILED:\n{nan_stdout}\n{}",
        String::from_utf8_lossy(&nan_out.stderr)
    );

    // 4. Pilot Trace-Replay 4th Differential Arm (`--eval-trace`) across `SliceLoad` + `SwitchInt` +
    //    `Call`/`inout` + `ForCounted`/`continue` + `ArenaPush` + shift-mask parity!
    let trace_prog_src = r#"
fn bump_inout(inout x: u32, in delta: u32) -> u32
  facets: no_gc
{
  x = x +% delta
  return x
}

pub fn trace_suite(in buf: Slice[u8], in tag: u32) -> u32
  facets: fuel, no_gc
{
  var acc: u32 = 0
  for i in 0 .. buf.len {
    let b: u8 = buf.at(i)
    if (b & 1) == 1 {
      continue
    }
    let r: u32 = bump_inout(x: acc, delta: as_u32(b))
    acc = r
  }
  match tag {
    0 => { acc = acc +% (tag << 33) }
    1 | 2 => { acc = acc +% 7 }
    _ => { acc = acc +% (acc >> 35) }
  }
  var a: Arena[u32] = arena_new(1024)
  let _ok: bool = a.push(acc)
  return acc +% a.len
}
"#;
    let trace_ir = elaborate_source("trace_suite", trace_prog_src);
    assert!(!trace_ir.has_errors(), "{:?}", trace_ir.diagnostics);
    let (trace_lsrw, _) = build_module_lsrw(&trace_ir, "ir_tr", "spec_tr");
    let trace_lsrw_path = tmp.join("trace_suite.lsrw");
    std::fs::write(&trace_lsrw_path, &trace_lsrw).unwrap();

    for (case_idx, (bytes, tag)) in [
        (vec![2u8, 3, 4, 6, 7, 8], 0u32),
        (vec![10u8, 20, 30], 2u32),
        (vec![1u8, 3, 5, 16], 9u32),
    ]
    .into_iter()
    .enumerate()
    {
        let mut pilot = PilotState::new(&trace_ir, 100_000);
        let blen = bytes.len();
        let (p_out, trace_str) =
            pilot.eval_fn_with_trace("trace_suite", &mut [Val::Bytes(bytes), Val::Int(tag as i128)]);
        let trace_file = tmp.join(format!("trace_{case_idx}.txt"));
        std::fs::write(&trace_file, &trace_str).unwrap();
        let lean_out = Command::new(&lean_check)
            .args([
                trace_lsrw_path.to_str().unwrap(),
                "--eval-trace",
                trace_file.to_str().unwrap(),
                "1",
                &blen.to_string(),
                &tag.to_string(),
            ])
            .output()
            .expect("run laser-lean-check --eval-trace");
        assert!(lean_out.status.success(), "{}", String::from_utf8_lossy(&lean_out.stderr));
        let lstr = String::from_utf8_lossy(&lean_out.stdout).trim().to_string();
        match p_out {
            ExecOutcome::Return(Val::Int(v)) => {
                assert_eq!(lstr, format!("OK {v}"), "Pilot vs Lean --eval-trace mismatch on case {case_idx}!\ntrace:\n{trace_str}\nlsrw:\n{trace_lsrw}");
            }
            other => panic!("unexpected Pilot outcome on trace case {case_idx}: {other:?}"),
        }
    }

    // Also run Pilot trace-replay on real `examples/slab_scan.lsr` (`sum_prefix` + `filter_messages`)
    // AND `std/sha256.lsr` (`sha256_init_state` / `sha256_compress` / `rotr32`)!
    let slab_src = std::fs::read_to_string(root.join("examples/slab_scan.lsr")).unwrap();
    let slab_ir = elaborate_source("slab_trace", &slab_src);
    let (slab_lsrw, _) = build_module_lsrw(&slab_ir, "ir_st", "spec_st");
    let slab_lsrw_path = tmp.join("slab_trace.lsrw");
    std::fs::write(&slab_lsrw_path, &slab_lsrw).unwrap();
    let mut pilot = PilotState::new(&slab_ir, 100_000);
    let (p_out, trace_str) = pilot.eval_fn_with_trace("sum_prefix", &mut [Val::Int(10)]);
    let slab_trace_file = tmp.join("slab_sum_prefix.trace");
    std::fs::write(&slab_trace_file, &trace_str).unwrap();
    let sum_fid = slab_ir.functions.iter().find(|f| f.name == "sum_prefix").unwrap().id.0;
    let lean_out = Command::new(&lean_check)
        .args([
            slab_lsrw_path.to_str().unwrap(),
            "--eval-trace",
            slab_trace_file.to_str().unwrap(),
            &sum_fid.to_string(),
            "10",
        ])
        .output()
        .expect("run --eval-trace on slab_scan.sum_prefix");
    assert!(lean_out.status.success());
    let lstr = String::from_utf8_lossy(&lean_out.stdout).trim().to_string();
    assert_eq!(p_out, ExecOutcome::Return(Val::Int(45)));
    assert_eq!(lstr, "OK 45", "slab_scan.sum_prefix Lean trace replay mismatch! trace={trace_str}");

    // Real `std/sha256.lsr` bitwise + shift-mask + `ForCounted` + `SliceLoad` trace-replay!
    let sha_src = std::fs::read_to_string(root.join("std/sha256.lsr")).unwrap();
    let sha_ir = elaborate_source("sha256_trace", &sha_src);
    let (sha_lsrw, _) = build_module_lsrw(&sha_ir, "ir_sha", "spec_sha");
    let sha_lsrw_path = tmp.join("sha256_trace.lsrw");
    std::fs::write(&sha_lsrw_path, &sha_lsrw).unwrap();
    let mut sha_pilot = PilotState::new(&sha_ir, 1_000_000);
    let (sha_p_out, sha_trace) =
        sha_pilot.eval_fn_with_trace("rotr32", &mut [Val::Int(0x1234_5678), Val::Int(7)]);
    let sha_trace_file = tmp.join("sha_rotr32.trace");
    std::fs::write(&sha_trace_file, &sha_trace).unwrap();
    let rotr_fid = sha_ir.functions.iter().find(|f| f.name == "rotr32").unwrap().id.0;
    let sha_lean_out = Command::new(&lean_check)
        .args([
            sha_lsrw_path.to_str().unwrap(),
            "--eval-trace",
            sha_trace_file.to_str().unwrap(),
            &rotr_fid.to_string(),
            &0x1234_5678u32.to_string(),
            "7",
        ])
        .output()
        .expect("run --eval-trace on sha256.rotr32");
    assert!(sha_lean_out.status.success());
    let sha_lstr = String::from_utf8_lossy(&sha_lean_out.stdout).trim().to_string();
    let expected_rotr = 0x1234_5678u32.rotate_right(7) as i128;
    assert_eq!(sha_p_out, ExecOutcome::Return(Val::Int(expected_rotr)));
    assert_eq!(sha_lstr, format!("OK {expected_rotr}"));

    let _ = std::fs::remove_dir_all(&tmp);
}
