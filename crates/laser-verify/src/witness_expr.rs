//! Pure-expression linearization, Lean `CExpr`/`CCond` serialization, and `exprValueFitsTy`
//! helpers split cleanly from `witness.rs` (`LLP 0029.000` Step 14.0a, zero behavioral change).
//!
//! @ref LLP 0029.000#summary — Step 14.0a witness_expr.rs split

use laser_ir::*;
use laser_syntax::{BinOp, UnaryOp};

use crate::cert_extract::extract_proof_cert;
use crate::farkas::LinIneq;
use crate::lean_diag::{format_lin_ineq, summarize_hyps, LeanRejectReason};
use crate::lean_mask::{binop_tag_lean, scalar_tag_lean};
use crate::witness::{FnWitnessBuilder, LinExprLocal};

// @ref LLP 0038.001#opaque-results — evaluate nested sites first, then
// consume the result from the oracle. AND with zero discards the first
// value. OR with that zero preserves every bit of the second.
fn opaque_after(inner: &str, ty: &str) -> String {
    format!("(bin _ bor (bin _ band {inner} (lit 0 {ty}) {ty}) (opaque {ty}) {ty})")
}

impl<'a> FnWitnessBuilder<'a> {
    pub(crate) fn explain_operand(&self, expr: &PureExpr) -> (LeanRejectReason, String, &'static str) {
        if let PureExpr::Local(id, _, _) = expr {
            let local = &self.f.locals[id.0 as usize];
            if self.vmap.omitted_store_indices.contains(id) {
                return (
                    LeanRejectReason::ConservativeOp,
                    format!("no proof slot for the saved store index at the {}-variable limit", crate::domain_ops::MAX_PACK),
                    "Extract the guarded stores into a smaller helper.",
                );
            }
            if local.field_snapshot && !self.vmap.local_var.contains_key(id) {
                return (
                    LeanRejectReason::UntrackedField,
                    format!("no free proof slot for `{}`", local.name),
                    "Reduce the number of scalar locals or extract a small guarded helper.",
                );
            }
            if local.ty.is_int()
                && !local.is_temp
                && !self.vmap.local_var.contains_key(id)
                && self.vmap.n() == crate::domain_ops::MAX_PACK
            {
                return (
                    LeanRejectReason::ConservativeOp,
                    format!(
                        "no proof slot for `{}` at the {}-variable limit",
                        local.name,
                        crate::domain_ops::MAX_PACK
                    ),
                    "Extract the guarded access into a smaller helper.",
                );
            }
        }
        let (reason, detail, hint) = Self::explain_non_linear_expr(expr);
        if let PureExpr::FieldGet { base, record, field_idx, .. } = expr {
            if let PureExpr::Local(id, _, _) = **base {
                let root = &self.f.locals[id.0 as usize].name;
                let field = &self.records[record.0 as usize].fields[*field_idx as usize].name;
                return (reason, format!("field `{root}.{field}` has no tracked scalar value at this read"), hint);
            }
        }
        (reason, detail.into(), hint)
    }

    pub(crate) fn explain_non_linear_expr(e: &PureExpr) -> (LeanRejectReason, &'static str, &'static str) {
        match e {
            PureExpr::FieldGet { .. } => (
                LeanRejectReason::UntrackedField,
                "this record field read has no tracked scalar value",
                // @ref LLP 0034.007#paired-field-guards — keep short-circuit order explicit.
                concat!(
                    "Bind the field to a local after the last possible write or call. Guard and use that same local. ",
                    "For a bound from another field of the same record, compare the fields first in `and` or `or` ",
                    "only if both tests can safely run in either order.",
                ),
            ),
            PureExpr::Binary { op: BinOp::WrapSub, .. } => (
                LeanRejectReason::NonlinearOrWrap,
                "wrapping subtraction (`-%`) is non-linear in Lean CheckIr",
                "Guard `lhs >= rhs` first and replace `lhs -% rhs` with checked linear `lhs - rhs`.",
            ),
            PureExpr::Binary { op: BinOp::WrapAdd, .. } => (
                LeanRejectReason::NonlinearOrWrap,
                "wrapping addition (`+%`) could not be proved non-wrapping",
                "Prove `lhs + rhs <= MAX` or replace `+%` with checked linear `+` inside bounds.",
            ),
            PureExpr::Binary { op: BinOp::WrapMul | BinOp::Mul | BinOp::Div | BinOp::Rem, .. } => (
                LeanRejectReason::NonlinearOrWrap,
                "multiplicative/divisive expression is non-linear in Lean CheckIr",
                "Introduce a bounded linear intermediate or check/guard the scaled index before indexing.",
            ),
            PureExpr::Binary { op: BinOp::Shl | BinOp::Shr | BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor, .. } => (
                LeanRejectReason::NonlinearOrWrap,
                "bitwise/shift expression is non-linear in Lean CheckIr",
                "Bind the shifted/masked value with a linear range check (`if idx < len`) before use.",
            ),
            PureExpr::Cast { sign_ext_bits, .. } if *sign_ext_bits != 0 => (
                LeanRejectReason::NonlinearOrWrap,
                "sign-extending cast (`sext_*`) is opaque in Lean CheckIr",
                "Guard the sign-extended value linearly (`if v >= 0 && v < len`) before indexing.",
            ),
            PureExpr::Cast { .. } => (
                LeanRejectReason::NonlinearOrWrap,
                "integer cast is not directly linearized in Lean CheckIr",
                "Keep index arithmetic in `u32` or add an explicit linear guard after the cast.",
            ),
            PureExpr::Binary { lhs, rhs, .. } => {
                if Self::expr_contains_wrap_or_nonlin(lhs) {
                    Self::explain_non_linear_expr(lhs)
                } else if Self::expr_contains_wrap_or_nonlin(rhs) {
                    Self::explain_non_linear_expr(rhs)
                } else {
                    (
                        LeanRejectReason::NonlinearOrWrap,
                        "expression contains an untracked or non-linear subexpression",
                        "Rewrite index/guard expression using linear `u32` addition/subtraction on tracked locals.",
                    )
                }
            }
            _ => (
                LeanRejectReason::NonlinearOrWrap,
                "expression is not directly linearizable in Lean CheckIr (opaque/untracked variable or cast)",
                "Bind the value in a tracked scalar local and guard it linearly before use.",
            ),
        }
    }

