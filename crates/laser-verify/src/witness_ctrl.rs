//! Loop (`ForCounted`, `While`) and `Call` witness lowering split cleanly out of
//! `witness_stmt.rs` (`LLP 0030.000` Step 15.0, zero behavioral change).
//!
//! @ref LLP 0030.000#summary — Step 15.0 witness_ctrl.rs split

use std::collections::BTreeMap;

use laser_ir::*;
use laser_syntax::{BinOp, ParamMode, Span};

use crate::cert_extract::{extract_proof_cert, Prover};
use crate::domain_ops::{
    assume_cond, collect_modified_vars, eval_interval, expr_as_var, reseed_var_type_bounds,
};
use crate::farkas::LinIneq;
use crate::lean_diag::{bound_context, format_lin_ineq, summarize_hyps, LeanRejectReason};
use crate::lean_mask::{
    drop_var, range_hyps, scalar_tag_lean, shift_var_in_ineq, var_range_hyps,
};
use crate::octagon::{ClosedOctagon, UnclosedOctagon};
use crate::witness::{FnWitnessBuilder, LinExprLocal};

// @ref LLP 0034.007#source-contract-verdicts — these are proof candidates,
// never declarations to trust. The existing Lean call rule checks the entire
// post-call cut against only the callee goals it has already certified.
pub(crate) struct ResultHint {
    result: usize,
    params: BTreeMap<usize, ResultInput>,
    goals: Vec<LinIneq>,
}

// @ref LLP 0048.000#revision — a goal can relate the returned
// field to a particular input field. Carry the declaration index.
struct ResultInput {
    arg: usize,
    ty: ScalarTy,
    field: Option<(RecordId, u32)>,
}

impl<'a> FnWitnessBuilder<'a> {
    // @ref LLP 0043.024#retry-evidence — the shared certificate cites
    // positions. Both branches or all loop edges still have to prove each
    // candidate. Keep stronger facts in their original relative order.
    pub(crate) fn prefer_loop_bounds(&self, facts: &mut Vec<LinIneq>) {
        if !self.preferred_bounds.is_empty() {
            facts.retain(|h| !self.preferred_bounds.contains(h));
            facts.splice(..0, self.preferred_bounds.iter().cloned());
        }
    }

    pub(crate) fn result_hint(&self) -> Option<ResultHint> {
        let result = self.vmap.result_var?;
        // Fail and tail calls lower to (ret _) and invalidate all return
        // guarantees. Exclude incomplete control flow and mutable inputs.
        if self.f.facets.raw || self.f.facets.fail_sum.is_some()
            || !self.diag_notes.is_empty()
            || !self.ens_goals.iter().any(|g| g.coeffs.contains_key(&result))
            || self.ens_certs.is_empty()
            || self.vmap.record_result.is_some() && self.vmap.record_exits != self.ens_certs.len()
            || self.ens_certs.iter().any(|row| {
                row.len() != self.ens_goals.len() || row.iter().any(Option::is_none)
            })
        {
            return None;
        }
        let mut params = BTreeMap::new();
        for (i, id) in self.f.params.iter().enumerate() {
            let local = &self.f.locals[id.0 as usize];
            if local.mode != ParamMode::In {
                return None;
            }
            if let (Some(&v), Ty::Scalar(ty)) = (self.vmap.local_var.get(id), local.ty) {
                params.insert(v, ResultInput { arg: i, ty, field: None });
            } else if let Some(&v) = self.vmap.len_var.get(id) {
                params.insert(v, ResultInput { arg: i, ty: ScalarTy::U32, field: None });
            } else if let Some(plan) = self.vmap.records.get(id) {
                for (j, &ty) in plan.fields.iter().enumerate() {
                    params.insert(plan.first + j, ResultInput {
                        arg: i, ty, field: Some((plan.record, j as u32)),
                    });
                }
            }
        }
        if collect_modified_vars(&self.f.body, &self.vmap).iter().any(|v| params.contains_key(v)) {
            return None;
        }
        Some(ResultHint { result, params, goals: self.ens_goals.clone() })
    }

