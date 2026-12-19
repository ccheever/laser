//! Strictly Rust-side `--lean` repair packet diagnostics (`LLP 0020.000 §1.2`).
//!
//! Records exact producer provenance inside `build_module_lsrw_with_diags` WITHOUT modifying
//! `Checker.lean` or any of the frozen 6-file `BigStepSoundness` Lean proofs.
//! Reconciles the recorded `WitnessDiagTable` against the actual `LeanCheckMask` returned by
//! `laser-lean-check`, surfacing any unexpected disagreement as `LEAN_CHECKER_MISMATCH`.
//!
//! @ref LLP 0020.000#12-step-60b--strictly-rust-side---lean-repair-packets-zero-churn-to-bigstepsoundnesslean — Rust-side Lean repair packets

use std::collections::{BTreeMap, BTreeSet};

use laser_ir::{IrModule, LocalId};
use laser_syntax::Span;

use crate::domain_ops::VarMap;
use crate::farkas::LinIneq;
use crate::lean_mask::LeanCheckMask;

/// Machine-readable reason code explaining why a check site was not certified by `--lean`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LeanRejectReason {
    /// Non-linear arithmetic, wrapping sub/mul, shift, or `sign_ext_bits` cast that `linearize_exact` refuses.
    NonlinearOrWrap,
    /// A field projection without a stable scalar binding.
    UntrackedField,
    /// `extract_proof_cert` could not derive the required linear goal from the surviving cutpoint facts.
    CertMissing,
    /// Loop/if cutpoint or `forCounted` side-condition (`bodyDoesNotWrite`/`endFits`) failed or dropped facts.
    CutpointFail,
    /// Recursive SCC or forward/cross-module callee rejected fail-closed by topological `allAcyclic`.
    RecursiveOrForwardCall,
    DirectRecursion,
    CallCycle,
    FailedDependency,
    Indeterminate,
    /// Conservative unmodeled operation (`CageLoad`, `CageStoreBarrier`, `MAX_PACK` overflow untracked var).
    ConservativeOp,
    /// Producer emitted a proof certificate, yet `Checker.lean` still rejected the site (producer/checker mismatch!).
    CheckerMismatch,
}

impl LeanRejectReason {
    pub fn code(self) -> &'static str {
        match self {
            Self::NonlinearOrWrap => "LEAN_NONLINEAR_OR_WRAP",
            Self::UntrackedField => "LEAN_UNTRACKED_FIELD",
            Self::CertMissing => "LEAN_CERT_MISSING",
            Self::CutpointFail => "LEAN_CUTPOINT_FAIL",
            Self::RecursiveOrForwardCall => "LEAN_RECURSIVE_OR_FORWARD_CALL",
            Self::DirectRecursion => "LEAN_DIRECT_RECURSION",
            Self::CallCycle => "LEAN_CALL_CYCLE",
            Self::FailedDependency => "LEAN_FAILED_DEPENDENCY",
            Self::Indeterminate => "LEAN_INDETERMINATE",
            Self::ConservativeOp => "LEAN_CONSERVATIVE_OP",
            Self::CheckerMismatch => "LEAN_CHECKER_MISMATCH",
        }
    }
}

/// Producer-recorded provenance for one intrinsic check site `(fn_id, site_id)`.
#[derive(Clone, Debug)]
pub struct LeanSiteRecord {
    pub fn_id: u32,
    pub fn_name: String,
    pub site_id: u32,
    /// Explicit K proof dependency, excluding self and opaque boundaries.
    pub callee: Option<u32>,
    pub site_kind: &'static str,
    pub span: Span,
    /// Whether `witness.rs` emitted a certificate for this site.
    pub cert_emitted: bool,
    /// Producer reason when `cert_emitted == false`.
    pub reason: Option<LeanRejectReason>,
    /// Exact linear goal / expression detail.
    pub detail: String,
    /// Concrete actionable repair hint.
    pub hint: String,
}

