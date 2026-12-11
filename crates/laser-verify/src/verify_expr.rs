//! Pure expression verification, bounds/overflow proving, variable assignment transfer,
//! postcondition checking, and call-output havoc for `FnVerifier`.
//!
//! Split out of `verify_t1.rs` to keep every source file cleanly under the 1,500-LOC cap.

use laser_ir::*;
use laser_syntax::{BinOp, Span};

use crate::contracts::ClauseVerdict;
use crate::domain_ops::{
    assume_cond, eval_interval, eval_linear_form, eval_var_plus_const, expr_as_var,
    reseed_var_type_bounds,
};
use crate::farkas::{prove_farkas, LinIneq};
use crate::octagon::ClosedOctagon;
use crate::verify_t1::{FailurePriority, FnVerifier, ResidualObligation};

impl<'a> FnVerifier<'a> {
    pub(crate) fn check_pure_expr(&mut self, expr: &mut PureExpr, oct: &ClosedOctagon) {
        match expr {
            PureExpr::Binary {
                op,
                lhs,
                rhs,
                ty,
                unchecked,
                span,
            } => {
                if *op == BinOp::And {
                    self.check_pure_expr(lhs, oct);
                    let mut rhs_oct = oct.clone();
                    assume_cond(&mut rhs_oct, lhs, true, &self.vmap);
                    if !rhs_oct.is_bottom() {
                        self.check_pure_expr(rhs, &rhs_oct);
                    }
                    return;
                }
                if *op == BinOp::Or {
                    self.check_pure_expr(lhs, oct);
                    let mut rhs_oct = oct.clone();
                    assume_cond(&mut rhs_oct, lhs, false, &self.vmap);
                    if !rhs_oct.is_bottom() {
                        self.check_pure_expr(rhs, &rhs_oct);
                    }
                    return;
                }
                self.check_pure_expr(lhs, oct);
                self.check_pure_expr(rhs, oct);
                let is_trapping_arith = matches!(
                    op,
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem
                );
                if is_trapping_arith && ty.is_int() {
                    self.checks_total += 1;
                    if self.prove_arith_no_trap(*op, lhs, rhs, *ty, oct) {
                        *unchecked = true;
                        self.checks_deleted += 1;
                    } else {
                        self.residuals.push(ResidualObligation {
                            fn_name: self.fn_name.clone(),
                            priority: FailurePriority::BoundsOrOverflow,
                            kind: "arith_overflow",
                            span: *span,
                            detail: format!("cannot prove `{op:?}` does not overflow/trap on `{ty:?}`"),
                            known_facts: self.vmap.format_facts(oct),
                            hint: "Add an upper/lower bound in `requires:`/`invariant`, or use explicit wrapping (`+%`, `-%`, `*%`).".into(),
                        });
                    }
                }
            }
            PureExpr::Unary {
                op,
                expr: inner,
                ty,
                unchecked,
                span,
            } => {
                self.check_pure_expr(inner, oct);
                if *op == laser_syntax::UnaryOp::Neg
                    && matches!(ty, Ty::Scalar(ScalarTy::I32 | ScalarTy::I64))
                {
                    self.checks_total += 1;
                    let tlo = match ty {
                        Ty::Scalar(ScalarTy::I32) => i32::MIN as i128,
                        _ => i64::MIN as i128,
                    };
                    let safe = eval_interval(inner, oct, &self.vmap)
                        .and_then(|(lo, _)| lo)
                        .is_some_and(|lo| lo > tlo);
                    if safe {
                        *unchecked = true;
                        self.checks_deleted += 1;
                    } else {
                        self.residuals.push(ResidualObligation {
                            fn_name: self.fn_name.clone(),
                            priority: FailurePriority::BoundsOrOverflow,
                            kind: "arith_overflow",
                            span: *span,
                            detail: format!("cannot prove unary `-` does not overflow INT_MIN on `{ty:?}`"),
                            known_facts: self.vmap.format_facts(oct),
                            hint: "Prove operand > INT_MIN before signed negation.".into(),
                        });
                    }
                }
            }
            PureExpr::Cast { expr: inner, .. } => self.check_pure_expr(inner, oct),
            PureExpr::FieldGet { base, .. } => self.check_pure_expr(base, oct),
            PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
                for fe in fields {
                    self.check_pure_expr(fe, oct);
                }
            }
            PureExpr::WhenIs { scrutinee, body, .. } => {
                self.check_pure_expr(scrutinee, oct);
                self.check_pure_expr(body, oct);
            }
            PureExpr::Forall { guard, body, .. } => {
                self.check_pure_expr(guard, oct);
                self.check_pure_expr(body, oct);
            }
            PureExpr::ErrorWrap { inner, .. } => self.check_pure_expr(inner, oct),
            PureExpr::Int(_, _, _)
            | PureExpr::Float(_, _, _)
            | PureExpr::Bool(_, _)
            | PureExpr::Byte(_, _)
            | PureExpr::ByteStr(_, _)
            | PureExpr::RomRef { .. }
            | PureExpr::Local(_, _, _)
            | PureExpr::SliceLen { .. }
            | PureExpr::ContainerLen { .. }
            | PureExpr::ResultVal(_, _)
            | PureExpr::FixedZero { .. }
            | PureExpr::Hole { .. } => {}
        }
    }

    pub(crate) fn prove_arith_no_trap(
        &mut self,
        op: BinOp,
        lhs: &PureExpr,
        rhs: &PureExpr,
        ty: Ty,
        oct: &ClosedOctagon,
    ) -> bool {
        let Ty::Scalar(s) = ty else { return false };
        let Some((tlo, thi)) = s.bounds() else {
            return false;
        };
        let (Some((Some(alo), Some(ahi))), Some((Some(blo), Some(bhi)))) = (
            eval_interval(lhs, oct, &self.vmap),
            eval_interval(rhs, oct, &self.vmap),
        ) else {
            return false;
        };
        match op {
            BinOp::Add => alo.checked_add(blo).is_some_and(|v| v >= tlo)
                && ahi.checked_add(bhi).is_some_and(|v| v <= thi),
            BinOp::Sub => {
                if alo.checked_sub(bhi).is_some_and(|v| v >= tlo)
                    && ahi.checked_sub(blo).is_some_and(|v| v <= thi)
                {
                    return true;
                }
                if !s.is_signed() {
                    if let (Some(av), Some(bv)) =
                        (expr_as_var(lhs, &self.vmap), expr_as_var(rhs, &self.vmap))
                    {
                        if oct.diff_upper(bv, av).is_some_and(|d| d <= 0) && ahi <= thi {
                            return true;
                        }
                    }
                }
                false
            }
            BinOp::Mul => {
                let prods = [
                    alo.checked_mul(blo),
                    alo.checked_mul(bhi),
                    ahi.checked_mul(blo),
                    ahi.checked_mul(bhi),
                ];
                prods
                    .iter()
                    .all(|p| p.is_some_and(|v| v >= tlo && v <= thi))
            }
            BinOp::Div | BinOp::Rem => {
                let nonzero = blo > 0 || bhi < 0;
                let no_min_div_neg1 = !s.is_signed() || alo > tlo || blo > -1 || bhi < -1;
                nonzero && no_min_div_neg1
            }
            _ => true,
        }
    }

    pub(crate) fn prove_in_bounds(
        &mut self,
        slice: LocalId,
        index: &PureExpr,
        width: i128,
        oct: &ClosedOctagon,
        span: Span,
        op_name: &str,
    ) -> bool {
        self.checks_total += 1;
        let Some(&len_v) = self.vmap.len_var.get(&slice) else {
            self.residuals.push(ResidualObligation {
                fn_name: self.fn_name.clone(),
                priority: FailurePriority::BoundsOrOverflow,
                kind: "bounds_check",
                span,
                detail: format!("{op_name}: slice length not tracked in octagon pack"),
                known_facts: self.vmap.format_facts(oct),
                hint: "Keep hot slices within the first 24 variables or hoist length.".into(),
            });
            return false;
        };

        // 1. Direct octagon check for `idx` = `var + c`: prove `var + c >= 0` and `var - len <= -(c + width)`.
        if let Some((iv, c)) = eval_var_plus_const(index, &self.vmap) {
            let nonneg = oct.bounds(iv).0.is_some_and(|lo| lo + c >= 0);
            let upper = oct.diff_upper(iv, len_v).is_some_and(|d| d <= -(c + width));
            if nonneg && upper {
                self.checks_deleted += 1;
                return true;
            }
        }
        // 1b. Handle wrapping `var +% c` ONLY when `var` and `c` stay strictly within `ty`'s
        //     representable range (`MIN_T <= var + c <= MAX_T`, `LLP 0018.000 §1.1`)!
        if let PureExpr::Binary {
            op: BinOp::WrapAdd,
            lhs,
            rhs,
            ty: Ty::Scalar(sc),
            ..
        } = index
        {
            if let (Some(iv), PureExpr::Int(c, _, _), Some((tlo, thi))) =
                (expr_as_var(lhs, &self.vmap), rhs.as_ref(), sc.bounds())
            {
                let (ilo, ihi) = oct.bounds(iv);
                let nonneg = ilo.is_some_and(|lo| lo >= 0 && lo + *c >= tlo) && *c >= 0;
                let upper = oct.diff_upper(iv, len_v).is_some_and(|d| d <= -(*c + width));
                let no_wrap = ihi.is_some_and(|hi| hi + *c <= thi)
                    || (!sc.is_signed()
                        && oct.bounds(len_v).1.is_some_and(|lhi| lhi <= thi)
                        && upper);
                if nonneg && upper && no_wrap {
                    self.checks_deleted += 1;
                    return true;
                }
            }
        }
        // 2. Constant index check `0 <= k` and `k + width <= len`.
        if let Some((Some(lo), Some(hi))) = eval_interval(index, oct, &self.vmap) {
            if lo >= 0 {
                if let Some(len_lo) = oct.bounds(len_v).0 {
                    if hi + width <= len_lo {
                        self.checks_deleted += 1;
                        return true;
                    }
                }
            }
        }
        // 3. Farkas linear-combination fallback (`sum(c_i * x_i) - len <= -width`).
        if let Some((terms, c)) = eval_linear_form(index, &self.vmap) {
            let mut goal_terms = terms;
            goal_terms.push((len_v, -1));
            let goal = LinIneq::from_terms(goal_terms, -(c + width));
            let hyps = self.vmap.collect_lin_hyps(oct);
            if let Some(cert) = prove_farkas(&hyps, &goal) {
                let nonneg = eval_interval(index, oct, &self.vmap)
                    .and_then(|(lo, _)| lo)
                    .is_some_and(|lo| lo >= 0);
                if nonneg {
                    self.farkas_certs.push(cert);
                    self.checks_deleted += 1;
                    return true;
                }
            }
        }

        let sname = &self.locals[slice.0 as usize].name;
        self.residuals.push(ResidualObligation {
            fn_name: self.fn_name.clone(),
            priority: FailurePriority::BoundsOrOverflow,
            kind: "bounds_check",
            span,
            detail: format!("{op_name}: could not prove `0 <= idx` and `idx + {width} <= {sname}.len`"),
            known_facts: self.vmap.format_facts(oct),
            hint: format!("Add `requires: {sname}.len >= ...` or a loop `invariant` bounding the index."),
        });
        false
    }

    pub(crate) fn apply_var_assign(&self, dst_v: usize, value: &PureExpr, oct: &mut ClosedOctagon) {
        if let Some((v, c)) = eval_var_plus_const(value, &self.vmap) {
            if v == dst_v {
                oct.assign_increment(dst_v, c);
                return;
            }
            oct.forget(dst_v);
            oct.add_eq_offset(dst_v, v, c);
            return;
        }
        let iv = eval_interval(value, oct, &self.vmap);
        oct.forget(dst_v);
        reseed_var_type_bounds(oct, dst_v, self.locals, &self.vmap);
        if let Some((lo, hi)) = iv {
            if let Some(l) = lo {
                oct.add_lower(dst_v, l);
            }
            if let Some(h) = hi {
                oct.add_upper(dst_v, h);
            }
        }
    }

    pub(crate) fn havoc_call_outputs(
        &self,
        args: &[(laser_syntax::ParamMode, PureExpr)],
        dst: Option<LocalId>,
        oct: &mut ClosedOctagon,
    ) {
        for (mode, a) in args {
            if matches!(
                mode,
                laser_syntax::ParamMode::Out
                    | laser_syntax::ParamMode::InOut
                    | laser_syntax::ParamMode::Move
            ) {
                if let PureExpr::Local(lid, _, _) = a {
                    if let Some(&v) = self.vmap.local_var.get(lid) {
                        oct.forget(v);
                        reseed_var_type_bounds(oct, v, self.locals, &self.vmap);
                    }
                    if let Some(&lv) = self.vmap.len_var.get(lid) {
                        oct.forget(lv);
                        reseed_var_type_bounds(oct, lv, self.locals, &self.vmap);
                    }
                }
            }
        }
        if let Some(d) = dst {
            if let Some(&v) = self.vmap.local_var.get(&d) {
                oct.forget(v);
                reseed_var_type_bounds(oct, v, self.locals, &self.vmap);
            }
            if let Some(&lv) = self.vmap.len_var.get(&d) {
                oct.forget(lv);
                reseed_var_type_bounds(oct, lv, self.locals, &self.vmap);
            }
        }
    }

    pub(crate) fn check_ensures_at_exit(
        &mut self,
        ret_val: Option<&PureExpr>,
        oct: &ClosedOctagon,
        span: Span,
    ) {
        if self.ensures.is_empty() {
            return;
        }
        let mut exit_oct = oct.clone();
        if let (Some(rv), Some(ret_expr)) = (self.vmap.result_var, ret_val) {
            self.apply_var_assign(rv, ret_expr, &mut exit_oct);
        }
        for (ei, ens) in self.ensures.iter().enumerate() {
            if self.ensures_verdicts[ei] == ClauseVerdict::Unsupported {
                continue;
            }
            if !self.entails_cond(&exit_oct, ens) {
                self.ensures_verdicts[ei] = ClauseVerdict::Unproved;
                self.residuals.push(ResidualObligation {
                    fn_name: self.fn_name.clone(),
                    priority: FailurePriority::Postcondition,
                    kind: "postcondition",
                    span,
                    detail: "could not prove `ensures:` postcondition at return".into(),
                    known_facts: self.vmap.format_facts(&exit_oct),
                    hint: "Strengthen loop invariants or guards to establish the postcondition.".into(),
                });
            }
        }
    }

    pub(crate) fn entails_cond(&self, oct: &ClosedOctagon, cond: &PureExpr) -> bool {
        match cond {
            PureExpr::Binary {
                op: BinOp::And,
                lhs,
                rhs,
                ..
            } => self.entails_cond(oct, lhs) && self.entails_cond(oct, rhs),
            _ => {
                let mut neg = oct.clone();
                assume_cond(&mut neg, cond, false, &self.vmap);
                neg.is_bottom()
            }
        }
    }
}