    pub(crate) fn expr_contains_wrap_or_nonlin(e: &PureExpr) -> bool {
        match e {
            PureExpr::Binary { op, lhs, rhs, .. } => {
                matches!(
                    op,
                    BinOp::WrapSub
                        | BinOp::WrapAdd
                        | BinOp::WrapMul
                        | BinOp::Mul
                        | BinOp::Div
                        | BinOp::Rem
                        | BinOp::Shl
                        | BinOp::Shr
                        | BinOp::BitAnd
                        | BinOp::BitOr
                        | BinOp::BitXor
                ) || Self::expr_contains_wrap_or_nonlin(lhs)
                    || Self::expr_contains_wrap_or_nonlin(rhs)
            }
            PureExpr::Cast { .. } | PureExpr::FieldGet { .. } => true,
            PureExpr::Unary { expr, .. } => Self::expr_contains_wrap_or_nonlin(expr),
            _ => false,
        }
    }

    pub(crate) fn detect_nonlinear_guard(&mut self, c: &PureExpr) {
        match c {
            PureExpr::Binary { op: BinOp::And | BinOp::Or, lhs, rhs, .. } => {
                self.detect_nonlinear_guard(lhs);
                self.detect_nonlinear_guard(rhs);
            }
            PureExpr::Unary { op: UnaryOp::Not, expr, .. } => {
                self.detect_nonlinear_guard(expr);
            }
            PureExpr::Binary { op: BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge | BinOp::Eq | BinOp::Ne, lhs, rhs, .. } => {
                if self.linearize_exact(lhs).is_none() || self.linearize_exact(rhs).is_none() {
                    let bad = if self.linearize_exact(lhs).is_none() { lhs } else { rhs };
                    if matches!(bad.as_ref(), PureExpr::Binary { op: BinOp::WrapSub, .. })
                        || Self::expr_contains_wrap_or_nonlin(bad)
                    {
                        let (_, why, hint) = Self::explain_non_linear_expr(bad);
                        self.nonlinear_guard_hint = Some(format!("{why}; {hint}"));
                    }
                }
            }
            _ => {}
        }
    }

    // @ref LLP 0035.002#checked-strides — only the site's two bounds
    // gain a certificate here. Assignment and entry facts have separate rules.
    fn scaled_variable(&self, lhs: &PureExpr, rhs: &PureExpr) -> Option<LinExprLocal> {
        let a = self.linearize_exact(lhs)?;
        let b = self.linearize_exact(rhs)?;
        let (scale, var) = if a.terms.is_empty() { (a, b) } else { (b, a) };
        let &[(id, 1)] = var.terms.as_slice() else { return None };
        if !scale.terms.is_empty() || var.c != 0 || scale.c.unsigned_abs() > u32::MAX as u128 {
            return None;
        }
        Some(LinExprLocal { terms: vec![(id, scale.c)], c: 0 })
    }

    pub(crate) fn linearize_exact(&self, e: &PureExpr) -> Option<LinExprLocal> {
        if let Some(v) = self.vmap.field_slot(e) {
            return Some(LinExprLocal { terms: vec![(v, 1)], c: 0 });
        }
        match e {
            PureExpr::Int(n, _, _) => Some(LinExprLocal { terms: vec![], c: *n }),
            PureExpr::Byte(b, _) => Some(LinExprLocal { terms: vec![], c: *b as i128 }),
            PureExpr::Local(lid, _, _) => {
                let &v = self.vmap.local_var.get(lid)?;
                Some(LinExprLocal { terms: vec![(v, 1)], c: 0 })
            }
            PureExpr::SliceLen { slice, .. } => {
                let &v = self.vmap.len_var.get(slice)?;
                Some(LinExprLocal { terms: vec![(v, 1)], c: 0 })
            }
            PureExpr::ContainerLen { container, .. } => {
                let &v = self.vmap.len_var.get(container)?;
                Some(LinExprLocal { terms: vec![(v, 1)], c: 0 })
            }
            PureExpr::ResultVal(Ty::Scalar(_), _) => {
                let v = self.vmap.result_var?;
                Some(LinExprLocal { terms: vec![(v, 1)], c: 0 })
            }
            PureExpr::Binary { op: BinOp::Add, lhs, rhs, .. } => {
                Some(self.linearize_exact(lhs)?.add(&self.linearize_exact(rhs)?))
            }
            PureExpr::Binary { op: BinOp::Sub, lhs, rhs, .. } => {
                Some(self.linearize_exact(lhs)?.sub(&self.linearize_exact(rhs)?))
            }
            _ => None,
        }
    }

    // @ref LLP 0043.015.002#one-check-site — keep the cast in CheckIR.
    // Only the sum obligation may use this bounded source as its value.
    fn sum_operand(&self, hyps: &[LinIneq], e: &PureExpr) -> Option<LinExprLocal> {
        if let PureExpr::Cast {
            expr,
            to: ScalarTy::U64,
            sign_ext_bits: 0,
            ..
        } = e
        {
            if matches!(**expr, PureExpr::Local(_, Ty::Scalar(ScalarTy::U32), _))
                && self.expr_value_fits_ty(hyps, ScalarTy::U32, expr)
            {
                return self.linearize_exact(expr);
            }
        }
        self.linearize_exact(e)
    }