/// Producer-recorded cutpoint / function-level rejection note (e.g., broken invariant or recursive SCC).
#[derive(Clone, Debug)]
pub struct LeanFnNote {
    pub fn_id: u32,
    pub fn_name: String,
    pub span: Span,
    pub reason: LeanRejectReason,
    pub detail: String,
    pub hint: String,
}

/// Sidecar provenance table captured during `build_module_lsrw_with_diags`.
#[derive(Clone, Debug, Default)]
pub struct WitnessDiagTable {
    pub sites: BTreeMap<(u32, u32), LeanSiteRecord>,
    pub fn_notes: Vec<LeanFnNote>,
    /// Per function and source clause. Empty ranges represent unsupported clauses.
    pub postconditions: BTreeMap<(u32, usize), std::ops::Range<usize>>,
    /// Functions attempted with projected `[0..index_vars)` cutpoint candidates (`LLP 0028.000` Step 13.0).
    pub projected: usize,
    /// Projected functions that fell back to full `[0..vmap.n())` cutpoint inference.
    pub retries: usize,
}

impl WitnessDiagTable {
    pub fn clause_verdict(
        &self,
        mask: &LeanCheckMask,
        id: u32,
        clause: usize,
    ) -> crate::ClauseVerdict {
        use crate::ClauseVerdict::*;
        let Some(goals) = self.postconditions.get(&(id, clause)) else {
            return Unsupported;
        };
        if goals.is_empty() {
            return Unsupported;
        }
        let Some(f) = mask
            .fn_masks
            .iter()
            .find(|f| f.fn_id == id && f.cutpoints_ok)
        else {
            return Unproved;
        };
        if goals
            .clone()
            .all(|index| f.certified_ens.contains(&(index as u32)))
        {
            Proved
        } else {
            Unproved
        }
    }
}

/// Final reconciled `--lean` residual diagnostic surfaced to humans and `--json` consumers.
#[derive(Clone, Debug)]
pub struct LeanResidualDiag {
    pub fn_id: u32,
    pub fn_name: String,
    pub site_id: Option<u32>,
    pub site_kind: &'static str,
    pub span: Span,
    pub reason: LeanRejectReason,
    pub detail: String,
    pub hint: String,
}

/// Format a `LinIneq` in human-readable variable names using `vmap` and `f.locals`.
pub(crate) fn format_lin_ineq(
    ineq: &LinIneq,
    vmap: &VarMap,
    local_names: &BTreeMap<LocalId, String>,
) -> String {
    let mut var_name: BTreeMap<usize, String> = BTreeMap::new();
    for (&lid, &v) in &vmap.local_var {
        let nm = local_names
            .get(&lid)
            .cloned()
            .unwrap_or_else(|| format!("l_{}", lid.0));
        var_name.insert(v, nm);
    }
    for (&lid, &lv) in &vmap.len_var {
        let nm = local_names
            .get(&lid)
            .cloned()
            .unwrap_or_else(|| format!("l_{}", lid.0));
        var_name.insert(lv, format!("{nm}.len"));
    }
    for record in vmap.records.values() {
        for v in record.first..record.first + record.fields.len() {
            var_name.insert(v, vmap.names[v].clone());
        }
    }
    if let Some(rv) = vmap.result_var {
        var_name.insert(rv, "result".into());
    }
    if ineq.coeffs.len() == 1 {
        let (&v, &c) = ineq.coeffs.iter().next().unwrap();
        let nm = var_name
            .get(&v)
            .cloned()
            .unwrap_or_else(|| format!("v{v}"));
        if c == -1 && let Some(lower) = ineq.rhs.checked_neg() {
            return format!("{nm} >= {lower}");
        }
        if c == 1 {
            return format!("{nm} <= {}", ineq.rhs);
        }
    }
    let mut parts = Vec::new();
    for (&v, &c) in &ineq.coeffs {
        if c == 0 {
            continue;
        }
        let nm = var_name
            .get(&v)
            .cloned()
            .unwrap_or_else(|| format!("v{v}"));
        if parts.is_empty() {
            if c == 1 {
                parts.push(nm);
            } else if c == -1 {
                parts.push(format!("-{nm}"));
            } else {
                parts.push(format!("{c}*{nm}"));
            }
        } else if c == 1 {
            parts.push(format!("+ {nm}"));
        } else if c == -1 {
            parts.push(format!("- {nm}"));
        } else if c > 0 {
            parts.push(format!("+ {c}*{nm}"));
        } else {
            parts.push(format!("- {}*{nm}", c.unsigned_abs()));
        }
    }
    let lhs = if parts.is_empty() {
        "0".to_string()
    } else {
        parts.join(" ")
    };
    format!("{lhs} <= {}", ineq.rhs)
}

