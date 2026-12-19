//! Total `TypedIR -> CheckIr` Serializer & Cutpoint Witness Producer (`.lsrw v1`, `LLP 0019.000 §1.1`).
//!
//! Enforces all Step 5.0 structural invariants:
//! 1. Reads module-unique intrinsic `site_id`s directly off `TypedIR` nodes (assigned once by
//!    `laser_ir::assign_site_ids` — zero parallel positional recounting!).
//! 2. Wildcard-free total lowering across EVERY `IrStmt` variant (`ArenaNew`/`PoolNew`,
//!    `ArenaPush`/`PoolInsert`/`PoolRemove`, `CageLoad`/`PoolGet`, `BuiltinCall`, `Match`,
//!    `SwitchInt`, `SliceStore`/`ArenaSet` value evaluation, `ForCounted` + `continue` shifting!).
//! 3. Uniform CheckIR argument and parameter arity, including
//!    matching in-place expansion of immutable record operands.
//! 4. Updated `(havoc ((v lo hi) ...))` and `(call ... ((v lo hi) ...))` range-tagged havocs,
//!    including `inout`/`out`/`move` container `lenVar`s!
//!
//! @ref LLP 0019.000#11-step-50--oracle-indexed-big-step-soundness-over-checkir--co-evolved-checkerproducer — witness.rs

use std::collections::{BTreeMap, BTreeSet};

use laser_ir::*;
use laser_syntax::BinOp;

use crate::cert_extract::{extract_proof_cert, ProofCert};
use crate::domain_ops::{assume_cond, VarMap};
use crate::farkas::LinIneq;
use crate::lean_diag::{
    bound_context, format_lin_ineq, LeanFnNote, LeanRejectReason, LeanSiteRecord, WitnessDiagTable,
};
use crate::lean_mask::{
    drop_var, fmt_cert, fmt_ineq, len_range_hyps, range_hyps, scalar_tag_lean,
    shift_var_in_ineq, var_range_hyps,
};
use crate::octagon::ClosedOctagon;
pub(crate) use crate::witness_expr::expr_has_trap_site;

#[derive(Clone, Debug)]
pub(crate) struct LinExprLocal {
    pub(crate) terms: Vec<(usize, i128)>,
    pub(crate) c: i128,
}

impl LinExprLocal {
    pub(crate) fn add(&self, o: &Self) -> Self {
        let mut terms = self.terms.clone();
        terms.extend(o.terms.iter().copied());
        Self { terms, c: self.c + o.c }
    }
    pub(crate) fn sub(&self, o: &Self) -> Self {
        let mut terms = self.terms.clone();
        for &(v, k) in &o.terms {
            terms.push((v, -k));
        }
        Self { terms, c: self.c - o.c }
    }
    pub(crate) fn mk_le(a: &Self, b: &Self, off: i128) -> LinIneq {
        let d = a.sub(b);
        LinIneq::from_terms(d.terms, off - d.c)
    }
}

pub(crate) struct CalleeMeta {
    pub(crate) k: bool,
    pub(crate) serialized: bool,
    pub(crate) params: Vec<LocalId>,
    pub(crate) projections: BTreeMap<LocalId, RecordProjection>,
    pub(crate) len_max_by_idx: Vec<(usize, i128)>,
    pub(crate) requires: Vec<PureExpr>,
    pub(crate) has_ensures: bool,
    pub(crate) returns_window: bool,
    pub(crate) result_hint: Option<crate::witness_ctrl::ResultHint>,
    // Set only once we have encoded all the callee's entry obligations.
    pub(crate) requires_complete: bool,
}

impl CalleeMeta {
    pub(crate) fn earlier(&self, callee: FnId, caller: FnId) -> bool {
        if self.k { self.serialized } else { callee.0 < caller.0 }
    }
}