    /// Mirrors `Checker.lean`'s `exprValueFitsTy hyps dstTy e` exactly so `apply_assign_hyps`
    /// and `slice_tail`/`slice_take` track identical hypotheses to the Lean checker!
    pub(crate) fn expr_value_fits_ty(&self, hyps: &[LinIneq], dst_ty: ScalarTy, e: &PureExpr) -> bool {
        let (lo, hi) = dst_ty.bounds().unwrap_or((0, u32::MAX as i128));
        if let Some(v) = self.vmap.field_slot(e) {
            return self.var_fits_range(hyps, v, lo, hi);
        }
        match e {
            PureExpr::Int(n, _, _) => *n >= lo && *n <= hi,
            PureExpr::Byte(b, _) => (*b as i128) >= lo && (*b as i128) <= hi,
            PureExpr::Local(lid, _, _) => {
                let Some(&v) = self.vmap.local_var.get(lid) else { return false };
                self.var_fits_range(hyps, v, lo, hi)
            }
            PureExpr::SliceLen { slice, .. } => {
                let Some(&v) = self.vmap.len_var.get(slice) else { return false };
                self.var_fits_range(hyps, v, lo, hi)
            }
            PureExpr::ContainerLen { container, .. } => {
                let Some(&v) = self.vmap.len_var.get(container) else { return false };
                self.var_fits_range(hyps, v, lo, hi)
            }
            PureExpr::Binary { op: BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem | BinOp::WrapAdd | BinOp::WrapSub | BinOp::WrapMul, ty: Ty::Scalar(sc), .. } => {
                let (slo, shi) = sc.bounds().unwrap_or((0, u32::MAX as i128));
                slo >= lo && shi <= hi
            }
            PureExpr::Cast { to, sign_ext_bits, .. } => {
                if *sign_ext_bits != 0 {
                    return false;
                }
                let (slo, shi) = to.bounds().unwrap_or((0, u32::MAX as i128));
                slo >= lo && shi <= hi
            }
            _ => false,
        }
    }

    pub(crate) fn var_fits_range(&self, hyps: &[LinIneq], v: usize, lo: i128, hi: i128) -> bool {
        let has_lo = hyps.iter().any(|h| {
            h.coeffs.len() == 1 && h.coeffs.get(&v).copied() == Some(-1) && h.rhs <= -lo
        });
        let has_hi = hyps.iter().any(|h| {
            h.coeffs.len() == 1 && h.coeffs.get(&v).copied() == Some(1) && h.rhs <= hi
        });
        has_lo && has_hi
    }

