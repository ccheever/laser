//! Total `TypedIR -> CheckIr` Serializer & Cutpoint Witness Producer (`.lsrw v1`, `LLP 0019.000 §1.1`).
//!
//! Enforces all Step 5.0 structural invariants:
//! 1. Reads module-unique intrinsic `site_id`s directly off `TypedIR` nodes (assigned once by
//!    `laser_ir::assign_site_ids` — zero parallel positional recounting!).
//! 2. Wildcard-free total lowering across EVERY `IrStmt` variant (`ArenaNew`/`PoolNew`,
//!    `ArenaPush`/`PoolInsert`/`PoolRemove`, `CageLoad`/`PoolGet`, `BuiltinCall`, `Match`,
//!    `SwitchInt`, `SliceStore`/`ArenaSet` value evaluation, `ForCounted` + `continue` shifting!).
//! 3. Uniform 1-to-1 parameter & argument arity (emitting placeholder `(dummyVar u32)` for
//!    non-scalar/non-len params like `f64`/`Record`/`bool` so `cf.params.length == args.length`).
//! 4. Updated `(havoc ((v lo hi) ...))` and `(call ... ((v lo hi) ...))` range-tagged havocs,
//!    including `inout`/`out`/`move` container `lenVar`s!
//!
//! @ref LLP 0019.000#11-step-50--oracle-indexed-big-step-soundness-over-checkir--co-evolved-checkerproducer — witness.rs

use std::collections::{BTreeMap, BTreeSet};

use laser_ir::*;
use laser_syntax::{BinOp, UnaryOp};

use crate::cert_extract::{extract_proof_cert, ProofCert};
use crate::domain_ops::{assume_cond, VarMap};
use crate::farkas::LinIneq;
use crate::lean_diag::{
    format_lin_ineq, summarize_hyps, LeanFnNote, LeanRejectReason, LeanSiteRecord, WitnessDiagTable,
};
use crate::lean_mask::{
    binop_tag_lean, drop_var, fmt_cert, fmt_ineq, len_range_hyps, range_hyps, scalar_tag_lean,
    shift_var_in_ineq, var_range_hyps,
};
use crate::octagon::ClosedOctagon;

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
        let mut combined: BTreeMap<usize, i128> = BTreeMap::new();
        for (v, k) in d.terms {
            let e = combined.entry(v).or_insert(0);
            *e += k;
            if *e == 0 {
                combined.remove(&v);
            }
        }
        LinIneq {
            coeffs: combined,
            rhs: off - d.c,
        }
    }
}

pub(crate) struct CalleeMeta {
    pub(crate) params: Vec<LocalId>,
    pub(crate) len_max_by_idx: Vec<(usize, i128)>,
    pub(crate) requires: Vec<PureExpr>,
    pub(crate) has_ensures: bool,
}