#[derive(Clone)]
pub(crate) struct FnWitnessBuilder<'a> {
    pub(crate) records: &'a [RecordDef],
    pub(crate) f: &'a IrFunction,
    pub(crate) vmap: VarMap,
    /// Prefix of `VarMap` variables included in inferred cutpoint candidates (`index_vars` during
    /// projected trial, `vmap.n()` on full pass — `LLP 0028.000` Step 13.0).
    pub(crate) cut_vars: usize,
    /// Set when any Lean `exprValueFitsTy` / contract / loop requirement needs full variable ranges.
    pub(crate) needs_full_ranges: bool,
    pub(crate) missing_bounds: Vec<LinIneq>,
    pub(crate) preferred_bounds: Vec<LinIneq>,
    pub(crate) next_cut: u32,
    /// Next fresh `VarId` for untracked locals (past `vmap.n()` and param dummies) so a `VarMap`
    /// miss (`MAX_PACK > 32`) NEVER aliases `VarId 0` or shares one sentinel across two locals!
    pub(crate) next_sentinel_var: usize,
    pub(crate) sentinel_len_vars: BTreeMap<LocalId, usize>,
    pub(crate) sentinel_iv_vars: BTreeMap<LocalId, usize>,
    pub(crate) cutpoints: Vec<(u32, Vec<LinIneq>)>,
    pub(crate) site_certs: Vec<(u32, Vec<ProofCert>)>,
    pub(crate) cut_certs: Vec<((u32, u32), Vec<ProofCert>)>,
    pub(crate) ens_goals: Vec<LinIneq>,
    // One row per return. Keep failures to distinguish incomplete promises
    // from goals with different proof certificates on different paths.
    pub(crate) ens_certs: Vec<Vec<Option<ProofCert>>>,
    pub(crate) wrap_certs: Vec<(u32, (ProofCert, ProofCert))>,
    pub(crate) callee_meta: &'a BTreeMap<FnId, CalleeMeta>,
    pub(crate) local_names: BTreeMap<LocalId, String>,
    pub(crate) diag_sites: BTreeMap<u32, LeanSiteRecord>,
    pub(crate) diag_notes: Vec<LeanFnNote>,
    /// Tracks whether a non-linear / wrapping guard was dropped by `cond_to_hyps` in this function.
    pub(crate) nonlinear_guard_hint: Option<String>,
    /// Tight `(lo, hi)` bounds for untracked `__tN` temporaries returned by bounded pure builtins
    /// (`ctz32`, `ctz64`, `v128_first_msb_u8`), lowered to Lean `(havoc ((dv lo hi)))` on `Let`/`Assign`!
    pub(crate) projected_calls: BTreeSet<u32>,
    pub(crate) length_calls: BTreeSet<u32>,
    pub(crate) builtin_tmp_bounds: BTreeMap<LocalId, (i128, i128)>,
    /// Active multi-variable user loop invariants (and their `iv`-shifted back-edge forms) carried
    /// across inner `If` joins inside loops so Lean proves 3-var invariants like `path_off + path_len <= pos`
    /// without weakening user specs (`LLP 0032.000` Step 17.1 D1).
    pub(crate) active_user_invs: Vec<LinIneq>,
    pub(crate) substitutions: crate::substitution::Budget,
}

impl<'a> FnWitnessBuilder<'a> {
    pub(crate) fn alloc_cut(&mut self) -> u32 {
        let c = self.next_cut;
        self.next_cut += 1;
        c
    }

    /// Resolve a container/slice local to its tracked `len_var`, or allocate a **distinct per-local
    /// fresh `VarId`** (`> vmap.n()`) so untracked slices NEVER conflate with `VarId 0` or each other
    /// (`LLP 0020.000 §1.1`).
    pub(crate) fn resolve_len_var(&mut self, lid: LocalId) -> (usize, bool) {
        if let Some(&lv) = self.vmap.len_var.get(&lid) {
            return (lv, true);
        }
        if let Some(&sv) = self.sentinel_len_vars.get(&lid) {
            return (sv, false);
        }
        let sv = self.next_sentinel_var;
        self.next_sentinel_var += 1;
        self.sentinel_len_vars.insert(lid, sv);
        (sv, false)
    }

    /// Resolve a loop IV local to its tracked `local_var`, or allocate a distinct per-local fresh
    /// `VarId` (`> vmap.n()`) so untracked IVs NEVER alias `VarId 0`.
    pub(crate) fn resolve_iv_var(&mut self, lid: LocalId) -> (usize, bool) {
        if let Some(&v) = self.vmap.local_var.get(&lid) {
            return (v, true);
        }
        if let Some(&sv) = self.sentinel_iv_vars.get(&lid) {
            return (sv, false);
        }
        let sv = self.next_sentinel_var;
        self.next_sentinel_var += 1;
        self.sentinel_iv_vars.insert(lid, sv);
        (sv, false)
    }

    pub(crate) fn record_site_diag(
        &mut self,
        sid: u32,
        site_kind: &'static str,
        span: laser_syntax::Span,
        cert_emitted: bool,
        reason: Option<LeanRejectReason>,
        detail: String,
        hint: String,
    ) {
        self.diag_sites.insert(
            sid,
            LeanSiteRecord {
                fn_id: self.f.id.0,
                fn_name: self.f.name.clone(),
                site_id: sid,
                callee: None,
                site_kind,
                span,
                cert_emitted,
                reason,
                detail,
                hint,
            },
        );
    }

    pub(crate) fn record_fn_note(
        &mut self,
        span: laser_syntax::Span,
        reason: LeanRejectReason,
        detail: String,
        hint: String,
    ) {
        self.diag_notes.push(LeanFnNote {
            fn_id: self.f.id.0,
            fn_name: self.f.name.clone(),
            span,
            reason,
            detail,
            hint,
        });
    }

