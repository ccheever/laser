//! Laser v2 Tier-1 verifier crate: type-safe Integer Tight-Closed Octagons, Farkas
//! certificate prover, priority-ordered `RepairPacket`, and `--spec-lock` / vacuity audit.
//!
//! @ref LLP 0011.000#5-verification-engine-spec-verify_t0-verify_t1-verify_t2--anti-reward-hacking — verify crate

pub mod farkas;
pub mod octagon;
pub mod spec_audit;
pub mod verify_t1;

pub use farkas::{prove_farkas, verify_farkas_cert, FarkasCert, LinIneq};
pub use octagon::{ClosedOctagon, UnclosedOctagon};
pub use spec_audit::{audit_spec_vacuity, compute_spec_lock, stable_hex_hash};
pub use verify_t1::{
    verify_module, FailurePriority, FnVerifyReport, ResidualObligation, VerifyReport,
};

#[cfg(test)]
mod tests {
    use super::*;
    use laser_ir::elaborate_source;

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
}