// @ref LLP 0049.015.001#independent-bounds — report actual premises,
// including the offset bound that a generic type-range summary can hide.
// This list is for diagnosis only. Never add it to the proof context.
pub(crate) fn bound_context(
    hyps: &[LinIneq],
    goal: &LinIneq,
    vmap: &VarMap,
    local_names: &BTreeMap<LocalId, String>,
) -> String {
    let rows = bound_rows(hyps, goal);
    if rows.is_empty() {
        return summarize_hyps(hyps, vmap, local_names, 6);
    }
    rows.iter()
        .map(|h| format_lin_ineq(h, vmap, local_names))
        .collect::<Vec<_>>()
        .join(", ")
}

fn bound_rows<'a>(hyps: &'a [LinIneq], goal: &LinIneq) -> Vec<&'a LinIneq> {
    const LIMIT: usize = 6;
    let mut bounds = BTreeMap::<_, &LinIneq>::new();
    for h in hyps {
        if h.coeffs.len() == 1
            && let Some((&v, &k)) = h.coeffs.first_key_value()
            && k.unsigned_abs() == 1
        {
            let best = bounds.entry((v, k.signum())).or_insert(h);
            if h.rhs < best.rhs {
                *best = h;
            }
        }
    }

    // Project each candidate to the exact left side of the goal.
    // Comparing right sides then finds the tightest explanation,
    // independently of how many weaker relations appeared first.
    let mut best = None;
    if !goal.coeffs.is_empty() {
        for h in hyps {
            if h.coeffs.len() <= goal.coeffs.len()
                || h.coeffs.len() - goal.coeffs.len() >= LIMIT
                || !goal.coeffs.iter().all(|(v, k)| h.coeffs.get(v) == Some(k))
            {
                continue;
            }
            let projected = h.coeffs.iter().try_fold(h.rhs, |rhs, (&v, &k)| {
                if goal.coeffs.contains_key(&v) {
                    return Some(rhs);
                }
                let bound = bounds.get(&(v, -k.signum()))?;
                rhs.checked_add(k.checked_abs()?.checked_mul(bound.rhs)?)
            });
            if let Some(rhs) = projected
                && best.is_none_or(|(limit, _)| rhs < limit)
            {
                best = Some((rhs, h));
            }
        }
    }

    let mut rows = Vec::new();
    let mut show = |h: &'a LinIneq| {
        if rows.len() < LIMIT && !rows.contains(&h) {
            rows.push(h);
        }
    };
    if let Some((_, h)) = best {
        show(h);
        for (&v, &k) in &h.coeffs {
            if !goal.coeffs.contains_key(&v) {
                show(bounds[&(v, -k.signum())]);
            }
        }
    }
    for (&v, &k) in &goal.coeffs {
        if let Some(bound) = bounds.get(&(v, k.signum())) {
            show(bound);
        }
    }
    if best.is_none() {
        for h in hyps {
            if h.coeffs.len() >= 2 && h.coeffs.iter().any(|(v, k)| {
                goal.coeffs.get(v).is_some_and(|g| k.signum() == g.signum())
            }) {
                show(h);
            }
        }
    }
    rows
}