    pub(crate) fn apply_assign_hyps(
        &mut self,
        hyps: &[LinIneq],
        dst: usize,
        ty: ScalarTy,
        rhs: &PureExpr,
        tag: u32,
    ) -> Vec<LinIneq> {
        let base = var_range_hyps(dst, ty);
        let lin_opt = match rhs {
            PureExpr::Binary { op: BinOp::WrapAdd | BinOp::WrapSub, lhs, rhs: r, ty: Ty::Scalar(sc), .. } => {
                let (slo, shi) = sc.bounds().unwrap_or((0, u32::MAX as i128));
                let (dlo, dhi) = ty.bounds().unwrap_or((0, u32::MAX as i128));
                if slo >= dlo && shi <= dhi {
                    if let (Some(a), Some(b)) = (self.linearize_exact(lhs), self.linearize_exact(r)) {
                        let s = if matches!(rhs, PureExpr::Binary { op: BinOp::WrapAdd, .. }) {
                            a.add(&b)
                        } else {
                            a.sub(&b)
                        };
                        let g_lo = LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: slo }, &s, 0);
                        let g_hi = LinExprLocal::mk_le(&s, &LinExprLocal { terms: vec![], c: shi }, 0);
                        if let (Some(p1), Some(p2)) = (extract_proof_cert(hyps, &g_lo), extract_proof_cert(hyps, &g_hi)) {
                            self.wrap_certs.push((tag, (p1, p2)));
                            Some(s)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            _ => {
                if self.expr_value_fits_ty(hyps, ty, rhs) {
                    self.linearize_exact(rhs)
                } else {
                    // Mirror `Checker.lean:114` (`linearizeForAssign`): if a linearizable non-index
                    // rhs had its range hyp projected away, flag full-range fallback!
                    if self.cut_vars < self.vmap.n() && self.linearize_exact(rhs).is_some() {
                        if let (Ty::Scalar(rhs_sc), Some((dlo, dhi))) = (rhs.ty(), ty.bounds()) {
                            if let Some((rlo, rhi)) = rhs_sc.bounds() {
                                if rlo >= dlo && rhi <= dhi {
                                    self.needs_full_ranges = true;
                                }
                            }
                        }
                    }
                    None
                }
            }
        };
        if let Some(le) = lin_opt {
            if le.terms.iter().all(|&(u, c)| u != dst || c == 0) {
                let mut out = drop_var(dst, hyps);
                out.extend(base);
                let dv = LinExprLocal { terms: vec![(dst, 1)], c: 0 };
                out.push(LinExprLocal::mk_le(&dv, &le, 0));
                out.push(LinExprLocal::mk_le(&le, &dv, 0));
                return out;
            } else if le.terms == [(dst, 1)] {
                let mut out: Vec<LinIneq> = hyps.iter().map(|h| shift_var_in_ineq(dst, le.c, h)).collect();
                out.extend(base);
                return out;
            }
        }
        let mut out = drop_var(dst, hyps);
        out.extend(base);
        if let Some((upper, lower)) = self.stride_bounds(hyps, dst, ty, rhs) {
            out.push(upper);
            out.extend(lower);
        }
        out
    }

    pub(crate) fn prove_goals(&self, hyps: &[LinIneq], target: &[LinIneq]) -> Vec<ProofCert> {
        let mut prover = crate::cert_extract::Prover::new(hyps);
        target.iter().filter_map(|g| prover.prove(g)).collect()
    }

    pub(crate) fn prove_extent(&mut self, hyps: &[LinIneq], goal: &LinIneq) -> Option<ProofCert> {
        crate::extent::prove(hyps, goal).or_else(|| self.substitutions.prove(hyps, goal))
    }

    pub(crate) fn prove_range(
        &mut self,
        sid: u32,
        site_kind: &'static str,
        span: laser_syntax::Span,
        hyps: &[LinIneq],
        idx: &PureExpr,
        width: i128,
        len_v: usize,
        incl: bool,
    ) {
        if let PureExpr::Binary {
            op: BinOp::WrapAdd,
            lhs,
            rhs,
            ty: Ty::Scalar(sc),
            ..
        } = idx
        {
            if let (Some(a), Some(b), Some((tlo, thi))) =
                (self.linearize_exact(lhs), self.linearize_exact(rhs), sc.bounds())
            {
                let ie = a.add(&b);
                let w_lo = LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: tlo }, &ie, 0);
                let w_hi = LinExprLocal::mk_le(&ie, &LinExprLocal { terms: vec![], c: thi }, 0);
                let g_lo = LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 0 }, &ie, 0);
                let lv = LinExprLocal { terms: vec![(len_v, 1)], c: 0 };
                let g_hi = if incl {
                    LinExprLocal::mk_le(&ie, &lv, 0)
                } else {
                    LinExprLocal::mk_le(&ie.add(&LinExprLocal { terms: vec![], c: width }), &lv, 0)
                };
                if let (Some(p1), Some(p2), Some(w1), Some(w2)) = (
                    extract_proof_cert(hyps, &g_lo),
                    extract_proof_cert(hyps, &g_hi),
                    extract_proof_cert(hyps, &w_lo),
                    extract_proof_cert(hyps, &w_hi),
                ) {
                    self.site_certs.push((sid, vec![p1, p2, w1, w2]));
                    self.record_site_diag(
                        sid, site_kind, span, true, None,
                        format_lin_ineq(&g_hi, &self.vmap, &self.local_names),
                        String::new(),
                    );
                    return;
                }
            }
        }
        if let Some(ie) = self.linearize_exact(idx) {
            let g_lo = LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 0 }, &ie, 0);
            let lv = LinExprLocal { terms: vec![(len_v, 1)], c: 0 };
            let g_hi = if incl {
                LinExprLocal::mk_le(&ie, &lv, 0)
            } else {
                LinExprLocal::mk_le(&ie.add(&LinExprLocal { terms: vec![], c: width }), &lv, 0)
            };
            let p1 = extract_proof_cert(hyps, &g_lo);
            let p2 = extract_proof_cert(hyps, &g_hi)
                .or_else(|| p1.as_ref().and_then(|_| self.prove_extent(hyps, &g_hi)));
            let missing = if p2.is_none() { &g_hi } else { &g_lo };
            if let (Some(p1), Some(p2)) = (p1, p2) {
                self.site_certs.push((sid, vec![p1, p2]));
                self.record_site_diag(
                    sid, site_kind, span, true, None,
                    format_lin_ineq(&g_hi, &self.vmap, &self.local_names),
                    String::new(),
                );
            } else {
                let goal_s = format_lin_ineq(missing, &self.vmap, &self.local_names);
                let facts_s = bound_context(hyps, missing, &self.vmap, &self.local_names);
                let (reason, hint) = if let Some(ref gh) = self.nonlinear_guard_hint {
                    (LeanRejectReason::NonlinearOrWrap, gh.clone())
                } else {
                    (
                        LeanRejectReason::CertMissing,
                        format!("Establish `{goal_s}` via a `requires:`, loop `invariant`, or linear guard before this access."),
                    )
                };
                self.record_site_diag(
                    sid, site_kind, span, false, Some(reason),
                    format!("cannot prove `{goal_s}` from selected facts: {facts_s}"),
                    hint,
                );
            }
        } else {
            let (reason, why, hint) = self.explain_operand(idx);
            let final_hint = if let Some(ref gh) = self.nonlinear_guard_hint {
                format!("{hint} (enclosing guard note: {gh})")
            } else {
                hint.to_string()
            };
            self.record_site_diag(
                sid, site_kind, span, false, Some(reason),
                why, final_hint,
            );
        }
    }

    /// Extract non-redundant linear invariants from `oct` (`LLP 0026.000 Step 11.0`,
    /// `LLP 0028.000 Step 13.0`): skips pairwise `diff_upper`/`sum_upper` relations already implied
    /// by unary box bounds, and limits candidates to `[0..vars)` when projecting cutpoints.
    pub(crate) fn extract_cut_invs(&self, oct: &ClosedOctagon) -> Vec<LinIneq> {
        debug_assert_eq!(oct.vars(), self.vmap.n());
        Self::extract_cut_invs_prefix(oct, oct.vars())
    }

    pub(crate) fn extract_cut_invs_prefix(oct: &ClosedOctagon, vars: usize) -> Vec<LinIneq> {
        if oct.is_bottom() {
            return vec![LinIneq::from_terms([], -1)];
        }
        let n = vars.min(oct.vars());
        let bounds: Vec<(Option<i128>, Option<i128>)> = (0..n).map(|i| oct.bounds(i)).collect();
        let mut out = Vec::new();
        for (i, &(lo, hi)) in bounds.iter().enumerate() {
            if let Some(l) = lo {
                out.push(LinIneq::from_terms([(i, -1)], -l));
            }
            if let Some(h) = hi {
                out.push(LinIneq::from_terms([(i, 1)], h));
            }
            for (j, &(other_lo, other_hi)) in bounds.iter().enumerate() {
                if i != j {
                    if let Some(d) = oct.diff_upper(i, j) {
                        if d.abs() <= 1024
                            && hi
                                .zip(other_lo)
                                .and_then(|(a, b)| a.checked_sub(b))
                                .is_none_or(|box_d| d < box_d)
                        {
                            out.push(LinIneq::from_terms([(i, 1), (j, -1)], d));
                        }
                    }
                    if i < j {
                        if let Some(su) = oct.sum_upper(i, j) {
                            if su.abs() <= 1024
                                && hi
                                    .zip(other_hi)
                                    .and_then(|(a, b)| a.checked_add(b))
                                    .is_none_or(|box_s| su < box_s)
                            {
                                out.push(LinIneq::from_terms([(i, 1), (j, 1)], su));
                            }
                        }
                    }
                }
            }
        }
        out
    }

    // @ref LLP 0028.000#summary — Step 13.0 projected cutpoint candidates (restricts only inferred
    // cutpoint invariants to `[0..self.cut_vars)`; octagon transfers keep full `vmap.n()` and VarIds).
    pub(crate) fn cut_candidates(&self, oct: &ClosedOctagon) -> Vec<LinIneq> {
        debug_assert_eq!(oct.vars(), self.vmap.n());
        let mut out = Self::extract_cut_invs_prefix(oct, self.cut_vars);
        let mut add = |fact: LinIneq| {
            if !out.contains(&fact) {
                out.push(fact);
            }
        };
        for (&lid, &v) in &self.vmap.local_var {
            if v < self.cut_vars {
                if let Ty::Scalar(sc) = self.f.locals[lid.0 as usize].ty {
                    for f in var_range_hyps(v, sc) {
                        add(f);
                    }
                }
            }
        }
        for (&lid, &lv) in &self.vmap.len_var {
            if lv < self.cut_vars {
                let (_, max_len) = self.local_len_range(lid);
                for f in len_range_hyps(lv, max_len) {
                    add(f);
                }
            }
        }
        for inv in &self.active_user_invs {
            add(inv.clone());
        }
        self.prefer_loop_bounds(&mut out);
        out
    }

    fn fn_can_project(&self) -> bool {
        fn has_unprojectable_stmt(stmts: &[IrStmt], callee_meta: &BTreeMap<FnId, CalleeMeta>) -> bool {
            for s in stmts {
                match s {
                    IrStmt::ForCounted { .. } => return true,
                    IrStmt::While { invariants, body, .. } => {
                        if !invariants.is_empty() || has_unprojectable_stmt(body, callee_meta) {
                            return true;
                        }
                    }
                    IrStmt::If { then_body, else_body, .. } => {
                        if has_unprojectable_stmt(then_body, callee_meta)
                            || has_unprojectable_stmt(else_body, callee_meta)
                        {
                            return true;
                        }
                    }
                    IrStmt::Match { arms, .. } => {
                        if arms.iter().any(|a| has_unprojectable_stmt(&a.body, callee_meta)) {
                            return true;
                        }
                    }
                    IrStmt::SwitchInt { arms, default, .. } => {
                        if arms.iter().any(|a| has_unprojectable_stmt(&a.body, callee_meta))
                            || has_unprojectable_stmt(default, callee_meta)
                        {
                            return true;
                        }
                    }
                    IrStmt::WithLock { body, .. } => {
                        if has_unprojectable_stmt(body, callee_meta) {
                            return true;
                        }
                    }
                    IrStmt::Call { callee, .. } => {
                        if let Some(meta) = callee_meta.get(callee) {
                            if !meta.requires.is_empty()
                                || meta.has_ensures
                                || meta.len_max_by_idx.iter().any(|&(_, ml)| ml < u32::MAX as i128)
                            {
                                return true;
                            }
                        }
                    }
                    _ => {}
                }
            }
            false
        }
        self.f.requires.is_empty()
            && self.f.ensures.is_empty()
            && self.vmap.index_vars > 0
            && self.vmap.index_vars < self.cut_vars
            && !has_unprojectable_stmt(&self.f.body, self.callee_meta)
    }

    // @ref LLP 0028.000#summary — try projected `[0..index_vars)` cutpoint inference on a fresh
    // clone; fall back cleanly to full `[0..vmap.n())` if any site cert is missing, any cutpoint
    // note fired, or any Lean `exprValueFitsTy` requirement needs full ranges.
    fn serialize_body(
        mut self,
        mut hyps: Vec<LinIneq>,
        mut oct: ClosedOctagon,
        tag: u32,
        diag_table: &mut WitnessDiagTable,
    ) -> (Self, Vec<String>, bool) {
        // Mirror Checker.hypsUnreachable. A value function that might
        // fall through cannot export a result to the next function.
        let exits = |hs: &[LinIneq]| hs.iter().any(|h| h.coeffs.is_empty() && h.rhs < 0);
        if self.fn_can_project() {
            diag_table.projected += 1;
            let mut projected = self.clone();
            projected.cut_vars = self.vmap.index_vars;
            let mut p_hyps = hyps.clone();
            let mut p_oct = oct.clone();
            let body = projected.ser_stmts(&self.f.body, &mut p_hyps, &mut p_oct, None, None, None, tag);
            let missing = projected.diag_sites.values().any(|site| {
                !site.cert_emitted
                    && !matches!(
                        site.reason,
                        Some(LeanRejectReason::ConservativeOp | LeanRejectReason::RecursiveOrForwardCall
                            | LeanRejectReason::CallCycle | LeanRejectReason::DirectRecursion)
                    )
            });
            if !missing && !projected.needs_full_ranges && projected.diag_notes.is_empty() {
                return (projected, body, exits(&p_hyps));
            }
            diag_table.retries += 1;
        }
        let body = self.ser_stmts(&self.f.body, &mut hyps, &mut oct, None, None, None, tag);
        (self, body, exits(&hyps))
    }

    pub(crate) fn local_len_range(&self, lid: LocalId) -> (i128, i128) {
        match self.f.locals[lid.0 as usize].ty {
            Ty::FixedArray { len, .. } | Ty::FixedRows { len, .. } => (len as i128, len as i128),
            Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_) => (0, i32::MAX as i128),
            _ => (0, u32::MAX as i128),
        }
    }

    pub(crate) fn emit_havoc_vars(
        &self,
        vars: &[(usize, i128, i128)],
        hyps: &mut Vec<LinIneq>,
        oct: &mut ClosedOctagon,
        out: &mut Vec<String>,
    ) {
        if vars.is_empty() {
            return;
        }
        let mut parts = Vec::with_capacity(vars.len());
        for &(v, lo, hi) in vars {
            parts.push(format!("({v} {lo} {hi})"));
            *hyps = drop_var(v, hyps);
            hyps.extend(range_hyps(v, lo, hi));
            oct.forget(v);
            if lo <= hi {
                oct.add_range(v, lo, hi);
            }
        }
        out.push(format!("(havoc ({}))", parts.join(" ")));
    }
}

