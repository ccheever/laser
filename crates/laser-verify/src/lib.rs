//! Laser v2 Tier-1 verifier crate: type-safe Integer Tight-Closed Octagons, Farkas
//! certificate prover, priority-ordered `RepairPacket`, and `--spec-lock` / vacuity audit.
//!
//! @ref LLP 0011.000#5-verification-engine-spec-verify_t0-verify_t1-verify_t2--anti-reward-hacking — verify crate

mod call_bounds;
pub mod cert_extract;
mod capacity;
mod extent;
mod substitution;
mod checked_module;
pub use checked_module::{BoundModule, CheckedModule, ContractFrame, ReturnProof};
pub mod contracts;
pub mod domain_ops;
pub mod farkas;
pub mod lean_diag;
pub mod lean_mask;
pub mod octagon;
mod proof_order;
mod record_args;
pub mod spec_audit;
mod stride;
mod verify_expr;
mod flow;
pub mod verify_t1;
pub mod witness;
mod witness_ctrl;
mod witness_expr;
mod witness_stmt;

pub use cert_extract::{extract_proof_cert, ProofCert};
pub use contracts::{
    evaluate_post_mask_certify, evaluate_post_mask_certify_strict, scan_fn_effects_exhaustive,
    ClauseVerdict, IrEffectSummary,
};
pub use farkas::{prove_farkas, verify_farkas_cert, FarkasCert, LinIneq};
pub use lean_diag::{
    reconcile_lean_residuals, LeanFnNote, LeanRejectReason, LeanResidualDiag, LeanSiteRecord,
    WitnessDiagTable,
};
pub use lean_mask::{
    apply_lean_mask_fail_closed, find_lean_check_bin, run_lean_check, LeanCheckMask, LeanFnMask,
};
pub use octagon::{ClosedOctagon, UnclosedOctagon};
pub use spec_audit::{audit_spec_vacuity, compute_spec_lock, stable_hex_hash};
pub use verify_t1::{
    verify_module, FailurePriority, FnVerifyReport, ResidualObligation, VerifyReport,
};
pub use witness::{
    build_module_lsrw, build_module_lsrw_with_diags, build_module_trace_schedules, FnTraceSchedule,
};

#[cfg(test)]
mod tests {
    use super::*;
    use laser_ir::elaborate_source;

    #[test]
    fn borrowed_growth_survives_calls_and_lean_masking() {
        let src = r#"fn append(inout data: Arena[u32], in value: u32) -> bool
  facets: no_gc
{
  let ok: bool = data.push(value)
  return ok
}
pub fn wrapper(inout data: Arena[u32], in value: u32) -> bool
  facets: no_gc
  certify: no_alloc
{
  let ok: bool = append(inout data: data, value: value)
  return ok
}
"#;
        for (body, allowed) in [(src.to_owned(), false), (src.replace("data.push(value)", "true"), true)] {
            let mut m = elaborate_source("growth", &body);
            assert!(!m.has_errors(), "{:?}", m.diagnostics);
            let rep = verify_module(&mut m);
            assert!(rep.repair_queue.is_empty());
            assert!(rep.functions[0].certify_ok); // Private helper makes no claim.
            assert_eq!(rep.functions[0].certified_no_alloc, allowed);
            assert_eq!(rep.functions[1].certify_ok, allowed);
            assert_eq!(rep.certify_ok, allowed);
            let mask = LeanCheckMask {
                total_sites: build_module_lsrw(&m, "ir", "spec").1,
                approved_sites: 0,
                fn_masks: m.functions.iter().map(|f| LeanFnMask {
                    fn_id: f.id.0,
                    cutpoints_ok: true,
                    approved_sites: vec![],
                    certified_ens: vec![],
                }).collect(),
            };
            apply_lean_mask_fail_closed(&mut m, &mask).unwrap();
            assert_eq!(evaluate_post_mask_certify(&m, &mask), allowed);
        }
    }