#[test]
fn closest_complete_bounds_win_even_after_six_distractors() {
    let goal = LinIneq::from_terms([(0, -1)], -2);
    let mut rows = Vec::new();
    for v in 1..=3 {
        rows.push(LinIneq::from_terms([(0, -1), (v, -1)], 0));
        rows.push(LinIneq::from_terms([(v, 1)], 100));
    }
    rows.extend([
        LinIneq::from_terms([(0, -1), (6, -1)], -100), // missing bound
        LinIneq::from_terms([(0, -1), (2, i128::MIN)], 0),
        LinIneq::from_terms([(0, -1), (4, 1), (5, -1)], 0),
        LinIneq::from_terms([(4, -1)], -512),
        LinIneq::from_terms([(5, 1)], 511),
        LinIneq::from_terms([(5, 1)], 999),
    ]);
    let expected = rows[8..11].to_vec();
    for _ in 0..2 {
        assert_eq!(bound_rows(&rows, &goal), expected.iter().collect::<Vec<_>>());
        rows.reverse();
    }
}

/// Format up to `max_n` most informative surviving cutpoint facts for a diagnostic message.
pub(crate) fn summarize_hyps(
    hyps: &[LinIneq],
    vmap: &VarMap,
    local_names: &BTreeMap<LocalId, String>,
    max_n: usize,
) -> String {
    let mut seen = BTreeSet::new();
    let mut items = Vec::new();
    // Prefer relational (2-var) and tight scalar facts over trivial type-range caps.
    for h in hyps {
        if h.coeffs.len() >= 2 && items.len() < max_n {
            let s = format_lin_ineq(h, vmap, local_names);
            if seen.insert(s.clone()) {
                items.push(s);
            }
        }
    }
    for h in hyps {
        if items.len() >= max_n {
            break;
        }
        if h.rhs.unsigned_abs() < 1_000_000 {
            let s = format_lin_ineq(h, vmap, local_names);
            if seen.insert(s.clone()) {
                items.push(s);
            }
        }
    }
    if items.is_empty() {
        "(type bounds only)".into()
    } else {
        items.join(", ")
    }
}