pub use laser_ir::ProofTraceSchedule as FnTraceSchedule;

/// Compute the exact per-function `FnTraceSchedule` matching `build_module_lsrw`.
pub fn build_module_trace_schedules(module: &IrModule) -> BTreeMap<FnId, FnTraceSchedule> {
    // The pack now depends on which earlier helpers have complete
    // return witnesses. Record the producer's actual choices for Pilot.
    let mut schedules = BTreeMap::new();
    serialize_module(module, "", "", Some(&mut schedules));
    schedules
}

/// Serialize `module` + synthesized cutpoint witnesses into canonical `.lsrw v1` S-expression text.
/// Returns `(lsrw_text, total_intrinsic_sites)` using module-unique `SiteId`s on `TypedIR`.
pub fn build_module_lsrw(module: &IrModule, ir_hash: &str, spec_hash: &str) -> (String, u32) {
    let (lsrw, total_sites, _) = build_module_lsrw_with_diags(module, ir_hash, spec_hash);
    (lsrw, total_sites)
}

/// Serialize `module` + synthesized cutpoint witnesses into canonical `.lsrw v1` S-expression text
/// AND populate a Rust-side `WitnessDiagTable` explaining every uncertified site/cutpoint
/// without touching `Checker.lean` or any Lean soundness proof (`LLP 0020.000 §1.2`).
pub fn build_module_lsrw_with_diags(
    module: &IrModule,
    ir_hash: &str,
    spec_hash: &str,
) -> (String, u32, WitnessDiagTable) {
    serialize_module(module, ir_hash, spec_hash, None)
}