    pub(crate) fn expr_mentions_var(&self, e: &PureExpr, target_v: usize) -> bool {
        match e {
            PureExpr::Local(lid, _, _) => self.vmap.local_var.get(lid).copied() == Some(target_v),
            PureExpr::SliceLen { slice, .. } => self.vmap.len_var.get(slice).copied() == Some(target_v),
            PureExpr::ContainerLen { container, .. } => self.vmap.len_var.get(container).copied() == Some(target_v),
            PureExpr::Cast { expr, .. } | PureExpr::Unary { expr, .. } | PureExpr::FieldGet { base: expr, .. } | PureExpr::ErrorWrap { inner: expr, .. } => {
                self.expr_mentions_var(expr, target_v)
            }
            PureExpr::Binary { lhs, rhs, .. } => {
                self.expr_mentions_var(lhs, target_v) || self.expr_mentions_var(rhs, target_v)
            }
            PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
                fields.iter().any(|fe| self.expr_mentions_var(fe, target_v))
            }
            PureExpr::WhenIs { scrutinee, body, .. } => {
                self.expr_mentions_var(scrutinee, target_v) || self.expr_mentions_var(body, target_v)
            }
            PureExpr::Forall { guard, body, .. } => {
                self.expr_mentions_var(guard, target_v) || self.expr_mentions_var(body, target_v)
            }
            PureExpr::Int(_, _, _)
            | PureExpr::Float(_, _, _)
            | PureExpr::Bool(_, _)
            | PureExpr::Byte(_, _)
            | PureExpr::ByteStr(_, _)
            | PureExpr::RomRef { .. }
            | PureExpr::ResultVal(_, _)
            | PureExpr::FixedZero { .. }
            | PureExpr::Hole { .. } => false,
        }
    }

    pub(crate) fn emit_eval_if_needed(
        &mut self,
        e: &PureExpr,
        hyps: &[LinIneq],
        out: &mut Vec<String>,
    ) {
        if expr_has_trap_site(e) {
            let es = self.ser_cexpr(e, hyps);
            out.push(format!("(eval {es})"));
        }
    }

    /// Serialize `PureExpr` to a `CExpr` S-expression, reading intrinsic `site_id`s directly
    /// and emitting `site_certs` for provable arithmetic traps.
    /// For compound expressions (`FieldGet`, `RecordLit`, `SumLit`, etc.) that contain nested
    /// trap-capable expressions, emit them inside `(bin _ band ...)` so EVERY nested intrinsic
    /// `SiteId` is preserved inside `CheckIr`!
    pub(crate) fn ser_cexpr(&mut self, e: &PureExpr, hyps: &[LinIneq]) -> String {
        match e {
            PureExpr::Int(n, ty, _) => {
                let st = match ty { Ty::Scalar(s) => scalar_tag_lean(*s), _ => "u32" };
                format!("(lit {n} {st})")
            }
            PureExpr::Byte(b, _) => format!("(lit {b} u8)"),
            // @ref LLP 0034.011#range-proof — match the 0/1 result of comparisons.
            // Literal returns have no oracle effect, even on a refusal path.
            PureExpr::Bool(b, _) => format!("(lit {} u32)", u8::from(*b)),
            PureExpr::Local(lid, ty, _) => {
                if let Some(&v) = self.vmap.local_var.get(lid) {
                    let st = match ty { Ty::Scalar(s) => scalar_tag_lean(*s), _ => "u32" };
                    format!("(var {v} {st})")
                } else {
                    let st = match ty { Ty::Scalar(s) => scalar_tag_lean(*s), _ => "u32" };
                    format!("(opaque {st})")
                }
            }
            PureExpr::SliceLen { slice, .. } => {
                if let Some(&v) = self.vmap.len_var.get(slice) {
                    format!("(var {v} u32)")
                } else {
                    "(opaque u32)".into()
                }
            }
            PureExpr::ContainerLen { container, .. } => {
                if let Some(&v) = self.vmap.len_var.get(container) {
                    format!("(var {v} u32)")
                } else {
                    "(opaque u32)".into()
                }
            }
            PureExpr::Cast { expr, to, sign_ext_bits, .. } => {
                let st = scalar_tag_lean(*to);
                if *sign_ext_bits != 0 {
                    // Fail closed on sign-extending casts (`LLP 0020.000 §1.1`) while preserving
                    // every nested trap `SiteId` inside `expr` for 1-to-1 bijection!
                    if expr_has_trap_site(expr) {
                        let inner = self.ser_cexpr(expr, hyps);
                        opaque_after(&inner, st)
                    } else {
                        format!("(opaque {st})")
                    }
                } else {
                    let inner = self.ser_cexpr(expr, hyps);
                    format!("(cast {inner} {st})")
                }
            }
            PureExpr::Unary { op: UnaryOp::Neg, expr, ty, site_id, span, .. } => {
                let inner = self.ser_cexpr(expr, hyps);
                let st = match ty { Ty::Scalar(s) => *s, _ => ScalarTy::I32 };
                if matches!(st, ScalarTy::I32 | ScalarTy::I64) {
                    let fits = self.expr_value_fits_ty(hyps, st, expr);
                    self.needs_full_ranges |= !fits;
                    let sid = *site_id;
                    if let (Some(ie), Some((lo, _))) = (self.linearize_exact(expr), st.bounds()) {
                        let g = LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: lo + 1 }, &ie, 0);
                        if fits {
                            if let Some(pf) = extract_proof_cert(hyps, &g) {
                                self.site_certs.push((sid, vec![pf]));
                                self.record_site_diag(
                                    sid, "neg_overflow", *span, true, None,
                                    format_lin_ineq(&g, &self.vmap, &self.local_names),
                                    String::new(),
                                );
                            } else {
                                let goal_s = format_lin_ineq(&g, &self.vmap, &self.local_names);
                                let facts_s = summarize_hyps(hyps, &self.vmap, &self.local_names, 6);
                                self.record_site_diag(
                                    sid, "neg_overflow", *span, false, Some(LeanRejectReason::CertMissing),
                                    format!("cannot prove `{goal_s}` from cutpoint facts: {facts_s}"),
                                    format!("Guard operand away from MIN (require `{goal_s}`) before unary `-`."),
                                );
                            }
                        } else {
                            let goal_s = format_lin_ineq(&g, &self.vmap, &self.local_names);
                            let facts_s = summarize_hyps(hyps, &self.vmap, &self.local_names, 6);
                            self.record_site_diag(
                                sid, "neg_overflow", *span, false, Some(LeanRejectReason::CertMissing),
                                format!("operand range hyp missing for `{goal_s}` in cutpoint facts: {facts_s}"),
                                format!("Guard operand away from MIN (require `{goal_s}`) before unary `-`."),
                            );
                        }
                    } else {
                        let (reason, why, hint) = Self::explain_non_linear_expr(expr);
                        self.record_site_diag(
                            sid, "neg_overflow", *span, false, Some(reason),
                            why.into(), hint.into(),
                        );
                    }
                    format!("(neg {sid} {inner} {})", scalar_tag_lean(st))
                } else {
                    format!("(neg _ {inner} {})", scalar_tag_lean(st))
                }
            }
            PureExpr::Binary { op, lhs, rhs, ty, site_id, span, .. } => {
                let ls = self.ser_cexpr(lhs, hyps);
                let rs = self.ser_cexpr(rhs, hyps);
                let st = match ty { Ty::Scalar(s) => *s, _ => ScalarTy::U32 };
                let is_trap = matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem) && ty.is_int();
                if is_trap {
                    let sid = *site_id;
                    let product = if *op == BinOp::Mul {
                        self.scaled_variable(lhs, rhs)
                    } else {
                        None
                    };
                    if matches!(op, BinOp::Add | BinOp::Sub) || product.is_some() {
                        let value = product.or_else(|| {
                            if *op == BinOp::Add && st == ScalarTy::U64 {
                                Some(
                                    self.sum_operand(hyps, lhs)?
                                        .add(&self.sum_operand(hyps, rhs)?),
                                )
                            } else {
                                self.linearize_exact(e)
                            }
                        });
                        if let (Some(s), Some((tlo, thi))) = (value, st.bounds()) {
                            let g_lo = LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: tlo }, &s, 0);
                            let g_hi = LinExprLocal::mk_le(&s, &LinExprLocal { terms: vec![], c: thi }, 0);
                            let p1 = extract_proof_cert(hyps, &g_lo);
                            let p2 = extract_proof_cert(hyps, &g_hi);
                            let missing = if p1.is_none() { &g_lo } else { &g_hi };
                            if let (Some(p1), Some(p2)) = (p1, p2) {
                                self.site_certs.push((sid, vec![p1, p2]));
                                self.record_site_diag(
                                    sid, "arith_overflow", *span, true, None,
                                    format!("{} && {}", format_lin_ineq(&g_lo, &self.vmap, &self.local_names), format_lin_ineq(&g_hi, &self.vmap, &self.local_names)),
                                    String::new(),
                                );
                            } else {
                                let goal_s = format_lin_ineq(missing, &self.vmap, &self.local_names);
                                let facts_s = summarize_hyps(hyps, &self.vmap, &self.local_names, 6);
                                let (reason, hint) = if let Some(ref gh) = self.nonlinear_guard_hint {
                                    (LeanRejectReason::NonlinearOrWrap, gh.clone())
                                } else {
                                    (
                                        LeanRejectReason::CertMissing,
                                        format!("Add a `requires:`, `invariant`, or branch guard establishing `{goal_s}`."),
                                    )
                                };
                                self.record_site_diag(
                                    sid, "arith_overflow", *span, false, Some(reason),
                                    format!("cannot prove `{goal_s}` from cutpoint facts: {facts_s}"),
                                    hint,
                                );
                            }
                        } else {
                            let bad = if self.linearize_exact(lhs).is_none() { lhs } else { rhs };
                            let (reason, why, hint) = self.explain_operand(bad);
                            self.record_site_diag(
                                sid, "arith_overflow", *span, false, Some(reason),
                                why, hint.into(),
                            );
                        }
                    } else if matches!(op, BinOp::Div | BinOp::Rem) && !st.is_signed() {
                        // Mirror `Checker.lean:293,301` (`exprValueFitsTy` on dividend, and divisor for rem)!
                        let fits = self.expr_value_fits_ty(hyps, st, lhs)
                            && (*op != BinOp::Rem || self.expr_value_fits_ty(hyps, st, rhs));
                        self.needs_full_ranges |= !fits;
                        if let Some(b) = self.linearize_exact(rhs) {
                            let g_pos = LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 1 }, &b, 0);
                            if fits {
                                if let Some(p1) = extract_proof_cert(hyps, &g_pos) {
                                    self.site_certs.push((sid, vec![p1]));
                                    self.record_site_diag(
                                        sid, "div_zero", *span, true, None,
                                        format_lin_ineq(&g_pos, &self.vmap, &self.local_names),
                                        String::new(),
                                    );
                                } else {
                                    let goal_s = format_lin_ineq(&g_pos, &self.vmap, &self.local_names);
                                    let facts_s = summarize_hyps(hyps, &self.vmap, &self.local_names, 6);
                                    self.record_site_diag(
                                        sid, "div_zero", *span, false, Some(LeanRejectReason::CertMissing),
                                        format!("cannot prove non-zero divisor `{goal_s}` from cutpoint facts: {facts_s}"),
                                        format!("Guard divisor (`{goal_s}`) before division/remainder."),
                                    );
                                }
                            } else {
                                let goal_s = format_lin_ineq(&g_pos, &self.vmap, &self.local_names);
                                let facts_s = summarize_hyps(hyps, &self.vmap, &self.local_names, 6);
                                self.record_site_diag(
                                    sid, "div_zero", *span, false, Some(LeanRejectReason::CertMissing),
                                    format!("operand range hyp missing for `{goal_s}` in cutpoint facts: {facts_s}"),
                                    format!("Guard divisor (`{goal_s}`) before division/remainder."),
                                );
                            }
                        } else {
                            let (reason, why, hint) = Self::explain_non_linear_expr(rhs);
                            self.record_site_diag(
                                sid, "div_zero", *span, false, Some(reason),
                                why.into(), hint.into(),
                            );
                        }
                    } else {
                        let (kind, msg, hint) = if matches!(op, BinOp::Mul) {
                            (
                                "arith_overflow",
                                "this product is outside the supported constant-times-scalar form",
                                "Use wrapping `*%` if intentional or keep runtime overflow check.",
                            )
                        } else {
                            (
                                "div_zero",
                                "signed division/remainder overflow/zero proof is non-linear in Lean CheckIr",
                                "Use unsigned division with a `d >= 1` guard or keep the runtime check.",
                            )
                        };
                        self.record_site_diag(
                            sid, kind, *span, false, Some(LeanRejectReason::NonlinearOrWrap),
                            msg.into(), hint.into(),
                        );
                    }
                    format!("(bin {sid} {} {ls} {rs} {})", binop_tag_lean(*op), scalar_tag_lean(st))
                } else {
                    format!("(bin _ {} {ls} {rs} {})", binop_tag_lean(*op), scalar_tag_lean(st))
                }
            }
            PureExpr::FieldGet { base, .. } => {
                let st = match e.ty() { Ty::Scalar(s) => scalar_tag_lean(s), _ => "u32" };
                if let Some(v) = self.vmap.field_slot(e) {
                    return format!("(var {v} {st})");
                }
                if expr_has_trap_site(base) {
                    let bs = self.ser_cexpr(base, hyps);
                    opaque_after(&bs, st)
                } else {
                    format!("(opaque {st})")
                }
            }
            PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
                let mut acc: Option<String> = None;
                for fe in fields {
                    if expr_has_trap_site(fe) {
                        let fs = self.ser_cexpr(fe, hyps);
                        acc = Some(match acc {
                            None => fs,
                            Some(prev) => format!("(bin _ band {prev} {fs} u32)"),
                        });
                    }
                }
                match acc {
                    Some(a) => opaque_after(&a, "u32"),
                    None => "(opaque u32)".into(),
                }
            }
            PureExpr::Unary { expr, .. } => {
                let st = match e.ty() { Ty::Scalar(s) => scalar_tag_lean(s), _ => "u32" };
                if expr_has_trap_site(expr) {
                    let es = self.ser_cexpr(expr, hyps);
                    opaque_after(&es, st)
                } else {
                    format!("(opaque {st})")
                }
            }
            PureExpr::ErrorWrap { inner, .. } => {
                if expr_has_trap_site(inner) {
                    let es = self.ser_cexpr(inner, hyps);
                    opaque_after(&es, "u32")
                } else {
                    "(opaque u32)".into()
                }
            }
            PureExpr::WhenIs { scrutinee, body, .. } => {
                let mut acc = None;
                for sub in [scrutinee.as_ref(), body.as_ref()] {
                    if expr_has_trap_site(sub) {
                        let ss = self.ser_cexpr(sub, hyps);
                        acc = Some(match acc {
                            None => ss,
                            Some(prev) => format!("(bin _ band {prev} {ss} u32)"),
                        });
                    }
                }
                match acc {
                    Some(a) => opaque_after(&a, "u32"),
                    None => "(opaque u32)".into(),
                }
            }
            PureExpr::Forall { guard, body, .. } => {
                let mut acc = None;
                for sub in [guard.as_ref(), body.as_ref()] {
                    if expr_has_trap_site(sub) {
                        let ss = self.ser_cexpr(sub, hyps);
                        acc = Some(match acc {
                            None => ss,
                            Some(prev) => format!("(bin _ band {prev} {ss} u32)"),
                        });
                    }
                }
                match acc {
                    Some(a) => opaque_after(&a, "u32"),
                    None => "(opaque u32)".into(),
                }
            }
            PureExpr::Float(_, _, _)
            | PureExpr::ByteStr(_, _)
            | PureExpr::RomRef { .. }
            | PureExpr::ResultVal(_, _)
            | PureExpr::FixedZero { .. }
            | PureExpr::Hole { .. } => {
                let st = match e.ty() { Ty::Scalar(s) => scalar_tag_lean(s), _ => "u32" };
                format!("(opaque {st})")
            }
        }
    }

    /// Single shared Edge-2 serializer guard (`LLP 0032.000` Step 17.1 D2) deciding when
    /// `x == 0` / `0 == x` / `x != 0` / `0 != x` may be normalized to `(le x 0)` / `(not (le x 0))`.
    ///
    /// **Explicit Edge-2 TCB invariant:** ONLY fires when:
    /// 1. `x` is strictly a tracked unsigned `PureExpr::Local` (checking `f.locals[lid].ty` directly!),
    ///    tracked `SliceLen`, or tracked `ContainerLen` (zero nested arithmetic, casts, opaques, or traps);
    /// 2. the emitted CheckIr scalar tag is unsigned (`u8|u32|u64`);
    /// 3. the other operand is literal `0`;
    /// 4. `0 <= v` is explicitly entailed by `hyps` (`var_is_nonneg(hyps, v)`).
    ///
    /// Both `ser_cond` and `cond_to_hyps_checked` call this exact helper so Lean's `condHyps`
    /// hypothesis count/order and Rust's `hyps` vector can NEVER desynchronize!
    pub(crate) fn nonneg_zero_cmp_var<'b>(
        &self,
        op: BinOp,
        lhs: &'b PureExpr,
        rhs: &'b PureExpr,
        hyps: &[LinIneq],
    ) -> Option<(&'b PureExpr, usize, bool)> {
        if !matches!(op, BinOp::Eq | BinOp::Ne) {
            return None;
        }
        let is_zero_lit = |e: &PureExpr| matches!(e, PureExpr::Int(0, _, _) | PureExpr::Byte(0, _));
        let candidate = if is_zero_lit(rhs) && !is_zero_lit(lhs) {
            lhs
        } else if is_zero_lit(lhs) && !is_zero_lit(rhs) {
            rhs
        } else {
            return None;
        };
        let v = match candidate {
            PureExpr::Local(lid, _, _) => {
                let Ty::Scalar(sc) = self.f.locals[lid.0 as usize].ty else {
                    return None;
                };
                if !sc.is_int() || sc.is_signed() {
                    return None;
                }
                *self.vmap.local_var.get(lid)?
            }
            PureExpr::SliceLen { slice, .. } => *self.vmap.len_var.get(slice)?,
            PureExpr::ContainerLen { container, .. } => *self.vmap.len_var.get(container)?,
            _ => return None,
        };
        if !self.var_is_nonneg(hyps, v) {
            return None;
        }
        Some((candidate, v, op == BinOp::Ne))
    }

    fn var_is_nonneg(&self, hyps: &[LinIneq], v: usize) -> bool {
        if hyps.iter().any(|h| h.coeffs.len() == 1 && h.coeffs.get(&v) == Some(&-1) && h.rhs <= 0) {
            return true;
        }
        let goal = LinIneq::from_terms([(v, -1)], 0);
        crate::cert_extract::extract_proof_cert(hyps, &goal).is_some()
    }

    pub(crate) fn ser_cond(&mut self, c: &PureExpr, hyps: &[LinIneq]) -> String {
        match c {
            PureExpr::Bool(b, _) => format!("(bool {b})"),
            PureExpr::Unary { op: UnaryOp::Not, expr, .. } => {
                format!("(not {})", self.ser_cond(expr, hyps))
            }
            PureExpr::Binary { op: BinOp::And, lhs, rhs, .. } => {
                let ls = self.ser_cond(lhs, hyps);
                let mut h2 = hyps.to_vec();
                h2.extend(self.cond_to_hyps_in(lhs, true, hyps));
                let rs = self.ser_cond(rhs, &h2);
                format!("(and {ls} {rs})")
            }
            PureExpr::Binary { op: BinOp::Or, lhs, rhs, .. } => {
                let ls = self.ser_cond(lhs, hyps);
                let mut h2 = hyps.to_vec();
                h2.extend(self.cond_to_hyps_in(lhs, false, hyps));
                let rs = self.ser_cond(rhs, &h2);
                format!("(or {ls} {rs})")
            }
            PureExpr::Binary { op: BinOp::Le, lhs, rhs, .. } => {
                format!("(le {} {})", self.ser_cexpr(lhs, hyps), self.ser_cexpr(rhs, hyps))
            }
            PureExpr::Binary { op: BinOp::Lt, lhs, rhs, .. } => {
                format!("(lt {} {})", self.ser_cexpr(lhs, hyps), self.ser_cexpr(rhs, hyps))
            }
            PureExpr::Binary { op: BinOp::Ge, lhs, rhs, .. } => {
                format!("(le {} {})", self.ser_cexpr(rhs, hyps), self.ser_cexpr(lhs, hyps))
            }
            PureExpr::Binary { op: BinOp::Gt, lhs, rhs, .. } => {
                format!("(lt {} {})", self.ser_cexpr(rhs, hyps), self.ser_cexpr(lhs, hyps))
            }
            PureExpr::Binary { op: op @ (BinOp::Eq | BinOp::Ne), lhs, rhs, .. } => {
                if let Some((var_expr, _, is_ne)) = self.nonneg_zero_cmp_var(*op, lhs, rhs, hyps) {
                    let vs = self.ser_cexpr(var_expr, hyps);
                    let ty_tag = match var_expr.ty() {
                        Ty::Scalar(sc) => scalar_tag_lean(sc),
                        _ => "u32",
                    };
                    if is_ne {
                        format!("(not (le {vs} (lit 0 {ty_tag})))")
                    } else {
                        format!("(le {vs} (lit 0 {ty_tag}))")
                    }
                } else if *op == BinOp::Eq {
                    format!("(eq {} {})", self.ser_cexpr(lhs, hyps), self.ser_cexpr(rhs, hyps))
                } else {
                    format!("(ne {} {})", self.ser_cexpr(lhs, hyps), self.ser_cexpr(rhs, hyps))
                }
            }
            _ => {
                if expr_has_trap_site(c) {
                    let es = self.ser_cexpr(c, hyps);
                    format!("(and (eq {es} {es}) opaque)")
                } else {
                    "opaque".into()
                }
            }
        }
    }

    /// Extract Lean-exact `condHyps` for `c` when serialized against `hyps` (matching `ser_cond`'s
    /// guarded unsigned zero normalization 1-for-1 so Farkas hypothesis indices stay aligned!).
    pub(crate) fn cond_to_hyps_in(&self, c: &PureExpr, want_true: bool, hyps: &[LinIneq]) -> Vec<LinIneq> {
        match (c, want_true) {
            (PureExpr::Bool(b, _), wt) => {
                if *b == wt { vec![] } else { vec![LinIneq::from_terms([], -1)] }
            }
            (PureExpr::Unary { op: UnaryOp::Not, expr, .. }, wt) => self.cond_to_hyps_in(expr, !wt, hyps),
            (PureExpr::Binary { op: BinOp::And, lhs, rhs, .. }, true) => {
                let mut v = self.cond_to_hyps_in(lhs, true, hyps);
                let mut h2 = hyps.to_vec();
                h2.extend(v.iter().cloned());
                v.extend(self.cond_to_hyps_in(rhs, true, &h2));
                v
            }
            (PureExpr::Binary { op: BinOp::Or, lhs, rhs, .. }, false) => {
                let mut v = self.cond_to_hyps_in(lhs, false, hyps);
                let mut h2 = hyps.to_vec();
                h2.extend(v.iter().cloned());
                v.extend(self.cond_to_hyps_in(rhs, false, &h2));
                v
            }
            (PureExpr::Binary { op: op @ (BinOp::Eq | BinOp::Ne), lhs, rhs, .. }, wt) => {
                if let Some((_, v, is_ne)) = self.nonneg_zero_cmp_var(*op, lhs, rhs, hyps) {
                    // `(le v 0)` when `le_true`, `(not (le v 0))` when `!le_true`!
                    let le_true = wt ^ is_ne;
                    let ve = LinExprLocal { terms: vec![(v, 1)], c: 0 };
                    let z = LinExprLocal { terms: vec![], c: 0 };
                    if le_true {
                        vec![LinExprLocal::mk_le(&ve, &z, 0)]
                    } else {
                        vec![LinExprLocal::mk_le(&z, &ve, -1)]
                    }
                } else if (*op == BinOp::Eq && wt) || (*op == BinOp::Ne && !wt) {
                    if let (Some(a), Some(b)) = (self.linearize_exact(lhs), self.linearize_exact(rhs)) {
                        vec![LinExprLocal::mk_le(&a, &b, 0), LinExprLocal::mk_le(&b, &a, 0)]
                    } else {
                        vec![]
                    }
                } else {
                    vec![]
                }
            }
            _ => self.cond_to_hyps(c, want_true),
        }
    }

    // @ref LLP 0049.015.001#revision — keep this extension out of ordinary
    // guards, assignment and postconditions. Even x*3 == x*3 can trap.
    fn extent_operand(&self, e: &PureExpr, ranges: &mut Vec<LinIneq>) -> Option<LinExprLocal> {
        let word = Ty::Scalar(ScalarTy::U32);
        let max = i128::from(u32::MAX);
        let leaf = |x: &PureExpr| {
            if x.ty() != word {
                return None;
            }
            match x {
                PureExpr::Int(n, _, _) if (0..=max).contains(n) => self.linearize_exact(x),
                PureExpr::Local(..) | PureExpr::SliceLen { .. } => self.linearize_exact(x),
                _ => None,
            }
        };
        let PureExpr::Binary { op: BinOp::Mul, lhs, rhs, ty, .. } = e else {
            return leaf(e);
        };
        if *ty != word {
            return None;
        }
        let (factor, input) = if matches!(**lhs, PureExpr::Int(..)) {
            (leaf(lhs)?, leaf(rhs)?)
        } else {
            (leaf(rhs)?, leaf(lhs)?)
        };
        if !factor.terms.is_empty() {
            return None;
        }
        // Leaves have at most one unit term. Both literal inputs fit u32.
        let product = LinExprLocal {
            terms: input.terms.into_iter().map(|(id, _)| (id, factor.c)).collect(),
            c: input.c * factor.c,
        };
        let literal = |c| LinExprLocal { terms: vec![], c };
        ranges.push(LinExprLocal::mk_le(&literal(0), &product, 0));
        ranges.push(LinExprLocal::mk_le(&product, &literal(max), 0));
        Some(product)
    }

    fn comparison(op: BinOp, positive: bool, a: &LinExprLocal, b: &LinExprLocal) -> Option<Vec<LinIneq>> {
        let le = LinExprLocal::mk_le;
        Some(match (op, positive) {
            (BinOp::Eq, true) | (BinOp::Ne, false) => vec![le(a, b, 0), le(b, a, 0)],
            (BinOp::Le, true) | (BinOp::Gt, false) => vec![le(a, b, 0)],
            (BinOp::Lt, true) | (BinOp::Ge, false) => vec![le(a, b, -1)],
            (BinOp::Ge, true) | (BinOp::Lt, false) => vec![le(b, a, 0)],
            (BinOp::Gt, true) | (BinOp::Le, false) => vec![le(b, a, -1)],
            _ => return None,
        })
    }

    pub(crate) fn requires_goals(&self, c: &PureExpr) -> Option<Vec<LinIneq>> {
        self.clause_goals(c, true, true)
    }

    pub(crate) fn ensures_goals(&self, c: &PureExpr) -> Option<Vec<LinIneq>> {
        self.clause_goals(c, true, false)
    }

    // Dropping an unsupported conjunct is conservative for an assumption,
    // but would prove only part of a promised result. Preserve the whole
    // clause or report it as unsupported. Checked arithmetic inside the
    // specification must also stay in range, even in a tautology.
    fn clause_goals(&self, c: &PureExpr, positive: bool, entry: bool) -> Option<Vec<LinIneq>> {
        match (c, positive) {
            (PureExpr::Bool(b, _), want) => Some(vec![LinIneq::from_terms([], if *b == want { 0 } else { -1 })]),
            (
                PureExpr::Unary {
                    op: UnaryOp::Not,
                    expr,
                    ..
                },
                want,
            ) => self.clause_goals(expr, !want, entry),
            (
                PureExpr::Binary {
                    op: BinOp::And,
                    lhs,
                    rhs,
                    ..
                },
                true,
            )
            | (
                PureExpr::Binary {
                    op: BinOp::Or,
                    lhs,
                    rhs,
                    ..
                },
                false,
            ) => {
                let mut goals = self.clause_goals(lhs, positive, entry)?;
                goals.extend(self.clause_goals(rhs, positive, entry)?);
                Some(goals)
            }
            (PureExpr::Binary { op, lhs, rhs, .. }, _) => {
                let mut goals = self.cond_to_hyps(c, positive);
                if goals.is_empty() {
                    if !entry {
                        return None;
                    }
                    let a = self.extent_operand(lhs, &mut goals)?;
                    let b = self.extent_operand(rhs, &mut goals)?;
                    goals.extend(Self::comparison(*op, positive, &a, &b)?);
                } else {
                    self.contract_ranges(lhs, &mut goals)?;
                    self.contract_ranges(rhs, &mut goals)?;
                }
                Some(goals)
            }
            _ => None,
        }
    }

    fn contract_ranges(&self, e: &PureExpr, goals: &mut Vec<LinIneq>) -> Option<()> {
        if !e.ty().is_int() {
            return None;
        }
        match e {
            PureExpr::FieldGet { .. } if self.vmap.field_slot(e).is_some() => {}
            PureExpr::Int(..)
            | PureExpr::Byte(..)
            | PureExpr::Local(..)
            | PureExpr::ResultVal(..)
            | PureExpr::SliceLen { .. }
            | PureExpr::ContainerLen { .. } => {}
            PureExpr::Binary {
                op: BinOp::Add | BinOp::Sub,
                lhs,
                rhs,
                ty: Ty::Scalar(ty),
                ..
            } => {
                self.contract_ranges(lhs, goals)?;
                self.contract_ranges(rhs, goals)?;
                let (lo, hi) = ty.bounds()?;
                let value = self.linearize_exact(e)?;
                let literal = |c| LinExprLocal { terms: vec![], c };
                goals.push(LinExprLocal::mk_le(&literal(lo), &value, 0));
                goals.push(LinExprLocal::mk_le(&value, &literal(hi), 0));
            }
            _ => return None,
        }
        Some(())
    }

    pub(crate) fn cond_to_hyps(&self, c: &PureExpr, want_true: bool) -> Vec<LinIneq> {
        match (c, want_true) {
            (PureExpr::Bool(b, _), wt) => {
                if *b == wt { vec![] } else { vec![LinIneq::from_terms([], -1)] }
            }
            (PureExpr::Unary { op: UnaryOp::Not, expr, .. }, wt) => self.cond_to_hyps(expr, !wt),
            (PureExpr::Binary { op: BinOp::And, lhs, rhs, .. }, true) => {
                let mut v = self.cond_to_hyps(lhs, true);
                v.extend(self.cond_to_hyps(rhs, true));
                v
            }
            (PureExpr::Binary { op: BinOp::Or, lhs, rhs, .. }, false) => {
                let mut v = self.cond_to_hyps(lhs, false);
                v.extend(self.cond_to_hyps(rhs, false));
                v
            }
            (PureExpr::Binary { op, lhs, rhs, .. }, _) => {
                let (Some(a), Some(b)) = (self.linearize_exact(lhs), self.linearize_exact(rhs)) else {
                    return vec![];
                };
                Self::comparison(*op, want_true, &a, &b).unwrap_or_default()
            }
            _ => vec![],
        }
    }
}

pub(crate) fn expr_has_trap_site(e: &PureExpr) -> bool {
    match e {
        PureExpr::Cast { expr, .. } | PureExpr::FieldGet { base: expr, .. } | PureExpr::ErrorWrap { inner: expr, .. } => {
            expr_has_trap_site(expr)
        }
        PureExpr::Unary { op, expr, ty, .. } => {
            (*op == UnaryOp::Neg && matches!(ty, Ty::Scalar(ScalarTy::I32 | ScalarTy::I64)))
                || expr_has_trap_site(expr)
        }
        PureExpr::Binary { op, lhs, rhs, ty, .. } => {
            (matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem) && ty.is_int())
                || expr_has_trap_site(lhs)
                || expr_has_trap_site(rhs)
        }
        PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
            fields.iter().any(expr_has_trap_site)
        }
        PureExpr::WhenIs { scrutinee, body, .. } => {
            expr_has_trap_site(scrutinee) || expr_has_trap_site(body)
        }
        PureExpr::Forall { guard, body, .. } => {
            expr_has_trap_site(guard) || expr_has_trap_site(body)
        }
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
        | PureExpr::Hole { .. } => false,
    }
}