/// Reconcile `WitnessDiagTable` against the fail-closed `LeanCheckMask` returned by `Checker.lean`.
///
/// Every site NOT present in `fm.approved_sites` emits a structured `LeanResidualDiag`:
/// - If the function failed cutpoint validation (`!fm.cutpoints_ok`), attributes either a
///   recorded `RecursiveOrForwardCall` / `CutpointFail` note or `LEAN_CUTPOINT_FAIL`;
/// - If `witness.rs` recorded a concrete producer reason (`cert_emitted == false`), emits it;
/// - If `witness.rs` emitted a certificate (`cert_emitted == true`) and `fm.cutpoints_ok == true`
///   yet `Checker.lean` STILL rejected the site, flags `LEAN_CHECKER_MISMATCH` immediately!
pub fn reconcile_lean_residuals(
    module: &IrModule,
    table: &WitnessDiagTable,
    mask: &LeanCheckMask,
) -> Vec<LeanResidualDiag> {
    let mut out = Vec::new();
    let fn_mask_map: BTreeMap<u32, &crate::lean_mask::LeanFnMask> =
        mask.fn_masks.iter().map(|fm| (fm.fn_id, fm)).collect();
    let notes_by_fn: BTreeMap<u32, Vec<&LeanFnNote>> = {
        let mut m: BTreeMap<u32, Vec<&LeanFnNote>> = BTreeMap::new();
        for n in &table.fn_notes {
            m.entry(n.fn_id).or_default().push(n);
        }
        m
    };

    // @ref LLP 0043.029.001#failure-attribution — modWellFormed can
    // reject every body before checking any individual dependency.
    let ambiguous = module.closed_calls && !mask.fn_masks.iter().any(|m| m.cutpoints_ok);
    let mut failed = BTreeMap::new();
    let mut callers = BTreeSet::new();
    if !ambiguous {
        for (&key, rec) in &table.sites {
            if let Some(id) = rec.callee
                && fn_mask_map.get(&id).is_some_and(|fm| !fm.cutpoints_ok)
                && let Some(callee) = module.functions.get(id as usize)
                && callee.id.0 == id
            {
                failed.insert(key, callee);
                callers.insert(key.0);
            }
        }
    }
    let mut cutpoint_failed_fns: BTreeSet<u32> = BTreeSet::new();
    for f in &module.functions {
        let fm = fn_mask_map.get(&f.id.0).copied();
        let cutpoints_ok = fm.map(|m| m.cutpoints_ok).unwrap_or(false);
        if !cutpoints_ok {
            cutpoint_failed_fns.insert(f.id.0);
            if let Some(notes) = notes_by_fn.get(&f.id.0) {
                for n in notes {
                    out.push(LeanResidualDiag {
                        fn_id: f.id.0,
                        fn_name: f.name.clone(),
                        site_id: None,
                        site_kind: match n.reason {
                            LeanRejectReason::RecursiveOrForwardCall | LeanRejectReason::DirectRecursion => "call_scc",
                            _ => "loop_cutpoint",
                        },
                        span: n.span,
                        reason: n.reason,
                        detail: n.detail.clone(),
                        hint: n.hint.clone(),
                    });
                }
            } else if ambiguous {
                out.push(LeanResidualDiag {
                    fn_id: f.id.0,
                    fn_name: f.name.clone(),
                    site_id: None,
                    site_kind: "fn_cutpoint",
                    span: f.span,
                    reason: LeanRejectReason::Indeterminate,
                    detail: "Lean accepted no functions. The reply cannot distinguish module rejection from individual failures.".into(),
                    hint: "Check the module and any producer diagnostics before changing this function.".into(),
                });
            } else if !callers.contains(&f.id.0) {
                out.push(LeanResidualDiag {
                    fn_id: f.id.0,
                    fn_name: f.name.clone(),
                    site_id: None,
                    site_kind: "fn_cutpoint",
                    span: f.span,
                    reason: LeanRejectReason::CutpointFail,
                    detail: format!(
                        "Lean Checker rejected function `{}` cutpoints or acyclicity check (entire function mask revoked fail-closed)",
                        f.name
                    ),
                    hint: "Check loop `invariant` clauses (must hold at entry, back-edge, and continue) and ensure call graph is acyclic.".into(),
                });
            }
        }
    }

    // Emit one diagnostic per unapproved site, ordered deterministically by `(fn_id, site_id)`.
    for (&(fn_id, site_id), rec) in &table.sites {
        let approved = fn_mask_map
            .get(&fn_id)
            .map(|fm| fm.cutpoints_ok && fm.approved_sites.contains(&site_id))
            .unwrap_or(false);
        if approved {
            continue;
        }
        if cutpoint_failed_fns.contains(&fn_id) {
            if let Some(callee) = failed.get(&(fn_id, site_id)) {
                let mut detail = format!("`{}` calls `{}` (function {}), which failed Lean replay",
                    rec.fn_name, callee.name, callee.id.0);
                if rec.reason.is_some() {
                    detail.push_str(&format!(". {}", rec.detail));
                }
                out.push(LeanResidualDiag {
                    fn_id,
                    fn_name: rec.fn_name.clone(),
                    site_id: Some(site_id),
                    site_kind: rec.site_kind,
                    span: rec.span,
                    reason: LeanRejectReason::FailedDependency,
                    detail,
                    hint: format!("Check `{}` first, then verify the caller again.", callee.name),
                });
            } else if let Some(reason) = rec.reason {
                out.push(LeanResidualDiag {
                    fn_id,
                    fn_name: rec.fn_name.clone(),
                    site_id: Some(site_id),
                    site_kind: rec.site_kind,
                    span: rec.span,
                    reason,
                    detail: rec.detail.clone(),
                    hint: rec.hint.clone(),
                });
            } else if (ambiguous && !notes_by_fn.contains_key(&fn_id)) || callers.contains(&fn_id) {
                out.push(LeanResidualDiag {
                    fn_id,
                    fn_name: rec.fn_name.clone(),
                    site_id: Some(site_id),
                    site_kind: rec.site_kind,
                    span: rec.span,
                    reason: LeanRejectReason::Indeterminate,
                    detail: format!("Lean revoked the verdict for `{}`. This site has no independent verdict.", rec.fn_name),
                    hint: "Resolve the reported failures and verify again.".into(),
                });
            } else {
                let is_rec = notes_by_fn
                    .get(&fn_id)
                    .map(|ns| {
                        ns.iter()
                            .any(|n| matches!(n.reason, LeanRejectReason::RecursiveOrForwardCall | LeanRejectReason::DirectRecursion))
                    })
                    .unwrap_or(false);
                out.push(LeanResidualDiag {
                    fn_id,
                    fn_name: rec.fn_name.clone(),
                    site_id: Some(site_id),
                    site_kind: rec.site_kind,
                    span: rec.span,
                    reason: if is_rec && module.closed_calls {
                        LeanRejectReason::DirectRecursion
                    } else if is_rec {
                        LeanRejectReason::RecursiveOrForwardCall
                    } else {
                        LeanRejectReason::CutpointFail
                    },
                    detail: if is_rec {
                        format!("site #{site_id} ({}) revoked because `{}` participates in a recursive call cycle", rec.site_kind, rec.fn_name)
                    } else {
                        format!("site #{site_id} ({}) has no approval after `{}` failed cutpoint validation", rec.site_kind, rec.fn_name)
                    },
                    hint: if is_rec {
                        "Eliminate direct/mutual recursion (use a bounded `for`/`while` loop) so Lean's acyclic call checker can certify sites.".into()
                    } else {
                        "Check the function's cutpoint diagnostics before changing this site.".into()
                    },
                });
            }
            continue;
        }
        if rec.cert_emitted {
            out.push(LeanResidualDiag {
                fn_id,
                fn_name: rec.fn_name.clone(),
                site_id: Some(site_id),
                site_kind: rec.site_kind,
                span: rec.span,
                reason: LeanRejectReason::CheckerMismatch,
                detail: format!(
                    "producer emitted a certificate for site #{site_id} ({}), but Checker.lean rejected it ({})",
                    rec.site_kind, rec.detail
                ),
                hint: "Investigate witness.rs vs Checker.lean certificate/hypothesis alignment for this site.".into(),
            });
        } else {
            out.push(LeanResidualDiag {
                fn_id,
                fn_name: rec.fn_name.clone(),
                site_id: Some(site_id),
                site_kind: rec.site_kind,
                span: rec.span,
                reason: rec.reason.unwrap_or(LeanRejectReason::CertMissing),
                detail: rec.detail.clone(),
                hint: rec.hint.clone(),
            });
        }
    }

    // Also surface any dropped loop invariants (fn_notes where cutpoints_ok == true) ONLY if
    // the function still has at least one unapproved site, so 100%-certified functions stay clean!
    let unapproved_fns: BTreeSet<u32> = out.iter().map(|d| d.fn_id).collect();
    for (&fn_id, notes) in &notes_by_fn {
        if !cutpoint_failed_fns.contains(&fn_id) && unapproved_fns.contains(&fn_id) {
            for n in notes {
                if n.reason == LeanRejectReason::CutpointFail {
                    out.push(LeanResidualDiag {
                        fn_id,
                        fn_name: n.fn_name.clone(),
                        site_id: None,
                        site_kind: "loop_cutpoint",
                        span: n.span,
                        reason: n.reason,
                        detail: n.detail.clone(),
                        hint: n.hint.clone(),
                    });
                }
            }
        }
    }

    out
}