fn serialize_module(
    module: &IrModule,
    ir_hash: &str,
    spec_hash: &str,
    mut schedules: Option<&mut BTreeMap<FnId, FnTraceSchedule>>,
) -> (String, u32, WitnessDiagTable) {
    if module.validate_k_statements().is_err() {
        // No valid witness can be serialized for an ill-formed match or projection.
        return (String::new(), 0, WitnessDiagTable::default());
    }
    // @ref LLP 0043.029.000#dependency-order — the same walk packs
    // trace variables and emits both parallel lists with original IDs.
    let Ok(order) = crate::proof_order::positions(module) else {
        return (String::new(), 0, WitnessDiagTable::default());
    };
    let mut callee_meta: BTreeMap<FnId, CalleeMeta> = module
        .functions
        .iter()
        .map(|f| {
            let mut len_max_by_idx = Vec::new();
            for (idx, &pid) in f.params.iter().enumerate() {
                let ty = f.locals[pid.0 as usize].ty;
                let max_len = match ty {
                    Ty::FixedArray { len, .. } | Ty::FixedRows { len, .. } => Some(len as i128),
                    Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_) => {
                        Some(i32::MAX as i128)
                    }
                    Ty::Slice { .. } | Ty::SlabView(_) | Ty::RowEdit(_) => Some(u32::MAX as i128),
                    _ => None,
                };
                if let Some(ml) = max_len {
                    len_max_by_idx.push((idx, ml));
                }
            }
            (
                f.id,
                CalleeMeta {
                    k: module.closed_calls,
                    serialized: false,
                    params: f.params.clone(),
                    projections: BTreeMap::new(),
                    len_max_by_idx,
                    requires: f.requires.clone(),
                    has_ensures: !f.ensures.is_empty(),
                    returns_window: f.returns_window(),
                    result_hint: None,
                    requires_complete: false,
                },
            )
        })
        .collect();

    let total_sites: u32 = collect_module_site_ids(module)
        .into_iter()
        .collect::<BTreeSet<u32>>()
        .len() as u32;

    let mut fn_irs = Vec::new();
    let mut fn_wits = Vec::new();
    let mut diag_table = WitnessDiagTable::default();

    for i in order {
        let f = &module.functions[i];
        let mut vmap = VarMap::pack(f, |id, args| {
            callee_meta.get(&id).is_some_and(|m| {
                m.earlier(id, f.id) && m.result_hint.is_some() && m.accepts_args(args)
            })
        });
        if module.closed_calls {
            vmap.pack_record_args(f, &module.records);
            vmap.pack_record_results(f, &module.records);
        }
        let lower = |vars, bounds, diags: &mut WitnessDiagTable| {
            FnWitnessBuilder::lower_function(f, &module.records, vars, &callee_meta, bounds, diags)
        };
        let mut trial = lower(vmap, Vec::new(), &mut diag_table);
        // @ref LLP 0043.023#selective-retry — a failed endpoint check
        // clears the whole mask in checkFnMask. Pay for a fresh builder
        // only then. Keep the same variable IDs and the original contract
        // mapping. The independent Lean replay decides every approval.
        if !trial.builder.missing_bounds.is_empty() {
            let bounds = std::mem::take(&mut trial.builder.missing_bounds);
            let next = lower(trial.builder.vmap.clone(), bounds, &mut WitnessDiagTable::default());
            if next.builder.missing_bounds.is_empty() && next.builder.diag_notes.iter().all(|note| {
                trial.builder.diag_notes.iter().any(|old| old.span == note.span && old.detail == note.detail)
            }) {
                trial = next;
            }
        }
        let FunctionWitness { builder: b, ir, complete, exits } = trial;
        if let Some(schedule) = &mut schedules {
            schedule.insert(f.id, FnTraceSchedule {
                tracked_locals: b.vmap.local_var.keys().copied().collect(),
                tracked_lens: b.vmap.len_var.keys().copied().collect(),
                records: b.vmap.records.clone(),
                record_result: b.vmap.record_result,
                projected_calls: b.projected_calls.clone(),
                length_calls: b.length_calls.clone(),
            });
        }
        fn_irs.push(ir);
        let cuts_s: Vec<String> = b
            .cutpoints
            .iter()
            .map(|(cid, invs)| {
                let is: Vec<String> = invs.iter().map(fmt_ineq).collect();
                format!("({cid} ({}))", is.join(" "))
            })
            .collect();
        let scs_s: Vec<String> = b
            .site_certs
            .iter()
            .map(|(sid, cs)| {
                let css: Vec<String> = cs.iter().map(fmt_cert).collect();
                format!("({sid} ({}))", css.join(" "))
            })
            .collect();
        let ccs_s: Vec<String> = b
            .cut_certs
            .iter()
            .map(|((cid, edge), cs)| {
                let css: Vec<String> = cs.iter().map(fmt_cert).collect();
                format!("({cid} {edge} ({}))", css.join(" "))
            })
            .collect();
        // Loop synthesis may roll back a suffix of witnesses. Group the
        // surviving alternatives by goal only after that process finishes.
        let mut alternatives = BTreeMap::<u32, BTreeSet<String>>::new();
        for row in &b.ens_certs {
            for (ei, proof) in row.iter().enumerate() {
                if let Some(pf) = proof {
                    alternatives.entry(ei as u32).or_default().insert(fmt_cert(pf));
                }
            }
        }
        let ecs_s: Vec<String> = alternatives.into_iter()
            .map(|(ei, proofs)| format!("({ei} ({}))", proofs.into_iter().collect::<Vec<_>>().join(" ")))
            .collect();
        let wcs_s: Vec<String> = b
            .wrap_certs
            .iter()
            .map(|(tg, (p1, p2))| format!("({tg} {} {})", fmt_cert(p1), fmt_cert(p2)))
            .collect();
        fn_wits.push(format!(
            "(fw {} ({}) ({}) ({}) ({}) ({}))",
            f.id.0,
            cuts_s.join(" "),
            scs_s.join(" "),
            ccs_s.join(" "),
            ecs_s.join(" "),
            wcs_s.join(" "),
        ));
        let complete_result = (b.vmap.record_result.is_none() && !f.returns_window()) || (0..f.ensures.len()).all(|i|
            diag_table.postconditions.get(&(f.id.0, i)).is_some_and(|goals| !goals.is_empty()));
        let result_hint = if complete && exits && complete_result { b.result_hint() } else { None };
        for (sid, rec) in b.diag_sites {
            diag_table.sites.insert((f.id.0, sid), rec);
        }
        diag_table.fn_notes.extend(b.diag_notes);
        let mut projections = b.vmap.records;
        projections.retain(|id, _| f.params.contains(id));
        let meta = callee_meta.get_mut(&f.id).unwrap();
        meta.projections = projections;
        meta.serialized = true;
        meta.requires_complete = complete;
        meta.result_hint = result_hint;
    }

    let lsrw = format!(
        "(lsrw_v1 \"{}\" \"{ir_hash}\" \"{spec_hash}\" ({}) ({}))\n",
        module.name,
        fn_irs.join(" "),
        fn_wits.join(" "),
    );
    (lsrw, total_sites, diag_table)
}