#[derive(Clone)]
pub(crate) struct FnWitnessBuilder<'a> {
    pub(crate) f: &'a IrFunction,
    pub(crate) vmap: VarMap,
    /// Prefix of `VarMap` variables included in inferred cutpoint candidates (`index_vars` during
    /// projected trial, `vmap.n()` on full pass — `LLP 0028.000` Step 13.0).
    pub(crate) cut_vars: usize,
    /// Set when any Lean `exprValueFitsTy` / contract / loop requirement needs full variable ranges.
    pub(crate) needs_full_ranges: bool,
    pub(crate) next_cut: u32,
    /// Next fresh `VarId` for untracked locals (past `vmap.n()` and param dummies) so a `VarMap`
    /// miss (`MAX_PACK > 32`) NEVER aliases `VarId 0` or shares one sentinel across two locals!
    pub(crate) next_sentinel_var: usize,
    pub(crate) sentinel_len_vars: BTreeMap<LocalId, usize>,
    pub(crate) sentinel_iv_vars: BTreeMap<LocalId, usize>,
    pub(crate) cutpoints: Vec<(u32, Vec<LinIneq>)>,
    pub(crate) site_certs: Vec<(u32, Vec<ProofCert>)>,
    pub(crate) cut_certs: Vec<((u32, u32), Vec<ProofCert>)>,
    pub(crate) ens_certs: Vec<(u32, Vec<ProofCert>)>,
    pub(crate) wrap_certs: Vec<(u32, (ProofCert, ProofCert))>,
    pub(crate) callee_meta: &'a BTreeMap<FnId, CalleeMeta>,
    pub(crate) local_names: BTreeMap<LocalId, String>,
    pub(crate) diag_sites: BTreeMap<u32, LeanSiteRecord>,
    pub(crate) diag_notes: Vec<LeanFnNote>,
    /// Tracks whether a non-linear / wrapping guard was dropped by `cond_to_hyps` in this function.
    pub(crate) nonlinear_guard_hint: Option<String>,
    /// Tight `(lo, hi)` bounds for untracked `__tN` temporaries returned by bounded pure builtins
    /// (`ctz32`, `ctz64`, `v128_first_msb_u8`), lowered to Lean `(havoc ((dv lo hi)))` on `Let`/`Assign`!
    pub(crate) builtin_tmp_bounds: BTreeMap<LocalId, (i128, i128)>,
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

    pub(crate) fn explain_non_linear_expr(e: &PureExpr) -> (LeanRejectReason, &'static str, &'static str) {
        match e {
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

    pub(crate) fn linearize_exact(&self, e: &PureExpr) -> Option<LinExprLocal> {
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
            PureExpr::ResultVal(_, _) => {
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

    /// Mirrors `Checker.lean`'s `exprValueFitsTy hyps dstTy e` exactly so `apply_assign_hyps`
    /// and `slice_tail`/`slice_take` track identical hypotheses to the Lean checker!
    pub(crate) fn expr_value_fits_ty(&self, hyps: &[LinIneq], dst_ty: ScalarTy, e: &PureExpr) -> bool {
        let (lo, hi) = dst_ty.bounds().unwrap_or((0, u32::MAX as i128));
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
                        format!("(bin _ band (bin _ band {inner} (lit 0 {st}) {st}) (opaque {st}) {st})")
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
                    if matches!(op, BinOp::Add | BinOp::Sub) {
                        if let (Some(a), Some(b), Some((tlo, thi))) =
                            (self.linearize_exact(lhs), self.linearize_exact(rhs), st.bounds())
                        {
                            let s = if *op == BinOp::Add { a.add(&b) } else { a.sub(&b) };
                            let g_lo = LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: tlo }, &s, 0);
                            let g_hi = LinExprLocal::mk_le(&s, &LinExprLocal { terms: vec![], c: thi }, 0);
                            let p1 = extract_proof_cert(hyps, &g_lo);
                            let p2 = extract_proof_cert(hyps, &g_hi);
                            if let (Some(p1), Some(p2)) = (p1, p2) {
                                self.site_certs.push((sid, vec![p1, p2]));
                                self.record_site_diag(
                                    sid, "arith_overflow", *span, true, None,
                                    format!("{} && {}", format_lin_ineq(&g_lo, &self.vmap, &self.local_names), format_lin_ineq(&g_hi, &self.vmap, &self.local_names)),
                                    String::new(),
                                );
                            } else {
                                let missing = if extract_proof_cert(hyps, &g_lo).is_none() { &g_lo } else { &g_hi };
                                let goal_s = format_lin_ineq(missing, &self.vmap, &self.local_names);
                                let facts_s = summarize_hyps(hyps, &self.vmap, &self.local_names, 6);
                                let (reason, hint) = if let Some(ref gh) = self.nonlinear_guard_hint {
                                    (LeanRejectReason::NonlinearOrWrap, gh.clone())
                                } else {
                                    (
                                        LeanRejectReason::CertMissing,
                                        format!("Add a `requires:`, `invariant`, or branch guard establishing `{goal_s}` (or use wrapping `+%`/`-%` if wraparound is intended)."),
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
                            let (reason, why, hint) = Self::explain_non_linear_expr(bad);
                            self.record_site_diag(
                                sid, "arith_overflow", *span, false, Some(reason),
                                why.into(), hint.into(),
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
                                "checked integer multiplication (`*`) is non-linear in Lean CheckIr",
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
                if expr_has_trap_site(base) {
                    let bs = self.ser_cexpr(base, hyps);
                    format!("(bin _ band (bin _ band {bs} (lit 0 {st}) {st}) (opaque {st}) {st})")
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
                    Some(a) => format!("(bin _ band (bin _ band {a} (lit 0 u32) u32) (opaque u32) u32)"),
                    None => "(opaque u32)".into(),
                }
            }
            PureExpr::Unary { expr, .. } => {
                let st = match e.ty() { Ty::Scalar(s) => scalar_tag_lean(s), _ => "u32" };
                if expr_has_trap_site(expr) {
                    let es = self.ser_cexpr(expr, hyps);
                    format!("(bin _ band (bin _ band {es} (lit 0 {st}) {st}) (opaque {st}) {st})")
                } else {
                    format!("(opaque {st})")
                }
            }
            PureExpr::ErrorWrap { inner, .. } => {
                if expr_has_trap_site(inner) {
                    let es = self.ser_cexpr(inner, hyps);
                    format!("(bin _ band (bin _ band {es} (lit 0 u32) u32) (opaque u32) u32)")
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
                    Some(a) => format!("(bin _ band (bin _ band {a} (lit 0 u32) u32) (opaque u32) u32)"),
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
                    Some(a) => format!("(bin _ band (bin _ band {a} (lit 0 u32) u32) (opaque u32) u32)"),
                    None => "(opaque u32)".into(),
                }
            }
            PureExpr::Float(_, _, _)
            | PureExpr::Bool(_, _)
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

    pub(crate) fn ser_cond(&mut self, c: &PureExpr, hyps: &[LinIneq]) -> String {
        match c {
            PureExpr::Bool(b, _) => format!("(bool {b})"),
            PureExpr::Unary { op: UnaryOp::Not, expr, .. } => {
                format!("(not {})", self.ser_cond(expr, hyps))
            }
            PureExpr::Binary { op: BinOp::And, lhs, rhs, .. } => {
                let ls = self.ser_cond(lhs, hyps);
                let mut h2 = hyps.to_vec();
                h2.extend(self.cond_to_hyps(lhs, true));
                let rs = self.ser_cond(rhs, &h2);
                format!("(and {ls} {rs})")
            }
            PureExpr::Binary { op: BinOp::Or, lhs, rhs, .. } => {
                let ls = self.ser_cond(lhs, hyps);
                let mut h2 = hyps.to_vec();
                h2.extend(self.cond_to_hyps(lhs, false));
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
            PureExpr::Binary { op: BinOp::Eq, lhs, rhs, .. } => {
                format!("(eq {} {})", self.ser_cexpr(lhs, hyps), self.ser_cexpr(rhs, hyps))
            }
            PureExpr::Binary { op: BinOp::Ne, lhs, rhs, .. } => {
                format!("(ne {} {})", self.ser_cexpr(lhs, hyps), self.ser_cexpr(rhs, hyps))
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

    pub(crate) fn cond_to_hyps(&self, c: &PureExpr, want_true: bool) -> Vec<LinIneq> {
        match (c, want_true) {
            (PureExpr::Bool(b, _), wt) => {
                if *b == wt { vec![] } else { vec![LinIneq { coeffs: BTreeMap::new(), rhs: -1 }] }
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
            (PureExpr::Binary { op: BinOp::Le, lhs, rhs, .. }, true)
            | (PureExpr::Binary { op: BinOp::Ge, lhs: rhs, rhs: lhs, .. }, true) => {
                if let (Some(a), Some(b)) = (self.linearize_exact(lhs), self.linearize_exact(rhs)) {
                    vec![LinExprLocal::mk_le(&a, &b, 0)]
                } else { vec![] }
            }
            (PureExpr::Binary { op: BinOp::Le, lhs, rhs, .. }, false)
            | (PureExpr::Binary { op: BinOp::Ge, lhs: rhs, rhs: lhs, .. }, false) => {
                if let (Some(a), Some(b)) = (self.linearize_exact(lhs), self.linearize_exact(rhs)) {
                    vec![LinExprLocal::mk_le(&b, &a, -1)]
                } else { vec![] }
            }
            (PureExpr::Binary { op: BinOp::Lt, lhs, rhs, .. }, true)
            | (PureExpr::Binary { op: BinOp::Gt, lhs: rhs, rhs: lhs, .. }, true) => {
                if let (Some(a), Some(b)) = (self.linearize_exact(lhs), self.linearize_exact(rhs)) {
                    vec![LinExprLocal::mk_le(&a, &b, -1)]
                } else { vec![] }
            }
            (PureExpr::Binary { op: BinOp::Lt, lhs, rhs, .. }, false)
            | (PureExpr::Binary { op: BinOp::Gt, lhs: rhs, rhs: lhs, .. }, false) => {
                if let (Some(a), Some(b)) = (self.linearize_exact(lhs), self.linearize_exact(rhs)) {
                    vec![LinExprLocal::mk_le(&b, &a, 0)]
                } else { vec![] }
            }
            (PureExpr::Binary { op: BinOp::Eq, lhs, rhs, .. }, true)
            | (PureExpr::Binary { op: BinOp::Ne, lhs, rhs, .. }, false) => {
                if let (Some(a), Some(b)) = (self.linearize_exact(lhs), self.linearize_exact(rhs)) {
                    vec![LinExprLocal::mk_le(&a, &b, 0), LinExprLocal::mk_le(&b, &a, 0)]
                } else { vec![] }
            }
            _ => vec![],
        }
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
        out
    }

    pub(crate) fn prove_goals(&self, hyps: &[LinIneq], target: &[LinIneq]) -> Vec<ProofCert> {
        let mut prover = crate::cert_extract::Prover::new(hyps);
        target.iter().filter_map(|g| prover.prove(g)).collect()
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
            let p2 = extract_proof_cert(hyps, &g_hi);
            if let (Some(p1), Some(p2)) = (p1, p2) {
                self.site_certs.push((sid, vec![p1, p2]));
                self.record_site_diag(
                    sid, site_kind, span, true, None,
                    format_lin_ineq(&g_hi, &self.vmap, &self.local_names),
                    String::new(),
                );
            } else {
                let missing = if extract_proof_cert(hyps, &g_hi).is_none() { &g_hi } else { &g_lo };
                let goal_s = format_lin_ineq(missing, &self.vmap, &self.local_names);
                let facts_s = summarize_hyps(hyps, &self.vmap, &self.local_names, 6);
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
                    format!("cannot prove `{goal_s}` from cutpoint facts: {facts_s}"),
                    hint,
                );
            }
        } else {
            let (reason, why, hint) = Self::explain_non_linear_expr(idx);
            let final_hint = if let Some(ref gh) = self.nonlinear_guard_hint {
                format!("{hint} (enclosing guard note: {gh})")
            } else {
                hint.to_string()
            };
            self.record_site_diag(
                sid, site_kind, span, false, Some(reason),
                why.into(), final_hint,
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
            return vec![LinIneq { coeffs: BTreeMap::new(), rhs: -1 }];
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
    ) -> (Self, Vec<String>) {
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
                        Some(LeanRejectReason::ConservativeOp | LeanRejectReason::RecursiveOrForwardCall)
                    )
            });
            if !missing && !projected.needs_full_ranges && projected.diag_notes.is_empty() {
                return (projected, body);
            }
            diag_table.retries += 1;
        }
        let body = self.ser_stmts(&self.f.body, &mut hyps, &mut oct, None, None, None, tag);
        (self, body)
    }

    pub(crate) fn local_len_range(&self, lid: LocalId) -> (i128, i128) {
        match self.f.locals[lid.0 as usize].ty {
            Ty::FixedArray { len, .. } => (len as i128, len as i128),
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

/// Public `VarMap` / opaque-lowering summary per function so `Pilot` trace recording is
/// driven directly from `witness.rs` (single source of truth, `LLP 0020.000 §1.3`),
/// rather than duplicating heuristic `!name.starts_with("__t")` guesses!
#[derive(Clone, Debug, Default)]
pub struct FnTraceSchedule {
    pub tracked_locals: BTreeSet<LocalId>,
    pub tracked_lens: BTreeSet<LocalId>,
}

/// Compute the exact per-function `FnTraceSchedule` matching `build_module_lsrw`.
pub fn build_module_trace_schedules(module: &IrModule) -> BTreeMap<FnId, FnTraceSchedule> {
    module
        .functions
        .iter()
        .map(|f| {
            let vmap = VarMap::build(f);
            (
                f.id,
                FnTraceSchedule {
                    tracked_locals: vmap.local_var.keys().copied().collect(),
                    tracked_lens: vmap.len_var.keys().copied().collect(),
                },
            )
        })
        .collect()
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
    let callee_meta: BTreeMap<FnId, CalleeMeta> = module
        .functions
        .iter()
        .map(|f| {
            let mut len_max_by_idx = Vec::new();
            for (idx, &pid) in f.params.iter().enumerate() {
                let ty = f.locals[pid.0 as usize].ty;
                let max_len = match ty {
                    Ty::FixedArray { len, .. } => Some(len as i128),
                    Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_) => {
                        Some(i32::MAX as i128)
                    }
                    Ty::Slice { .. } | Ty::SlabView(_) => Some(u32::MAX as i128),
                    _ => None,
                };
                if let Some(ml) = max_len {
                    len_max_by_idx.push((idx, ml));
                }
            }
            (
                f.id,
                CalleeMeta {
                    params: f.params.clone(),
                    len_max_by_idx,
                    requires: f.requires.clone(),
                    has_ensures: !f.ensures.is_empty(),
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

    for f in &module.functions {
        let vmap = VarMap::build(f);
        let mut next_dummy_var = vmap.n() + 1;
        let mut oct = ClosedOctagon::top(vmap.n());
        let mut entry_hyps = Vec::new();
        let mut params_s = Vec::new();
        let mut lparams_s = Vec::new();

        // Emit `params` 1-to-1 with `f.params` (using fresh dummy `(v u32)` for non-scalar /
        // non-len params like `f64`/`bool`/`Record`) so `cf.params.length == args.length` ALWAYS!
        for &pid in &f.params {
            let l = &f.locals[pid.0 as usize];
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
                    Ty::FixedArray { len, .. } => len as i128,
                    Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_) => {
                        i32::MAX as i128
                    }
                    _ => u32::MAX as i128,
                };
                lparams_s.push(format!("({lv} {max_len})"));
                if let Ty::FixedArray { len, .. } = l.ty {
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
            .map(|l| (l.id, l.name.clone()))
            .collect();
        let cut_vars = vmap.n();
        let b = FnWitnessBuilder {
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
            ens_certs: Vec::new(),
            wrap_certs: Vec::new(),
            callee_meta: &callee_meta,
            local_names,
            diag_sites: BTreeMap::new(),
            diag_notes: Vec::new(),
            nonlinear_guard_hint: None,
            builtin_tmp_bounds: BTreeMap::new(),
        };
        let mut reqs_s = Vec::new();
        for req in &f.requires {
            for h in b.cond_to_hyps(req, true) {
                reqs_s.push(fmt_ineq(&h));
                entry_hyps.push(h);
            }
        }
        let mut enss_s = Vec::new();
        for ens in &f.ensures {
            for h in b.cond_to_hyps(ens, true) {
                enss_s.push(fmt_ineq(&h));
            }
        }

        let mut body_stmts = Vec::new();
        for l in &f.locals {
            if let Ty::FixedArray { len, .. } = l.ty {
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
        let (b, body) = b.serialize_body(entry_hyps, oct, init_tag, &mut diag_table);
        body_stmts.extend(body);

        let ret_ty_s = match f.ret_ty {
            Ty::Scalar(sc) if sc != ScalarTy::Unit && sc != ScalarTy::Bool => scalar_tag_lean(sc),
            _ => "_",
        };
        let rv_s = b.vmap.result_var.map(|v| v.to_string()).unwrap_or_else(|| "_".into());
        fn_irs.push(format!(
            "(fn \"{}\" {} ({}) ({}) {ret_ty_s} {rv_s} ({}) ({}) ({}))",
            f.name,
            f.id.0,
            params_s.join(" "),
            lparams_s.join(" "),
            reqs_s.join(" "),
            enss_s.join(" "),
            body_stmts.join(" "),
        ));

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
        let ecs_s: Vec<String> = b
            .ens_certs
            .iter()
            .map(|(ei, cs)| {
                let css: Vec<String> = cs.iter().map(fmt_cert).collect();
                format!("({ei} ({}))", css.join(" "))
            })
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
        for (sid, rec) in b.diag_sites {
            diag_table.sites.insert((f.id.0, sid), rec);
        }
        diag_table.fn_notes.extend(b.diag_notes);
    }

    let lsrw = format!(
        "(lsrw_v1 \"{}\" \"{ir_hash}\" \"{spec_hash}\" ({}) ({}))\n",
        module.name,
        fn_irs.join(" "),
        fn_wits.join(" "),
    );
    (lsrw, total_sites, diag_table)
}

#[cfg(test)]
#[path = "witness_tests.rs"]
mod tests;