    // Translate the exact serialized goals in order. A caller and callee
    // can assign entirely different variable numbers to the same parameter.
    fn call_facts(
        &self, hint: &ResultHint, dst: usize, args: &[(ParamMode, PureExpr)], hyps: &[LinIneq],
    ) -> Option<Vec<LinIneq>> {
        if args.iter().any(|(mode, a)| *mode != ParamMode::In || self.expr_mentions_var(a, dst)) {
            return None;
        }
        let mut facts = Vec::new();
        for goal in &hint.goals {
            let mut terms = Vec::new();
            let mut rhs = goal.rhs;
            for (&v, &k) in &goal.coeffs {
                if v == hint.result {
                    terms.push((dst, k));
                    continue;
                }
                let &ResultInput { arg: i, ty, field } = hint.params.get(&v)?;
                let (_, arg) = args.get(i)?;
                let projected;
                let value = match (field, arg) {
                    (Some((record, j)), PureExpr::RecordLit { record: r, fields, .. })
                        if record == *r => fields.get(j as usize)?,
                    (Some((record, field_idx)), PureExpr::Local(_, Ty::Record(r), span))
                        if record == *r => {
                        projected = PureExpr::FieldGet {
                            base: Box::new(arg.clone()), record, field_idx,
                            ty: Ty::Scalar(ty), span: *span,
                        };
                        &projected
                    }
                    (Some(_), _) => return None,
                    (None, PureExpr::Local(id, _, span)) if self.vmap.len_var.contains_key(id) => {
                        projected = PureExpr::SliceLen { slice: *id, span: *span };
                        &projected
                    }
                    (None, other) => match other.constant_slice_len() {
                        Some(n) => {
                            projected = PureExpr::Int(n.into(), Ty::Scalar(ScalarTy::U32), other.span());
                            &projected
                        }
                        None => other,
                    },
                };
                if !self.expr_value_fits_ty(hyps, ty, value) {
                    return None;
                }
                let actual = self.linearize_exact(value)?;
                rhs = rhs.checked_sub(k.checked_mul(actual.c)?)?;
                for (var, coef) in actual.terms {
                    terms.push((var, k.checked_mul(coef)?));
                }
            }
            facts.push(LinIneq::from_terms(terms, rhs));
        }
        Some(facts)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ser_for_counted(
        &mut self,
        iv: LocalId,
        start: &PureExpr,
        end: &PureExpr,
        invariants: &[PureExpr],
        body: &[IrStmt],
        span: Span,
        hyps: &mut Vec<LinIneq>,
        oct: &mut ClosedOctagon,
        tag: u32,
        out: &mut Vec<String>,
    ) {
        // Lean checks `exprValueFitsTy hyps ivTy endE` on `ForCounted`.
        self.needs_full_ranges = true;
        let (iv_v, iv_tracked) = self.resolve_iv_var(iv);
        let iv_ty = match self.f.locals[iv.0 as usize].ty { Ty::Scalar(sc) => sc, _ => ScalarTy::U32 };
        // @ref LLP 0043.023#selective-retry — mirror the direct range
        // test at loop entry, before assignment to the new binder.
        let endpoint = match end {
            PureExpr::Local(id, ..) => Some((*id, "")),
            PureExpr::SliceLen { slice, .. } => Some((*slice, ".len")),
            PureExpr::ContainerLen { container, .. } => Some((*container, ".len")),
            _ => None,
        };
        // @ref LLP 0043.029.001#ambiguous-replies — these untracked
        // endpoints serialize as opaque. Even without a checker verdict
        // we know they cannot meet forCounted's exact endpoint rule.
        let opaque_end = matches!(end, PureExpr::FieldGet { .. })
            || (endpoint.is_some() && expr_as_var(end, &self.vmap).is_none());
        if opaque_end && self.callee_meta.get(&self.f.id).is_some_and(|m| m.k)
        {
            self.record_fn_note(
                span,
                LeanRejectReason::CutpointFail,
                "the counted loop endpoint has no tracked proof variable".into(),
                "Bind the endpoint to a tracked scalar or isolate the loop in a helper.".into(),
            );
        }
        if let Some((id, suffix)) = endpoint
            && let Some(v) = expr_as_var(end, &self.vmap)
            && !self.expr_value_fits_ty(hyps, iv_ty, end)
        {
            for h in var_range_hyps(v, iv_ty) {
                if !self.missing_bounds.contains(&h) {
                    self.missing_bounds.push(h);
                }
            }
            let name = self.vmap.display_name(&self.f.locals[id.0 as usize]);
            self.record_fn_note(
                span,
                LeanRejectReason::CutpointFail,
                format!("counted loop entry lacks a direct range proof for endpoint `{name}{suffix}`"),
                "Check the endpoint bounds on each incoming path, including early exits.".into(),
            );
        }
        let ss = self.ser_cexpr(start, hyps);
        let es = self.ser_cexpr(end, hyps);
        let hcut = self.alloc_cut();
        let ecut = self.alloc_cut();

        let entry_hyps = self.apply_assign_hyps(hyps, iv_v, iv_ty, start, tag);
        let mut entry_oct = oct.clone();
        if iv_tracked {
            self.step_oct_assign(iv_v, start, &mut entry_oct);
        }

        let loop_oct = if iv_tracked {
            self.compute_for_head_oct(&entry_oct, iv_v, start, end, invariants, body)
        } else {
            entry_oct.clone()
        };
        let mut head_invs = self.extract_cut_invs(&loop_oct);
        let mut prove_entry = Prover::new(&entry_hyps);
        let mut capacities = Vec::new();
        self.propose_capacity(&mut capacities, &entry_hyps);
        let previous = self.preferred_bounds.len();
        let counter = if iv_tracked && iv_ty == ScalarTy::U32 && !capacities.is_empty() {
            self.output_bound(iv_v, start, end, body, &capacities, &mut prove_entry)
        } else {
            None
        };
        // @ref LLP 0043.025.009#revised-limits — an early continue
        // and a later one must be able to cite the same positions.
        if let Some((bound, projected)) = &counter {
            // The first continue can precede any join. The strict loop
            // guard then has no common position with later jumps. Try
            // the weaker exit bound at the head as well, by induction.
            for h in std::iter::once(bound).chain(projected).chain(&capacities) {
                if !self.preferred_bounds.contains(h) {
                    self.preferred_bounds.push(h.clone());
                }
            }
        }
        self.prefer_loop_bounds(&mut head_invs);
        crate::stride::propose_bounds(&mut head_invs, &entry_hyps);
        if counter.is_none() {
            for h in capacities {
                if !head_invs.contains(&h) {
                    head_invs.push(h);
                }
            }
        }
        let mut dropped_user_invs = Vec::new();
        let mut user_loop_invs = Vec::new();
        for inv_expr in invariants {
            for ih in self.cond_to_hyps(inv_expr, true) {
                if prove_entry.prove(&ih).is_none() {
                    dropped_user_invs.push(format_lin_ineq(&ih, &self.vmap, &self.local_names));
                } else {
                    if !head_invs.contains(&ih) {
                        head_invs.push(ih.clone());
                    }
                    user_loop_invs.push(ih);
                }
            }
        }
        head_invs.retain(|inv| prove_entry.prove(inv).is_some());
        // @ref LLP 0043.015.001#narrow-the-search — a tighter octagon
        // bound may itself fail on entry. Preserve the ceiling for a later
        // loop only as an ordinary candidate, still checked on every edge.
        for (&id, &v) in &self.vmap.len_var {
            let bounds = |h: &LinIneq| {
                h.coeffs.len() == 1 && h.coeffs.get(&v) == Some(&1) && h.rhs <= i128::from(u32::MAX)
            };
            if matches!(self.f.locals[id.0 as usize].ty, Ty::Slice { .. })
                && !loop_oct.is_bottom()
                && entry_hyps.iter().any(bounds)
                && !head_invs.iter().any(bounds)
            {
                head_invs.push(LinIneq::from_terms([(v, 1)], i128::from(u32::MAX)));
            }
        }
        if !dropped_user_invs.is_empty() {
            self.record_fn_note(
                span,
                LeanRejectReason::CutpointFail,
                format!("`for` loop invariant not proved on entry: {}", dropped_user_invs.join(", ")),
                "Ensure every `invariant` holds immediately on loop entry (before iteration 0).".into(),
            );
        }
        // Carry declared multi-variable loop invariants (and their `iv`-shifted back-edge forms,
        // e.g. `path_off + path_len <= pos + 1`) across inner `If` joins (`LLP 0032.000` Step 17.1 D1)!
        let prev_user_invs_len = self.active_user_invs.len();
        for uinv in &user_loop_invs {
            if !self.active_user_invs.contains(uinv) {
                self.active_user_invs.push(uinv.clone());
            }
            if iv_tracked {
                let shifted = shift_var_in_ineq(iv_v, -1, uinv);
                if !self.active_user_invs.contains(&shifted) {
                    self.active_user_invs.push(shifted);
                }
            }
        }
        let declared = self.active_user_invs.len();
        let guard_expr = PureExpr::Binary {
            op: BinOp::Lt,
            lhs: Box::new(PureExpr::Local(iv, Ty::Scalar(iv_ty), start.span())),
            rhs: Box::new(end.clone()),
            ty: Ty::Scalar(ScalarTy::Bool),
            unchecked: false,
            site_id: 0,
            span: start.span(),
        };
        // @ref LLP 0043.022#use-the-serialized-binder — the checker sees
        // the loop's binder even if ordinary reads of iv are opaque.
        let binder = LinExprLocal { terms: vec![(iv_v, 1)], c: 0 };
        let limit = self.linearize_exact(end);
        let guard = limit.as_ref().map(|e| LinExprLocal::mk_le(&binder, e, -1));

        let mut kept_head = head_invs;
        let mut saved_break_hyps = Vec::new();
        let mut saved_cont_hyps = Vec::new();
        let (b_stmts, c_entry, c_back, c_cont) = loop {
            let (sc0, cp0, sct0, cct0, ec0, wc0, dn0) = (
                self.next_cut, self.cutpoints.len(), self.site_certs.len(),
                self.cut_certs.len(), self.ens_certs.len(), self.wrap_certs.len(),
                self.diag_notes.len(),
            );
            let missing = self.missing_bounds.len();
            saved_break_hyps.clear();
            saved_cont_hyps.clear();
            let mut body_hyps = kept_head.clone();
            body_hyps.extend(guard.clone());
            // Forget abandoned trials before serializing the body again.
            // A join following an increment may need the weaker form.
            self.active_user_invs.truncate(declared);
            if let Some((bound, _)) = &counter && kept_head.contains(bound) {
                self.active_user_invs.push(shift_var_in_ineq(iv_v, -1, bound));
            }
            let mut body_oct = loop_oct.clone();
            assume_cond(&mut body_oct, &guard_expr, true, &self.vmap);
            let bs = self.ser_stmts_with_exits(
                body, &mut body_hyps, &mut body_oct, Some(ecut), Some(hcut),
                Some((iv_v, iv_ty, 1)), hcut * 100_000 + 10_000,
                &mut saved_break_hyps, &mut saved_cont_hyps,
            );
            let mut back_hyps: Vec<LinIneq> = body_hyps.iter().map(|h| shift_var_in_ineq(iv_v, 1, h)).collect();
            back_hyps.extend(var_range_hyps(iv_v, iv_ty));
            let (mut next_kept, mut ce, mut cb, mut cc_certs) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            let mut prove_back = Prover::new(&back_hyps);
            for inv in &kept_head {
                if let (Some(pe), Some(pb)) = (prove_entry.prove(inv), prove_back.prove(inv)) {
                    if saved_cont_hyps.is_empty() {
                        next_kept.push(inv.clone()); ce.push(pe); cb.push(pb);
                    } else if let Some(pc0) = extract_proof_cert(&saved_cont_hyps[0], inv) {
                        if saved_cont_hyps[1..].iter().all(|ch| pc0.verify(ch, inv)) {
                            next_kept.push(inv.clone()); ce.push(pe); cb.push(pb); cc_certs.push(pc0);
                        }
                    }
                }
            }
            if next_kept.len() == kept_head.len() { break (bs, ce, cb, cc_certs); }
            self.next_cut = sc0; self.cutpoints.truncate(cp0);
            self.site_certs.truncate(sct0); self.cut_certs.truncate(cct0);
            self.ens_certs.truncate(ec0); self.wrap_certs.truncate(wc0);
            self.diag_notes.truncate(dn0);
            self.missing_bounds.truncate(missing);
            kept_head = next_kept;
            if counter.is_some() {
                let proposed = self.preferred_bounds.split_off(previous);
                self.preferred_bounds.extend(proposed.into_iter().filter(|h| kept_head.contains(h)));
            }
        };
        self.active_user_invs.truncate(prev_user_invs_len);
        for inv_expr in invariants {
            for ih in self.cond_to_hyps(inv_expr, true) {
                if !kept_head.contains(&ih) && prove_entry.prove(&ih).is_some() {
                    self.record_fn_note(
                        span,
                        LeanRejectReason::CutpointFail,
                        format!("`for` loop invariant `{}` not inductive across back-edge/continue", format_lin_ineq(&ih, &self.vmap, &self.local_names)),
                        "Ensure the invariant is preserved by every path through the loop body (and any `continue`).".into(),
                    );
                }
            }
        }
        self.preferred_bounds.truncate(previous);
        let projected = counter.and_then(|(bound, exit)| {
            exit.filter(|h| kept_head.contains(&bound) && !kept_head.contains(h))
        });
        let mut norm_exit = kept_head.clone();
        norm_exit.extend(limit.as_ref().map(|e| LinExprLocal::mk_le(e, &binder, 0)));
        let mut exit_invs = Vec::new();
        let mut c_exit = Vec::new();
        let mut prove_exit = Prover::new(&norm_exit);
        let mut prove_breaks: Vec<Prover<'_>> = saved_break_hyps.iter().map(|bh| Prover::new(bh)).collect();
        for inv in kept_head.iter().chain(&projected) {
            if let Some(pn) = prove_exit.prove(inv) {
                if prove_breaks.iter_mut().all(|pb| pb.prove(inv).is_some()) {
                    exit_invs.push(inv.clone()); c_exit.push(pn);
                }
            }
        }
        let c_brk = if saved_break_hyps.len() > 1 {
            let mut u_invs = Vec::new();
            let mut u_norm = Vec::new();
            let mut u_brk = Vec::new();
            for (inv, pn) in exit_invs.into_iter().zip(c_exit.into_iter()) {
                if let Some(pb0) = extract_proof_cert(&saved_break_hyps[0], &inv) {
                    if saved_break_hyps[1..].iter().all(|bh| pb0.verify(bh, &inv)) {
                        u_invs.push(inv); u_norm.push(pn); u_brk.push(pb0);
                    }
                }
            }
            exit_invs = u_invs; c_exit = u_norm; u_brk
        } else if let Some(bh0) = saved_break_hyps.first() {
            self.prove_goals(bh0, &exit_invs)
        } else {
            vec![]
        };
        self.cutpoints.push((hcut, kept_head));
        self.cut_certs.push(((hcut, 0), c_entry));
        self.cut_certs.push(((hcut, 1), c_back));
        self.cut_certs.push(((hcut, 2), c_cont));
        self.cutpoints.push((ecut, exit_invs.clone()));
        self.cut_certs.push(((ecut, 0), c_exit));
        self.cut_certs.push(((ecut, 1), c_brk));
        *hyps = exit_invs;
        *oct = loop_oct;
        assume_cond(oct, &guard_expr, false, &self.vmap);
        out.push(format!(
            "(for {iv_v} {} {ss} {es} {hcut} ({}) {ecut})",
            scalar_tag_lean(iv_ty),
            b_stmts.join(" ")
        ));
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ser_while(
        &mut self,
        cond: &PureExpr,
        invariants: &[PureExpr],
        body: &[IrStmt],
        span: Span,
        hyps: &mut Vec<LinIneq>,
        oct: &mut ClosedOctagon,
        out: &mut Vec<String>,
    ) {
        self.needs_full_ranges |= !invariants.is_empty();
        let hcut = self.alloc_cut();
        let ecut = self.alloc_cut();
        let prev_guard_hint = self.nonlinear_guard_hint.clone();
        self.detect_nonlinear_guard(cond);
        let loop_oct = self.compute_while_head_oct(oct, cond, invariants, body);
        let mut head_invs = self.cut_candidates(&loop_oct);
        crate::stride::propose_bounds(&mut head_invs, hyps);
        let mut prove_entry = Prover::new(hyps);
        let mut dropped_entry_invs = Vec::new();
        let mut user_loop_invs = Vec::new();
        for inv_expr in invariants {
            for ih in self.cond_to_hyps(inv_expr, true) {
                if prove_entry.prove(&ih).is_none() {
                    dropped_entry_invs.push(format_lin_ineq(&ih, &self.vmap, &self.local_names));
                } else {
                    if !head_invs.contains(&ih) {
                        head_invs.push(ih.clone());
                    }
                    user_loop_invs.push(ih);
                }
            }
        }
        head_invs.retain(|inv| prove_entry.prove(inv).is_some());
        if !dropped_entry_invs.is_empty() {
            self.record_fn_note(
                span,
                LeanRejectReason::CutpointFail,
                format!("`while` loop invariant not proved on entry: {}", dropped_entry_invs.join(", ")),
                "Ensure every `invariant` holds before entering the `while` loop.".into(),
            );
        }
        let prev_user_invs_len = self.active_user_invs.len();
        for uinv in &user_loop_invs {
            if !self.active_user_invs.contains(uinv) {
                self.active_user_invs.push(uinv.clone());
            }
        }

        let mut saved_break_hyps = Vec::new();
        let mut saved_cont_hyps = Vec::new();
        let mut kept_head = head_invs;
        let mut cs;
        let (b_stmts, c_entry, c_back, c_cont) = loop {
            let (sc0, cp0, sct0, cct0, ec0, wc0, dn0) = (
                self.next_cut, self.cutpoints.len(), self.site_certs.len(),
                self.cut_certs.len(), self.ens_certs.len(), self.wrap_certs.len(),
                self.diag_notes.len(),
            );
            let missing = self.missing_bounds.len();
            saved_break_hyps.clear();
            saved_cont_hyps.clear();
            cs = self.ser_cond(cond, &kept_head);
            let mut body_hyps = kept_head.clone();
            body_hyps.extend(self.cond_to_hyps_in(cond, true, &kept_head));
            let mut body_oct = loop_oct.clone();
            assume_cond(&mut body_oct, cond, true, &self.vmap);
            let bs = self.ser_stmts_with_exits(
                body, &mut body_hyps, &mut body_oct, Some(ecut), Some(hcut),
                None, hcut * 100_000 + 10_000,
                &mut saved_break_hyps, &mut saved_cont_hyps,
            );
            let (mut next_kept, mut ce, mut cb, mut cc_certs) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            let mut prove_body = Prover::new(&body_hyps);
            for inv in &kept_head {
                if let (Some(pe), Some(pb)) = (prove_entry.prove(inv), prove_body.prove(inv)) {
                    if saved_cont_hyps.is_empty() {
                        next_kept.push(inv.clone()); ce.push(pe); cb.push(pb);
                    } else if let Some(pc0) = extract_proof_cert(&saved_cont_hyps[0], inv) {
                        if saved_cont_hyps[1..].iter().all(|ch| pc0.verify(ch, inv)) {
                            next_kept.push(inv.clone()); ce.push(pe); cb.push(pb); cc_certs.push(pc0);
                        }
                    }
                }
            }
            if next_kept.len() == kept_head.len() { break (bs, ce, cb, cc_certs); }
            self.next_cut = sc0; self.cutpoints.truncate(cp0);
            self.site_certs.truncate(sct0); self.cut_certs.truncate(cct0);
            self.ens_certs.truncate(ec0); self.wrap_certs.truncate(wc0);
            self.diag_notes.truncate(dn0);
            self.missing_bounds.truncate(missing);
            kept_head = next_kept;
        };
        self.active_user_invs.truncate(prev_user_invs_len);
        for inv_expr in invariants {
            for ih in self.cond_to_hyps(inv_expr, true) {
                if !kept_head.contains(&ih) && prove_entry.prove(&ih).is_some() {
                    self.record_fn_note(
                        span,
                        LeanRejectReason::CutpointFail,
                        format!("`while` loop invariant `{}` not inductive across back-edge/continue", format_lin_ineq(&ih, &self.vmap, &self.local_names)),
                        "Strengthen or fix the `while` loop `invariant` so it holds after every iteration and `continue`.".into(),
                    );
                }
            }
        }
        self.nonlinear_guard_hint = prev_guard_hint;
        let mut norm_exit = kept_head.clone();
        norm_exit.extend(self.cond_to_hyps_in(cond, false, &kept_head));
        let mut exit_invs = Vec::new();
        let mut c_exit_norm = Vec::new();
        let mut prove_exit = Prover::new(&norm_exit);
        let mut prove_breaks: Vec<Prover<'_>> = saved_break_hyps.iter().map(|bh| Prover::new(bh)).collect();
        for inv in &kept_head {
            if let Some(pn) = prove_exit.prove(inv) {
                if prove_breaks.iter_mut().all(|pb| pb.prove(inv).is_some()) {
                    exit_invs.push(inv.clone());
                    c_exit_norm.push(pn);
                }
            }
        }
        let c_brk = if saved_break_hyps.len() > 1 {
            let mut uniform_invs = Vec::new();
            let mut uniform_norm = Vec::new();
            let mut uniform_brk = Vec::new();
            for (inv, pn) in exit_invs.into_iter().zip(c_exit_norm.into_iter()) {
                if let Some(pb0) = extract_proof_cert(&saved_break_hyps[0], &inv) {
                    if saved_break_hyps[1..].iter().all(|bh| pb0.verify(bh, &inv)) {
                        uniform_invs.push(inv);
                        uniform_norm.push(pn);
                        uniform_brk.push(pb0);
                    }
                }
            }
            exit_invs = uniform_invs;
            c_exit_norm = uniform_norm;
            uniform_brk
        } else if let Some(bh0) = saved_break_hyps.first() {
            self.prove_goals(bh0, &exit_invs)
        } else {
            vec![]
        };

        self.cutpoints.push((hcut, kept_head));
        self.cut_certs.push(((hcut, 0), c_entry));
        self.cut_certs.push(((hcut, 1), c_back));
        self.cut_certs.push(((hcut, 2), c_cont));
        self.cutpoints.push((ecut, exit_invs.clone()));
        self.cut_certs.push(((ecut, 0), c_exit_norm));
        self.cut_certs.push(((ecut, 1), c_brk));
        *hyps = exit_invs;
        *oct = loop_oct;
        assume_cond(oct, cond, false, &self.vmap);
        out.push(format!("(while {cs} {hcut} ({}) {ecut})", b_stmts.join(" ")));
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ser_call(
        &mut self,
        dst: Option<LocalId>,
        callee: FnId,
        args: &[(ParamMode, PureExpr)],
        sid: u32,
        span: Span,
        hyps: &mut Vec<LinIneq>,
        oct: &mut ClosedOctagon,
        out: &mut Vec<String>,
    ) {
        let pcut = self.alloc_cut();
        // @ref LLP 0034.007#source-contract-verdicts — an empty list of
        // goals can mean an unsupported precondition, not unconditional
        // permission to call. Keep such a site opaque and runtime checked.
        // @ref LLP 0043.029.000#cycles — only a previously serialized
        // K function may be referenced, even with an empty contract.
        let target = self.callee_meta.get(&callee);
        let k = target.is_some_and(|m| m.k);
        let earlier = target.is_some_and(|m| m.earlier(callee, self.f.id));
        let callee_is_known = earlier && target.is_some_and(|m| m.requires_complete && m.accepts_args(args));
        let arg_strs = self.call_operands(callee, args, sid, callee_is_known, hyps);
        let mut entry_proved = false;
        let mut missing_call_goal = None;
        if let Some(meta) = target {
            // Mirror `Checker.lean:358,394-404,540-554` (`substIneq` + `calleeLenParamGoals`):
            // callees with contracts OR constrained container params (`Arena`/`Pool`/`FixedArray`)
            // check argument range hyps in Lean!
            self.needs_full_ranges |= !meta.requires.is_empty()
                || meta.has_ensures
                || meta.len_max_by_idx.iter().any(|&(_, ml)| ml < u32::MAX as i128);
            let mut req_certs = Vec::new();
            let mut all_ok = true;
            // 1. Prove `calleeLenParamGoals` (for any `maxLen < u32::MAX`) FIRST!
            for &(p_idx, max_len) in &meta.len_max_by_idx {
                if max_len < u32::MAX as i128 {
                    if let Some((_, a)) = args.get(p_idx) {
                        let arg_lin = if let PureExpr::Local(lid, _, _) = a {
                            self.vmap.len_var.get(lid).map(|&lv| LinExprLocal { terms: vec![(lv, 1)], c: 0 })
                        } else {
                            self.linearize_exact(a)
                        };
                        if let Some(al) = arg_lin {
                            let g = LinExprLocal::mk_le(&al, &LinExprLocal { terms: vec![], c: max_len }, 0);
                            if let Some(pf) = extract_proof_cert(hyps, &g) {
                                req_certs.push(pf);
                            } else {
                                if missing_call_goal.is_none() {
                                    missing_call_goal = Some(g);
                                }
                                all_ok = false;
                            }
                        } else {
                            all_ok = false;
                        }
                    } else {
                        all_ok = false;
                    }
                }
            }
            // 2. Prove substituted callee `requires:`!
            for req in &meta.requires {
                if let Some(mut sub) = crate::contracts::subst_contract_args(req, &meta.params, args) {
                    if !meta.projections.is_empty() {
                        crate::record_args::select_actual_fields(&mut sub);
                    }
                    let Some(goals) = self.requires_goals(&sub) else {
                        all_ok = false;
                        continue;
                    };
                    for g in goals {
                        if let Some(pf) = extract_proof_cert(hyps, &g)
                            .or_else(|| self.prove_extent(hyps, &g))
                        {
                            req_certs.push(pf);
                        } else {
                            if missing_call_goal.is_none() {
                                missing_call_goal = Some(g);
                            }
                            all_ok = false;
                        }
                    }
                } else {
                    all_ok = false;
                }
            }
            if callee_is_known && all_ok {
                entry_proved = true;
                self.site_certs.push((sid, req_certs));
                self.record_site_diag(
                    sid, "call_requires", span, true, None,
                    "callee preconditions proved".into(), String::new(),
                );
            } else if callee_is_known {
                let (goal_s, facts_s) = match missing_call_goal {
                    Some(g) => (
                        format_lin_ineq(&g, &self.vmap, &self.local_names),
                        bound_context(hyps, &g, &self.vmap, &self.local_names),
                    ),
                    None => (
                        "callee requires clause".into(),
                        summarize_hyps(hyps, &self.vmap, &self.local_names, 6),
                    ),
                };
                self.record_site_diag(
                    sid, "call_requires", span, false, Some(LeanRejectReason::CertMissing),
                    format!("cannot prove callee precondition `{goal_s}` from selected facts: {facts_s}"),
                    format!("Establish `{goal_s}` before this call."),
                );
            }
        }
        if !callee_is_known {
            if callee == self.f.id {
                let reason = if k { LeanRejectReason::DirectRecursion }
                    else { LeanRejectReason::RecursiveOrForwardCall };
                self.record_fn_note(
                    span,
                    reason,
                    format!("function `{}` makes a direct recursive call (rejected fail-closed by Lean acyclic call checker)", self.f.name),
                    "Rewrite recursion as a bounded `for`/`while` loop so Lean can certify sites.".into(),
                );
                self.record_site_diag(
                    sid, "call_requires", span, false, Some(reason),
                    format!("recursive call in `{}` rejected fail-closed by Lean acyclic checker", self.f.name),
                    "Eliminate recursion (use a bounded loop) so Lean can certify this function.".into(),
                );
            } else if earlier {
                self.record_site_diag(
                    sid, "call_requires", span, false, Some(LeanRejectReason::ConservativeOp),
                    "callee precondition is outside the exact linear fragment".into(),
                    "Keep the runtime check or express the precondition as linear comparisons.".into(),
                );
            } else if k {
                self.record_site_diag(
                    sid, "call_requires", span, false, Some(LeanRejectReason::CallCycle),
                    format!("call from `{}` to function {} stays checked inside a mutual cycle", self.f.name, callee.0),
                    "Keep the runtime check or break the mutual call cycle.".into(),
                );
            } else if target.is_some() {
                self.record_site_diag(
                    sid, "call_requires", span, false, Some(LeanRejectReason::RecursiveOrForwardCall),
                    "forward intra-module call (callee declared after caller) is conservative in Lean topological order".into(),
                    "Define helper callee earlier in the module so Lean checks it bottom-up before callers.".into(),
                );
            } else {
                self.record_site_diag(
                    sid, "call_requires", span, false, Some(LeanRejectReason::ConservativeOp),
                    "cross-module call is checked conservatively in single-module Lean verification".into(),
                    "Keep cross-module call boundary checked or inline small verified helpers into the module.".into(),
                );
            }
        }
        let mut havocs = Vec::new();
        let mut after_hyps = hyps.clone();
        for (m, a) in args {
            if matches!(m, ParamMode::InOut | ParamMode::Out | ParamMode::Move) {
                if let PureExpr::Local(lid, _, _) = a {
                    if let Some(&v) = self.vmap.local_var.get(lid) {
                        let (lo, hi) = match self.f.locals[lid.0 as usize].ty {
                            Ty::Scalar(sc) => sc.bounds().unwrap_or((0, u32::MAX as i128)),
                            _ => (0, u32::MAX as i128),
                        };
                        havocs.push(format!("({v} {lo} {hi})"));
                        after_hyps = drop_var(v, &after_hyps);
                        after_hyps.extend(range_hyps(v, lo, hi));
                        oct.forget(v);
                        reseed_var_type_bounds(oct, v, &self.f.locals, &self.vmap);
                    }
                    if let Some(&lv) = self.vmap.len_var.get(lid) {
                        let (lo, hi) = self.local_len_range(*lid);
                        havocs.push(format!("({lv} {lo} {hi})"));
                        after_hyps = drop_var(lv, &after_hyps);
                        after_hyps.extend(range_hyps(lv, lo, hi));
                        oct.forget(lv);
                        reseed_var_type_bounds(oct, lv, &self.f.locals, &self.vmap);
                    }
                }
            }
        }
        // @ref LLP 0043.043.000#length-evidence — write the length slot
        // only for a serialized projection. Opaque calls keep the havoc.
        let mut result_slot = dst.and_then(|id| self.vmap.call_var(id)).copied();
        if callee_is_known && target.is_some_and(|m| m.returns_window)
            && let Some(&len) = dst.and_then(|id| self.vmap.len_var.get(&id))
        {
            self.length_calls.insert(sid);
            result_slot = Some(len);
        }
        let dst_s = if let Some(d) = dst {
            if let Some(dv) = result_slot {
                let sc = match self.f.locals[d.0 as usize].ty { Ty::Scalar(s) => s, _ => ScalarTy::U32 };
                let (lo, hi) = sc.bounds().unwrap_or((0, u32::MAX as i128));
                if callee_is_known {
                    after_hyps = drop_var(dv, &after_hyps);
                    after_hyps.extend(var_range_hyps(dv, sc));
                    oct.forget(dv);
                    reseed_var_type_bounds(oct, dv, &self.f.locals, &self.vmap);
                    format!("{dv}")
                } else {
                    havocs.push(format!("({dv} {lo} {hi})"));
                    after_hyps = drop_var(dv, &after_hyps);
                    after_hyps.extend(range_hyps(dv, lo, hi));
                    oct.forget(dv);
                    reseed_var_type_bounds(oct, dv, &self.f.locals, &self.vmap);
                    "_".into()
                }
            } else {
                if let Some(&dlv) = self.vmap.len_var.get(&d) {
                    let (lo, hi) = self.local_len_range(d);
                    havocs.push(format!("({dlv} {lo} {hi})"));
                    after_hyps = drop_var(dlv, &after_hyps);
                    after_hyps.extend(range_hyps(dlv, lo, hi));
                    oct.forget(dlv);
                    reseed_var_type_bounds(oct, dlv, &self.f.locals, &self.vmap);
                }
                "_".into()
            }
        } else { "_".into() };
        let mut carried = Vec::new();
        if entry_proved {
            if let (Some(dv), Some(hint)) = (
                result_slot,
                self.callee_meta[&callee].result_hint.as_ref(),
            ) {
                if let Some(facts) = self.call_facts(hint, dv, args, &after_hyps) {
                    let start = after_hyps.len();
                    after_hyps.extend(facts);
                    if k && callee_is_known && dst.is_some_and(|id| {
                        self.f.locals[id.0 as usize].ty == Ty::Scalar(ScalarTy::U32)
                    }) {
                        carried = crate::call_bounds::project(
                            &after_hyps, start, &self.active_user_invs, dv, |v| {
                                args.iter().any(|a| matches!(a,
                                    (ParamMode::In, PureExpr::Local(id, Ty::Scalar(ScalarTy::U32), _))
                                        if self.vmap.local_var.get(id) == Some(&v)
                                ))
                            },
                        );
                    }
                }
            }
        }
        let mut post_certs = self.prove_goals(&after_hyps, &after_hyps);
        // Do not attach a positional certificate to an incomplete prefix.
        if post_certs.len() == after_hyps.len() {
            for (goal, proof) in carried {
                after_hyps.push(goal);
                post_certs.push(proof);
            }
        }
        self.cutpoints.push((pcut, after_hyps.clone()));
        self.cut_certs.push(((pcut, 0), post_certs));
        *hyps = after_hyps;
        if callee_is_known {
            if k && let Some(site) = self.diag_sites.get_mut(&sid) {
                site.callee = Some(callee.0);
            }
            out.push(format!(
                "(call {sid} {} ({}) {dst_s} ({}) {pcut})",
                callee.0,
                arg_strs.join(" "),
                havocs.join(" ")
            ));
        } else if callee == self.f.id {
            // Self-recursive call: keep `(call ...)` so `Checker.lean`'s `allAcyclic`
            // rejects the recursive SCC fail-closed (`Mut 7`)!
            out.push(format!(
                "(call {sid} {} ({}) {dst_s} ({}) {pcut})",
                callee.0,
                arg_strs.join(" "),
                havocs.join(" ")
            ));
        } else {
            // Opaque boundary: emit unprovable conservative check at `sid`
            // + evaluate args + havoc dst/mut vars!
            out.push(format!("(chk {sid} (opaque u32) 1 0 false)"));
            for (_, a) in args {
                self.emit_eval_if_needed(a, hyps, out);
            }
            if !havocs.is_empty() {
                out.push(format!("(havoc ({}))", havocs.join(" ")));
            }
        }
        if let Some(d) = dst {
            if let (Ty::FixedArray { len, .. } | Ty::FixedRows { len, .. }, Some(&dlv)) =
                (self.f.locals[d.0 as usize].ty, self.vmap.len_var.get(&d))
            {
                out.push(format!("(flen {dlv} {len})"));
                *hyps = drop_var(dlv, hyps);
                hyps.push(LinIneq::from_terms([(dlv, 1)], len as i128));
                hyps.push(LinIneq::from_terms([(dlv, -1)], -(len as i128)));
                oct.forget(dlv);
                oct.add_range(dlv, len as i128, len as i128);
            }
        }
    }

    pub(crate) fn compute_for_head_oct(
        &self,
        entry: &ClosedOctagon,
        iv_v: usize,
        start: &PureExpr,
        end: &PureExpr,
        invariants: &[PureExpr],
        body: &[IrStmt],
    ) -> ClosedOctagon {
        let modified = collect_modified_vars(body, &self.vmap);
        let mut head = entry.clone();
        for &mv in &modified {
            head.forget(mv);
            reseed_var_type_bounds(&mut head, mv, &self.f.locals, &self.vmap);
        }
        head.forget(iv_v);
        reseed_var_type_bounds(&mut head, iv_v, &self.f.locals, &self.vmap);
        if let Some((Some(slo), _)) = eval_interval(start, entry, &self.vmap) {
            head.add_lower(iv_v, slo);
        }
        if let Some(ev) = expr_as_var(end, &self.vmap) {
            if entry.diff_upper(iv_v, ev).is_some_and(|d| d <= 0) {
                head.add_diff(iv_v, ev, 0);
            }
        }
        for inv in invariants {
            assume_cond(&mut head, inv, true, &self.vmap);
        }
        head
    }

    pub(crate) fn compute_while_head_oct(
        &self,
        entry: &ClosedOctagon,
        cond: &PureExpr,
        invariants: &[PureExpr],
        body: &[IrStmt],
    ) -> ClosedOctagon {
        let modified = collect_modified_vars(body, &self.vmap);
        let mut head = entry.clone();
        for &mv in &modified {
            head.forget(mv);
            reseed_var_type_bounds(&mut head, mv, &self.f.locals, &self.vmap);
        }
        let _ = (cond, UnclosedOctagon::from_closed(entry.clone()));
        for inv in invariants {
            assume_cond(&mut head, inv, true, &self.vmap);
        }
        head
    }
}