struct FunctionWitness<'a> {
    builder: FnWitnessBuilder<'a>,
    ir: String,
    complete: bool,
    exits: bool,
}

impl<'a> FnWitnessBuilder<'a> {
    fn lower_function(
        f: &'a IrFunction,
        records: &'a [RecordDef],
        vmap: VarMap,
        callee_meta: &'a BTreeMap<FnId, CalleeMeta>,
        preferred_bounds: Vec<LinIneq>,
        diag_table: &mut WitnessDiagTable,
    ) -> FunctionWitness<'a> {
        let mut next_dummy_var = vmap.n() + 1;
        let mut oct = ClosedOctagon::top(vmap.n());
        let mut entry_hyps = Vec::new();
        let mut params_s = Vec::new();
        let mut lparams_s = Vec::new();

        // @ref LLP 0046.047.004#revision — expand in place. Source
        // indices still drive len_max_by_idx and contract substitution.
        for &pid in &f.params {
            let l = &f.locals[pid.0 as usize];
            if let Some(plan) = vmap.records.get(&pid) {
                for (index, &ty) in plan.fields.iter().enumerate() {
                    let v = plan.first + index;
                    params_s.push(format!("({v} {})", scalar_tag_lean(ty)));
                    let (lo, hi) = ty.bounds().unwrap();
                    oct.add_range(v, lo, hi);
                    entry_hyps.extend(var_range_hyps(v, ty));
                }
                continue;
            }
            if let Some(&v) = vmap.local_var.get(&pid) {
                if let Ty::Scalar(sc) = l.ty {
                    params_s.push(format!("({v} {})", scalar_tag_lean(sc)));
                    if let Some((lo, hi)) = sc.bounds() {
                        oct.add_range(v, lo, hi);
                    }
                    entry_hyps.extend(var_range_hyps(v, sc));
                } else {
                    let dv = next_dummy_var;
                    next_dummy_var += 1;
                    params_s.push(format!("({dv} u32)"));
                    entry_hyps.extend(var_range_hyps(dv, ScalarTy::U32));
                }
            } else if let Some(&lv) = vmap.len_var.get(&pid) {
                params_s.push(format!("({lv} u32)"));
                entry_hyps.extend(var_range_hyps(lv, ScalarTy::U32));
            } else {
                let dv = next_dummy_var;
                next_dummy_var += 1;
                params_s.push(format!("({dv} u32)"));
                entry_hyps.extend(var_range_hyps(dv, ScalarTy::U32));
            }
        }
        for &pid in &f.params {
            let l = &f.locals[pid.0 as usize];
            if let Some(&lv) = vmap.len_var.get(&pid) {
                let max_len = match l.ty {
                    Ty::FixedArray { len, .. } | Ty::FixedRows { len, .. } => len as i128,
                    Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_) => {
                        i32::MAX as i128
                    }
                    _ => u32::MAX as i128,
                };
                lparams_s.push(format!("({lv} {max_len})"));
                if let Ty::FixedArray { len, .. } | Ty::FixedRows { len, .. } = l.ty {
                    oct.add_range(lv, len as i128, len as i128);
                } else {
                    oct.add_range(lv, 0, max_len);
                }
                entry_hyps.extend(len_range_hyps(lv, max_len));
            }
        }
        for req in &f.requires {
            assume_cond(&mut oct, req, true, &vmap);
        }

        let local_names: BTreeMap<LocalId, String> = f
            .locals
            .iter()
            .map(|l| (l.id, vmap.display_name(l).to_owned()))
            .collect();
        let cut_vars = vmap.n();
        let mut b = FnWitnessBuilder {
            records,
            f,
            vmap,
            cut_vars,
            needs_full_ranges: false,
            next_cut: 0,
            next_sentinel_var: next_dummy_var,
            sentinel_len_vars: BTreeMap::new(),
            sentinel_iv_vars: BTreeMap::new(),
            cutpoints: Vec::new(),
            site_certs: Vec::new(),
            cut_certs: Vec::new(),
            ens_goals: Vec::new(),
            ens_certs: Vec::new(),
            wrap_certs: Vec::new(),
            callee_meta,
            local_names,
            diag_sites: BTreeMap::new(),
            diag_notes: Vec::new(),
            missing_bounds: Vec::new(),
            preferred_bounds,
            nonlinear_guard_hint: None,
            projected_calls: BTreeSet::new(),
            length_calls: BTreeSet::new(),
            builtin_tmp_bounds: BTreeMap::new(),
            active_user_invs: Vec::new(),
            substitutions: Default::default(),
        };
        let mut reqs_s = Vec::new();
        let mut complete = true;
        for req in &f.requires {
            // A weaker entry assumption is conservative inside this body,
            // but must never be enough to discharge an incoming call.
            let goals = b.requires_goals(req).unwrap_or_else(|| {
                complete = false;
                b.cond_to_hyps(req, true)
            });
            for h in goals {
                reqs_s.push(fmt_ineq(&h));
                entry_hyps.push(h);
            }
        }
        // @ref LLP 0018.000#11-step-40--closing-both-verifier-bug-classes--compiler-seams-structurally — a
        // source equality has multiple CheckIr goals. Use the same indices at
        // returns and when attributing the checked results to a source clause.
        for (index, ens) in f.ensures.iter().enumerate() {
            let start = b.ens_goals.len();
            if let Some(goals) = b.ensures_goals(ens) {
                b.ens_goals.extend(goals);
            }
            diag_table.postconditions.insert((f.id.0, index), start..b.ens_goals.len());
        }
        let enss_s: Vec<_> = b.ens_goals.iter().map(fmt_ineq).collect();

        let mut body_stmts = Vec::new();
        for l in &f.locals {
            if let Ty::FixedArray { len, .. } | Ty::FixedRows { len, .. } = l.ty {
                if let Some(&lv) = b.vmap.len_var.get(&l.id) {
                    oct.add_range(lv, len as i128, len as i128);
                    body_stmts.push(format!("(flen {lv} {len})"));
                    entry_hyps = drop_var(lv, &entry_hyps);
                    entry_hyps.push(LinIneq::from_terms([(lv, 1)], len as i128));
                    entry_hyps.push(LinIneq::from_terms([(lv, -1)], -(len as i128)));
                }
            }
        }
        let init_tag = (body_stmts.len() as u32) * 100;
        let (b, body, exits) = b.serialize_body(entry_hyps, oct, init_tag, diag_table);
        body_stmts.extend(body);

        let ret_ty_s = match f.ret_ty {
            Ty::Record(r) if b.vmap.record_result == Some(r) => "u32",
            Ty::Slice { .. } if f.returns_window() => "u32",
            Ty::Scalar(sc) if sc != ScalarTy::Unit && sc != ScalarTy::Bool => scalar_tag_lean(sc),
            _ => "_",
        };
        let rv_s = b.vmap.result_var.map(|v| v.to_string()).unwrap_or_else(|| "_".into());
        let ir = format!(
            "(fn \"{}\" {} ({}) ({}) {ret_ty_s} {rv_s} ({}) ({}) ({}))",
            f.name,
            f.id.0,
            params_s.join(" "),
            lparams_s.join(" "),
            reqs_s.join(" "),
            enss_s.join(" "),
            body_stmts.join(" "),
        );
        FunctionWitness { builder: b, ir, complete, exits }
    }
}

#[cfg(test)]
#[path = "witness_tests.rs"]
mod tests;
