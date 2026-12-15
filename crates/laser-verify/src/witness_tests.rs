// @ref LLP 0028.000#summary — Step 11.0 cut-candidate pruning + Step 13.0 projected cutpoint &
// `Checker.lean` `exprValueFitsTy` symmetry unit tests (split from `witness.rs` for 1,500-LOC cap).
use super::*;

#[test]
fn step_110_cut_candidates_prune_box_implied_and_preserve_tightening_and_overflow_safety() {
    let extract = |oct: &ClosedOctagon| FnWitnessBuilder::extract_cut_invs_prefix(oct, oct.vars());

    // 1. Independent box: diff_upper(0,1)=6 == 7-1 and sum_upper(0,1)=12 == 7+5 -> pruned!
    let mut oct = ClosedOctagon::top(3);
    oct.add_range(0, -2, 7);
    oct.add_range(1, 1, 5);
    assert_eq!(oct.diff_upper(0, 1), Some(6));
    assert_eq!(oct.sum_upper(0, 1), Some(12));
    let independent = extract(&oct);
    assert_eq!(independent.len(), 4);
    assert!(independent.iter().all(|ineq| ineq.coeffs.len() == 1));

    // 2. Tightening relations MUST be kept; prefix projection drops var 2!
    oct.add_diff(0, 1, 4);
    oct.add_sum_upper(0, 1, 11);
    oct.add_diff(1, 2, 3);
    let linked = extract(&oct);
    let projected = FnWitnessBuilder::extract_cut_invs_prefix(&oct, 2);
    assert!(projected.contains(&LinIneq::from_terms([(0, 1), (1, -1)], 4)));
    assert!(projected.iter().all(|inv| !inv.coeffs.contains_key(&2)));
    for inv in [
        LinIneq::from_terms([(0, 1), (1, -1)], 4),
        LinIneq::from_terms([(0, 1), (1, 1)], 11),
        LinIneq::from_terms([(1, 1), (2, -1)], 3),
    ] {
        assert!(linked.contains(&inv), "missing tightening invariant {inv:?}");
    }

    // 3. Unbounded pair + derived bound
    let mut unbounded = ClosedOctagon::top(2);
    unbounded.add_diff(1, 0, -3);
    unbounded.add_sum_upper(0, 1, 9);
    assert_eq!(extract(&unbounded).len(), 3);

    // 4. Bottom octagon
    let bottom = extract(&ClosedOctagon::bottom(2));
    assert_eq!(bottom, [LinIneq::from_terms([], -1)]);

    // 5. Extreme i128 bounds near clamp (checked_sub / checked_add overflow safety):
    let mut hi_oct = ClosedOctagon::top(2);
    hi_oct.add_range(0, 0, 100_000_000_000_000_000_000_000_000_000i128);
    hi_oct.add_range(
        1,
        -100_000_000_000_000_000_000_000_000_000i128,
        100_000_000_000_000_000_000_000_000_000i128,
    );
    hi_oct.add_diff(0, 1, 0);
    let hi_invs = extract(&hi_oct);
    assert!(
        hi_invs.contains(&LinIneq::from_terms([(0, 1), (1, -1)], 0)),
        "x - y <= 0 must be retained when box bounds are huge!"
    );
}