    #[test]
    fn proves_zero_interior_checks_on_slab_scan() {
        let src = r#"slab MessageRow {
  id: u64
  channel_id: u32
  score: f64
}

pub fn filter_messages(
  in slab: SlabView[MessageRow],
  in channel: u32,
  in min_score: f64,
  out out_ids: Slice[u64],
) -> u32
  facets: fuel, no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: out_ids.len >= slab.len
  ensures: result <= slab.len
{
  var count: u32 = 0
  for i in 0 .. slab.len {
    invariant count <= i
    let row = slab.at(i)
    if (row.channel_id == channel) && (row.score >= min_score) {
      out_ids.set(count, row.id)
      count += 1
    }
  }
  return count
}
"#;
        let mut m = elaborate_source("slab_scan", src);
        assert!(!m.has_errors(), "diags: {:?}", m.diagnostics);
        let rep = verify_module(&mut m);
        let f = &rep.functions[0];
        assert!(
            f.residuals.is_empty(),
            "expected 0 residuals on filter_messages, got: {:?}",
            f.residuals
        );
        assert_eq!(f.checks_deleted, f.checks_total);
        assert!(f.checks_total >= 3, "expected >=3 checks deleted (slab.at, out_ids.set, count += 1)");
        assert!(f.certified_bounds_eliminated && f.certified_no_trap);
    }

    #[test]
    fn catches_vacuous_requires_and_locks_header_hash() {
        let vacuous = r#"fn impossible(in n: u32) -> u32
  requires: (n > 10) && (n < 5)
{
  return n
}
"#;
        let m = elaborate_source("vac", vacuous);
        let vdiags = audit_spec_vacuity(&m);
        assert_eq!(vdiags.len(), 1);
        assert_eq!(vdiags[0].code, "LSR4002");

        let v1 = "fn f(in x: u32) -> u32\n  requires: x <= 10\n{\n  return x\n}\n";
        let v2 = "fn f(in x: u32) -> u32\n  requires: x <= 10\n{\n  let y = x +% 0\n  return y\n}\n";
        let v3 = "fn f(in x: u32) -> u32\n  requires: x <= 5\n{\n  return x\n}\n";
        let l1 = compute_spec_lock(&elaborate_source("m", v1));
        let l2 = compute_spec_lock(&elaborate_source("m", v2));
        let l3 = compute_spec_lock(&elaborate_source("m", v3));
        assert_eq!(l1["f"], l2["f"], "body edit must NOT change spec-lock hash");
        assert_ne!(l1["f"], l3["f"], "spec edit MUST change spec-lock hash");
    }

    #[test]
    fn arena_len_positive_and_negative_soundness_regressions() {
        // Positive Pattern A: `in Arena[u8]` param + negated-`||` guard (`LLP 0015.001 §1`).
        let pat_a = r#"sum E { Bad }
pub fn read_two(in arr: Arena[u8], in a: u32, in b: u32) -> u32
  facets: no_gc, fail[E]
{
  if (a >= arr.len) || (b >= arr.len) {
    fail E.Bad
  }
  let x: u32 = as_u32(arr.get(a))
  let y: u32 = as_u32(arr.get(b))
  return x +% y
}
"#;
        let mut ma = elaborate_source("pat_a", pat_a);
        assert!(!ma.has_errors(), "{:?}", ma.diagnostics);
        let ra = verify_module(&mut ma);
        assert!(ra.repair_queue.is_empty(), "Pattern A failed: {:?}", ra.repair_queue);
        assert_eq!(ra.functions[0].checks_deleted, 2);

        // Positive Pattern B: earlier loop pushes into `jumps`, second loop reads `jumps.get(ji)`
        // without mutating `jumps` (`while ji < jumps.len`).
        let pat_b = r#"sum E { Oom }
pub fn scan_jumps(in n: u32) -> u32
  facets: fuel, no_gc, fail[E]
{
  var jumps: Arena[u32] = arena_new(4096)
  var i: u32 = 0
  while i < n {
    let ok: bool = jumps.push(i)
    if !ok { fail E.Oom }
    i = i +% 1
  }
  var acc: u32 = 0
  var ji: u32 = 0
  while ji < jumps.len {
    let v: u32 = jumps.get(ji)
    acc = acc +% v
    ji = ji +% 1
  }
  return acc
}
"#;
        let mut mb = elaborate_source("pat_b", pat_b);
        assert!(!mb.has_errors(), "{:?}", mb.diagnostics);
        let rb = verify_module(&mut mb);
        assert!(rb.repair_queue.is_empty(), "Pattern B failed: {:?}", rb.repair_queue);

        // Positive Pattern C: mutating loop followed by `if tgt >= arr.len { fail ... }; arr.get(tgt)`.
        let pat_c = r#"sum E { Oom, Bad }
pub fn lookup_after_fill(in n: u32, in tgt: u32) -> u32
  facets: fuel, no_gc, fail[E]
{
  var arr: Arena[u32] = arena_new(4096)
  var i: u32 = 0
  while i < n {
    let ok: bool = arr.push(i)
    if !ok { fail E.Oom }
    i = i +% 1
  }
  if tgt >= arr.len {
    fail E.Bad
  }
  return arr.get(tgt)
}
"#;
        let mut mc = elaborate_source("pat_c", pat_c);
        assert!(!mc.has_errors(), "{:?}", mc.diagnostics);
        let rc = verify_module(&mut mc);
        assert!(rc.repair_queue.is_empty(), "Pattern C failed: {:?}", rc.repair_queue);

        // Negative Regression 1 (Astra Pass 2 #2): off-by-one guard `idx > arr.len` MUST NOT delete!
        let neg_off_by_one = r#"sum E { Bad }
pub fn bad_guard(in arr: Arena[u8], in idx: u32) -> u8
  facets: no_gc, fail[E]
{
  if idx > arr.len {
    fail E.Bad
  }
  return arr.get(idx)
}
"#;
        let mut mn1 = elaborate_source("neg1", neg_off_by_one);
        let rn1 = verify_module(&mut mn1);
        assert_eq!(rn1.functions[0].checks_deleted, 0, "off-by-one guard MUST NOT delete check!");
        assert_eq!(rn1.repair_queue.len(), 1);

        // Negative Regression 2 (Astra Pass 2 #2 / Fable Pass 2 #3): mutating container via `inout`
        // call MUST havoc `arr.len` so prior bound `idx < arr.len` does NOT falsely survive!
        let neg_havoc = r#"sum E { Bad }
fn shrink_helper(inout arr: Arena[u8]) -> u32 {
  return 0
}
pub fn bad_after_inout_mut(in idx: u32) -> u8
  facets: fuel, no_gc, fail[E]
{
  var arr: Arena[u8] = arena_new(4096)
  let _ok: bool = arr.push(1)
  if idx >= arr.len {
    fail E.Bad
  }
  let _r: u32 = shrink_helper(inout arr)
  return arr.get(idx)
}
"#;
        let mut mn2 = elaborate_source("neg2", neg_havoc);
        let rn2 = verify_module(&mut mn2);
        assert_eq!(rn2.functions[0].checks_deleted, 0, "inout call MUST havoc arr.len!");
        assert_eq!(rn2.repair_queue.len(), 1);
    }

    #[test]
    fn certify_obligations_distinguish_bounds_eliminated_from_no_trap_and_callee_traps() {
        let src = r#"fn may_div_zero(in s: Slice[u8], in a: u32, in b: u32) -> u32
  certify: bounds_eliminated
  requires: s.len >= 4
{
  let x: u32 = as_u32(s.at(0))
  return (x +% a) / b
}

fn caller_claims_no_trap(in s: Slice[u8], in a: u32, in b: u32) -> u32
  certify: no_trap
  requires: s.len >= 4
{
  return may_div_zero(s: s, a: a, b: b)
}
"#;
        let mut m = elaborate_source("cert_split", src);
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        let rep = verify_module(&mut m);
        assert!(rep.functions[0].certified_bounds_eliminated);
        assert!(!rep.functions[0].certified_no_trap);
        assert!(rep.functions[0].certify_ok, "bounds_eliminated alone must pass despite arith residual");
        assert!(!rep.functions[1].certified_no_trap, "caller of trapping callee cannot be certified no_trap");
        assert!(!rep.functions[1].certify_ok);
        assert!(!rep.certify_ok);
    }
}