#[test]
fn step_130_projection_succeeds_on_index_only_joins_and_retries_cleanly_on_non_index_expr_fits() {
    // Function 1: non-index locals (`tag`, `aux`) across an `if` join -> projects with 0 retries!
    // Function 2: non-index unsigned `div` / `rem` & signed `neg` AFTER an `if` join -> Lean needs
    //             `exprValueFitsTy` on the non-index operands -> MUST retry cleanly and pass Lean 100%!
    // Function 3: non-index `flag_v` assigned into an index var `idx` AFTER an `if` join
    //             (`linearizeForAssign`!) -> MUST retry cleanly and pass Lean 100%!
    let src = r#"
pub fn proj_clean(in bytes: Slice[u8], in flag: bool) -> u32
  facets: no_gc
  certify: no_alloc, bounds_eliminated, no_trap
{
  var tag: u32 = 0
  var aux: u32 = 1
  if flag {
    tag = 7
    aux = 9
  } else {
    tag = 3
    aux = 5
  }
  if bytes.len >= 2 {
    return as_u32(bytes.at(1)) +% tag +% aux
  }
  return tag +% aux
}

pub fn retry_div_rem_neg(in bytes: Slice[u8], in a: u32, in b: u32, in s: i32, in flag: bool) -> u32
  facets: no_gc
  certify: no_alloc, bounds_eliminated, no_trap
{
  var d: u32 = 1
  var k: i32 = 0
  if flag {
    if b >= 1 {
      d = b
    }
    if s >= 0 {
      k = s
    }
  }
  let q: u32 = a / d
  let r: u32 = a % d
  let neg_k: i32 = -k
  if bytes.len >= 1 {
    return as_u32(bytes.at(0)) +% q +% r +% as_u32(neg_k)
  }
  return q +% r
}

pub fn retry_non_index_assign(in bytes: Slice[u8], in flag: bool) -> u32
  facets: no_gc
  certify: no_alloc, bounds_eliminated, no_trap
{
  var pos: u32 = 0
  if flag {
    pos = 1
  } else {
    pos = 0
  }
  let idx: u32 = pos
  if bytes.len >= 4 {
    return as_u32(bytes.at(idx))
  }
  return 0
}
"#;
    let mut m = laser_ir::elaborate_source("proj_test", src);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let rep = crate::verify_module(&mut m);
    assert!(rep.repair_queue.is_empty(), "{:?}", rep.repair_queue);
    let (lsrw, total_sites, diags) = build_module_lsrw_with_diags(&m, "p_ir", "p_spec");
    assert!(
        diags.projected >= 2,
        "expected >= 2 functions attempted with projection, got {diags:?}"
    );
    assert!(
        diags.retries >= 1,
        "expected retry_div_rem_neg / retry_non_index_assign to trigger >= 1 retry, got {diags:?}"
    );
    if let Some(lean_bin) = crate::find_lean_check_bin() {
        let dir = std::env::temp_dir().join(format!("laser-proj-130-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let lsrw_path = dir.join("proj.lsrw");
        std::fs::write(&lsrw_path, &lsrw).unwrap();
        let mask = crate::run_lean_check(&lean_bin, &lsrw_path, total_sites, None)
            .expect("lean check proj_test");
        assert_eq!(
            mask.approved_sites, mask.total_sites,
            "projected + retried functions must pass 100% Lean: {mask:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn step_130_measure_projected_retries_and_lsrw_bytes_across_production_targets() {
    use std::path::Path;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    let std_dir = root.join("std");
    let cases = [
        ("A1", "targets/target_a1_seam/laser/ibsl_v1.lsr"),
        ("A2", "targets/target_a2_ibc/laser/ibc_upvals.lsr"),
        ("A4", "targets/target_a4_vm_simd/laser/vm_simd.lsr"),
        ("B", "targets/target_b_edge_router/laser/conn_machine.lsr"),
    ];
    for (tag, rel) in cases {
        let mut prog =
            laser_ir::load_program_from_disk_with_std(&root.join(rel), Some(&std_dir)).unwrap();
        let mut tot_bytes = 0usize;
        let mut tot_proj = 0usize;
        let mut tot_retry = 0usize;
        for m in &mut prog.modules {
            crate::verify_module(m);
            let (lsrw, _, d) = build_module_lsrw_with_diags(m, "ir", "sp");
            eprintln!(
                "  [{tag} {:16}] lsrw={:7} B | projected={:2} | retries={:2}",
                m.name,
                lsrw.len(),
                d.projected,
                d.retries
            );
            tot_bytes += lsrw.len();
            tot_proj += d.projected;
            tot_retry += d.retries;
        }
        eprintln!(
            "  [{tag} TOTAL           ] lsrw={:7} B | projected={:2} | retries={:2}",
            tot_bytes, tot_proj, tot_retry
        );
    }
}

// @ref LLP 0032.000#1-summary — Step 17.1 D1/D2 regression suite:
// 1. Positive unsigned zero comparison (`x == 0`, `0 == x`, `x != 0`, `s.len == 0`) unlocks `>= 1` in Lean;
// 2. Negative control: signed `i32` `x == 0` / `0 == x` MUST retain `(eq ...)` in witness (NEVER `(le ...)`!)
//    and MUST NOT prove `x >= 1` after `if x == 0 { return 0 }`!
// 3. Negative control: `a - b == 0` and `as_u32(s) == 0` MUST retain `(eq ...)` (non-local expressions untouched!).
// 4. 3-var loop invariant crossing an `if`-with-`return` (`examples/http_head.lsr` unchanged!) passes 100% Lean
//    with ZERO dropped-invariant `diag_notes` across ALL `examples/*.lsr` and `std/*.lsr`!
#[test]
fn step_171_unsigned_zero_cmp_guards_signed_neg_controls_and_100pct_lean_examples_std() {
    use std::path::Path;

    let src = r#"
pub fn pos_u32_zero(in buf: Slice[u8], in i: u32) -> u8
  facets: no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: i < buf.len
{
  if i == 0 {
    return 0
  }
  return buf.at(i - 1)
}

pub fn pos_zero_lhs_and_ne(in buf: Slice[u8], in n: u32) -> u8
  facets: no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: n <= buf.len
{
  if 0 == n {
    return 0
  }
  if buf.len != 0 {
    return buf.at(n - 1)
  }
  return 0
}

pub fn neg_signed_i32_eq_zero(in buf: Slice[u8], in x: i32) -> u8
  facets: no_gc
  requires: (x <= 10) && (buf.len >= 16)
{
  if x == 0 {
    return 0
  }
  // Signed `x` may still be `-1`! Witness MUST emit `(eq ...)` and Lean MUST reject `x >= 1`!
  return buf.at(x - 1)
}

pub fn neg_signed_zero_lhs(in buf: Slice[u8], in x: i32) -> u8
  facets: no_gc
  requires: (x <= 10) && (buf.len >= 16)
{
  if 0 == x {
    return 0
  }
  return buf.at(x - 1)
}
"#;
    let mut m = laser_ir::elaborate_source("step171_zero_cmp", src);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    crate::verify_module(&mut m);
    let (lsrw, total_sites, _diags) = build_module_lsrw_with_diags(&m, "z_ir", "z_sp");

    // Verify signed functions kept `(eq ...)` and did NOT rewrite to `(le ...)`!
    let neg_fn2_start = lsrw.find("(fn \"neg_signed_i32_eq_zero\"").expect("fn 2 in lsrw");
    let neg_fn3_start = lsrw.find("(fn \"neg_signed_zero_lhs\"").expect("fn 3 in lsrw");
    let neg_fn2_chunk = &lsrw[neg_fn2_start..neg_fn3_start];
    let neg_fn3_chunk = &lsrw[neg_fn3_start..];
    assert!(
        neg_fn2_chunk.contains("(eq (var ") && !neg_fn2_chunk.contains("(le (var 1 i32) (lit 0 i32))"),
        "signed `x == 0` MUST keep `(eq ...)` in CheckIr witness:\n{neg_fn2_chunk}"
    );
    assert!(
        neg_fn3_chunk.contains("(eq (lit 0 i32)") && !neg_fn3_chunk.contains("(le (var 1 i32) (lit 0 i32))"),
        "signed `0 == x` MUST keep `(eq ...)` in CheckIr witness:\n{neg_fn3_chunk}"
    );

    if let Some(lean_bin) = crate::find_lean_check_bin() {
        let dir = std::env::temp_dir().join(format!("laser-step171-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let lsrw_path = dir.join("zero_cmp.lsrw");
        std::fs::write(&lsrw_path, &lsrw).unwrap();
        let mask = crate::run_lean_check(&lean_bin, &lsrw_path, total_sites, None)
            .expect("lean check step171_zero_cmp");
        // fn 0 (2 sites) and fn 1 (2 sites) MUST be 100% approved; fn 2 & fn 3 MUST NOT approve `x - 1`!
        assert_eq!(mask.fn_masks[0].approved_sites.len(), 2, "fn 0 must approve both sites: {mask:?}");
        assert_eq!(mask.fn_masks[1].approved_sites.len(), 2, "fn 1 must approve both sites: {mask:?}");
        assert!(
            mask.fn_masks[2].approved_sites.is_empty(),
            "signed fn 2 MUST NOT approve unchecked `buf.at(x - 1)` when x could be -1: {mask:?}"
        );
        assert!(
            mask.fn_masks[3].approved_sites.is_empty(),
            "signed fn 3 MUST NOT approve unchecked `buf.at(x - 1)` when x could be -1: {mask:?}"
        );

        // Verify 100.0% Lean certification + ZERO dropped-invariant diag_notes across ALL examples & std!
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
        for rel in [
            "examples/http_head.lsr",
            "examples/slab_scan.lsr",
            "std/fmt_bytes.lsr",
            "std/sha256.lsr",
            "std/utf8.lsr",
        ] {
            let src_text = std::fs::read_to_string(root.join(rel)).unwrap();
            let stem = Path::new(rel).file_stem().unwrap().to_str().unwrap();
            let mut em = laser_ir::elaborate_source(stem, &src_text);
            assert!(!em.has_errors(), "{rel}: {:?}", em.diagnostics);
            let rep = crate::verify_module(&mut em);
            assert!(rep.certify_ok && rep.repair_queue.is_empty(), "{rel}: {rep:?}");
            let (ew, esites, ediags) = build_module_lsrw_with_diags(&em, "ex_ir", "ex_sp");
            assert!(
                ediags.fn_notes.is_empty(),
                "{rel} must have ZERO dropped-invariant Lean notes, got: {:?}",
                ediags.fn_notes
            );
            let ep = dir.join(format!("{stem}.lsrw"));
            std::fs::write(&ep, &ew).unwrap();
            let emask = crate::run_lean_check(&lean_bin, &ep, esites, None)
                .unwrap_or_else(|e| panic!("lean check {rel} failed: {e}"));
            assert_eq!(
                emask.approved_sites, emask.total_sites,
                "{rel} must be 100% Lean-certified: {emask:?}"
            );
            assert!(
                emask.fn_masks.iter().all(|fm| fm.cutpoints_ok),
                "{rel} must have cutpoints_ok=true on every fn: {emask:?}"
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
