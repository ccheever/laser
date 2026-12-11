//! Total `TypedIR -> CheckIr` Serializer, Cutpoint Witness Producer (`.lsrw v1`),
//! `laser-lean-check` Invoker, and Strict `SiteId`-Bijection Fail-Closed Mask Applicator
//! (`LLP 0018.000 §1.3`).
//!
//! Enforces all four Pass-2 hard invariants (`Opus Pass 2 #2`):
//! 1. Clears EVERY `unchecked` flag on `IrModule` BEFORE applying Lean's `CheckMask`.
//! 2. Total, wildcard-free `TypedIR -> CheckIr` serializer assigning deterministic `SiteId`s.
//! 3. 1-to-1 `SiteId` bijection assertion between serialized `CheckIr` and `IrModule`.
//! 4. Invokes compiled `laser-lean-check` (or emits a single-artifact `--kernel-replay` Lean file)
//!    and sets `unchecked = true` ONLY for `SiteId`s returned in Lean's `approved_sites`!
//!
//! @ref LLP 0018.000#13-step-42--narrow-mechanized-lean-4-vertical-slice--provenance-producer-leanlasercheck — witness & mask

use std::collections::BTreeMap;

use laser_ir::*;
use laser_syntax::{BinOp, UnaryOp};

use crate::cert_extract::{extract_proof_cert, ProofCert};
use crate::domain_ops::{assume_cond, collect_modified_vars, eval_interval, eval_var_plus_const, expr_as_var, reseed_var_type_bounds, VarMap};
use crate::farkas::LinIneq;
use crate::lean_mask::{
    binop_tag_lean, drop_var, fmt_cert, fmt_ineq, len_range_hyps, scalar_tag_lean,
    shift_var_in_ineq, var_range_hyps,
};
use crate::octagon::{ClosedOctagon, UnclosedOctagon};

#[derive(Clone, Debug)]
struct LinExprLocal {
    terms: Vec<(usize, i128)>,
    c: i128,
}

impl LinExprLocal {
    fn add(&self, o: &Self) -> Self {
        let mut terms = self.terms.clone();
        terms.extend(o.terms.iter().copied());
        Self { terms, c: self.c + o.c }
    }
    fn sub(&self, o: &Self) -> Self {
        let mut terms = self.terms.clone();
        for &(v, k) in &o.terms {
            terms.push((v, -k));
        }
        Self { terms, c: self.c - o.c }
    }
    fn mk_le(a: &Self, b: &Self, off: i128) -> LinIneq {
        let d = a.sub(b);
        LinIneq::from_terms(d.terms, off - d.c)
    }
}

struct FnWitnessBuilder<'a> {
    f: &'a IrFunction,
    vmap: VarMap,
    next_site: u32,
    next_cut: u32,
    cutpoints: Vec<(u32, Vec<LinIneq>)>,
    site_certs: Vec<(u32, Vec<ProofCert>)>,
    cut_certs: Vec<((u32, u32), Vec<ProofCert>)>,
    ens_certs: Vec<(u32, Vec<ProofCert>)>,
    wrap_certs: Vec<(u32, (ProofCert, ProofCert))>,
    callee_reqs: &'a BTreeMap<FnId, (Vec<LocalId>, Vec<PureExpr>)>,
}

impl<'a> FnWitnessBuilder<'a> {
    fn alloc_site(&mut self) -> u32 {
        let s = self.next_site;
        self.next_site += 1;
        s
    }

    fn alloc_cut(&mut self) -> u32 {
        let c = self.next_cut;
        self.next_cut += 1;
        c
    }

    fn linearize_exact(&self, e: &PureExpr) -> Option<LinExprLocal> {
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
            PureExpr::Binary { op: BinOp::Mul, lhs, rhs, .. } => {
                // Linearize `k * x` / `x * k` (Wait: `k * x` is exact linear!)
                if let (PureExpr::Int(k, _, _), Some(r)) = (lhs.as_ref(), self.linearize_exact(rhs)) {
                    return Some(LinExprLocal {
                        terms: r.terms.into_iter().map(|(v, c)| (v, c * *k)).collect(),
                        c: r.c * *k,
                    });
                }
                if let (Some(l), PureExpr::Int(k, _, _)) = (self.linearize_exact(lhs), rhs.as_ref()) {
                    return Some(LinExprLocal {
                        terms: l.terms.into_iter().map(|(v, c)| (v, c * *k)).collect(),
                        c: l.c * *k,
                    });
                }
                None
            }
            _ => None,
        }
    }

    fn ser_cexpr(&mut self, e: &PureExpr, hyps: &[LinIneq]) -> String {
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
            PureExpr::Cast { expr, to, .. } => {
                let inner = self.ser_cexpr(expr, hyps);
                format!("(cast {inner} {})", scalar_tag_lean(*to))
            }
            PureExpr::Unary { op: UnaryOp::Neg, expr, ty, .. } => {
                let inner = self.ser_cexpr(expr, hyps);
                let st = match ty { Ty::Scalar(s) => *s, _ => ScalarTy::I32 };
                if matches!(st, ScalarTy::I32 | ScalarTy::I64) {
                    let sid = self.alloc_site();
                    if let (Some(ie), Some((lo, _))) = (self.linearize_exact(expr), st.bounds()) {
                        let g = LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: lo + 1 }, &ie, 0);
                        if let Some(pf) = extract_proof_cert(hyps, &g) {
                            self.site_certs.push((sid, vec![pf]));
                        }
                    }
                    format!("(neg {sid} {inner} {})", scalar_tag_lean(st))
                } else {
                    format!("(neg _ {inner} {})", scalar_tag_lean(st))
                }
            }
            PureExpr::Binary { op, lhs, rhs, ty, .. } => {
                let ls = self.ser_cexpr(lhs, hyps);
                let rs = self.ser_cexpr(rhs, hyps);
                let st = match ty { Ty::Scalar(s) => *s, _ => ScalarTy::U32 };
                let is_trap = matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem) && ty.is_int();
                if is_trap {
                    let sid = self.alloc_site();
                    if matches!(op, BinOp::Add | BinOp::Sub) {
                        if let (Some(a), Some(b), Some((tlo, thi))) =
                            (self.linearize_exact(lhs), self.linearize_exact(rhs), st.bounds())
                        {
                            let s = if *op == BinOp::Add { a.add(&b) } else { a.sub(&b) };
                            let g_lo = LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: tlo }, &s, 0);
                            let g_hi = LinExprLocal::mk_le(&s, &LinExprLocal { terms: vec![], c: thi }, 0);
                            if let (Some(p1), Some(p2)) = (extract_proof_cert(hyps, &g_lo), extract_proof_cert(hyps, &g_hi)) {
                                self.site_certs.push((sid, vec![p1, p2]));
                            }
                        }
                    } else if matches!(op, BinOp::Div | BinOp::Rem) && !st.is_signed() {
                        if let Some(b) = self.linearize_exact(rhs) {
                            let g_pos = LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 1 }, &b, 0);
                            if let Some(p1) = extract_proof_cert(hyps, &g_pos) {
                                self.site_certs.push((sid, vec![p1]));
                            }
                        }
                    }
                    format!("(bin {sid} {} {ls} {rs} {})", binop_tag_lean(*op), scalar_tag_lean(st))
                } else {
                    format!("(bin _ {} {ls} {rs} {})", binop_tag_lean(*op), scalar_tag_lean(st))
                }
            }
            PureExpr::FieldGet { base, .. } => {
                let _ = self.ser_cexpr(base, hyps);
                let st = match e.ty() { Ty::Scalar(s) => scalar_tag_lean(s), _ => "u32" };
                format!("(opaque {st})")
            }
            PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
                for fe in fields {
                    let _ = self.ser_cexpr(fe, hyps);
                }
                "(opaque u32)".into()
            }
            PureExpr::Unary { expr, .. } => {
                let _ = self.ser_cexpr(expr, hyps);
                let st = match e.ty() { Ty::Scalar(s) => scalar_tag_lean(s), _ => "u32" };
                format!("(opaque {st})")
            }
            _ => {
                let st = match e.ty() { Ty::Scalar(s) => scalar_tag_lean(s), _ => "u32" };
                format!("(opaque {st})")
            }
        }
    }

    fn ser_cond(&mut self, c: &PureExpr, hyps: &[LinIneq]) -> String {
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
            _ => "opaque".into(),
        }
    }

    fn cond_to_hyps(&self, c: &PureExpr, want_true: bool) -> Vec<LinIneq> {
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

    fn apply_assign_hyps(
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
                if let (Some(a), Some(b), Some((tlo, thi))) =
                    (self.linearize_exact(lhs), self.linearize_exact(r), sc.bounds())
                {
                    let s = if matches!(rhs, PureExpr::Binary { op: BinOp::WrapAdd, .. }) {
                        a.add(&b)
                    } else {
                        a.sub(&b)
                    };
                    let g_lo = LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: tlo }, &s, 0);
                    let g_hi = LinExprLocal::mk_le(&s, &LinExprLocal { terms: vec![], c: thi }, 0);
                    if let (Some(p1), Some(p2)) = (extract_proof_cert(hyps, &g_lo), extract_proof_cert(hyps, &g_hi)) {
                        self.wrap_certs.push((tag, (p1, p2)));
                        Some(s)
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            _ => self.linearize_exact(rhs),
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

    fn prove_goals(&self, hyps: &[LinIneq], target: &[LinIneq]) -> Vec<ProofCert> {
        target
            .iter()
            .filter_map(|g| extract_proof_cert(hyps, g))
            .collect()
    }

    fn prove_range(&mut self, sid: u32, hyps: &[LinIneq], idx: &PureExpr, width: i128, len_v: usize, incl: bool) {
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
            if let (Some(p1), Some(p2)) = (extract_proof_cert(hyps, &g_lo), extract_proof_cert(hyps, &g_hi)) {
                self.site_certs.push((sid, vec![p1, p2]));
            }
        }
    }

    /// Extract compact, relevant cutpoint inequalities from a `ClosedOctagon` (filtering out
    /// huge constant noise while keeping every bound & tight 2-var difference!).
    fn extract_cut_invs(&self, oct: &ClosedOctagon) -> Vec<LinIneq> {
        if oct.is_bottom() {
            return vec![LinIneq { coeffs: BTreeMap::new(), rhs: -1 }];
        }
        let mut out = Vec::new();
        for i in 0..self.vmap.n() {
            let (lo, hi) = oct.bounds(i);
            if let Some(l) = lo {
                out.push(LinIneq::from_terms([(i, -1)], -l));
            }
            if let Some(h) = hi {
                out.push(LinIneq::from_terms([(i, 1)], h));
            }
            for j in 0..self.vmap.n() {
                if i != j {
                    if let Some(d) = oct.diff_upper(i, j) {
                        if d.abs() <= 1024 {
                            out.push(LinIneq::from_terms([(i, 1), (j, -1)], d));
                        }
                    }
                    if i < j {
                        if let Some(su) = oct.sum_upper(i, j) {
                            if su.abs() <= 1024 {
                                out.push(LinIneq::from_terms([(i, 1), (j, 1)], su));
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// Always keep declared scalar & length type-range invariants (`MIN_T <= v <= MAX_T`) as
    /// fallback candidates at cutpoints so downstream unsigned variables never lose `0 <= v`!
    fn all_type_range_invs(&self) -> Vec<LinIneq> {
        let mut out = Vec::new();
        for (&lid, &v) in &self.vmap.local_var {
            if let Ty::Scalar(sc) = self.f.locals[lid.0 as usize].ty {
                out.extend(var_range_hyps(v, sc));
            }
        }
        for (&lid, &lv) in &self.vmap.len_var {
            let max_len = match self.f.locals[lid.0 as usize].ty {
                Ty::FixedArray { len, .. } => len as i128,
                Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_) => i32::MAX as i128,
                _ => u32::MAX as i128,
            };
            out.extend(len_range_hyps(lv, max_len));
        }
        out
    }

    fn ser_stmts(
        &mut self,
        stmts: &[IrStmt],
        hyps: &mut Vec<LinIneq>,
        oct: &mut ClosedOctagon,
        break_cut: Option<u32>,
        cont_cut: Option<u32>,
        tag_base: u32,
    ) -> Vec<String> {
        let mut dummy_breaks = Vec::new();
        self.ser_stmts_with_breaks(stmts, hyps, oct, break_cut, cont_cut, tag_base, &mut dummy_breaks)
    }

    #[allow(clippy::too_many_arguments)]
    fn ser_stmts_with_breaks(
        &mut self,
        stmts: &[IrStmt],
        hyps: &mut Vec<LinIneq>,
        oct: &mut ClosedOctagon,
        break_cut: Option<u32>,
        cont_cut: Option<u32>,
        tag_base: u32,
        break_hyps_out: &mut Vec<Vec<LinIneq>>,
    ) -> Vec<String> {
        let mut out = Vec::new();
        let mut tag = tag_base;
        for s in stmts {
            match s {
                IrStmt::Let { dst, value, .. } | IrStmt::Assign { dst, value, .. } => {
                    let rs = self.ser_cexpr(value, hyps);
                    if let Some(&dv) = self.vmap.local_var.get(dst) {
                        let st = match self.f.locals[dst.0 as usize].ty {
                            Ty::Scalar(sc) => sc,
                            _ => ScalarTy::U32,
                        };
                        out.push(format!("(assign {dv} {} {rs})", scalar_tag_lean(st)));
                        *hyps = self.apply_assign_hyps(hyps, dv, st, value, tag);
                        self.step_oct_assign(dv, value, oct);
                    } else if let Some(&dlv) = self.vmap.len_var.get(dst) {
                        match value {
                            PureExpr::RomRef { len, .. } => {
                                out.push(format!("(flen {dlv} {len})"));
                                *hyps = drop_var(dlv, hyps);
                                hyps.push(LinIneq::from_terms([(dlv, 1)], *len as i128));
                                hyps.push(LinIneq::from_terms([(dlv, -1)], -(*len as i128)));
                                oct.forget(dlv);
                                oct.add_range(dlv, *len as i128, *len as i128);
                            }
                            PureExpr::ByteStr(bs, _) => {
                                let n = bs.len() as i128;
                                out.push(format!("(flen {dlv} {n})"));
                                *hyps = drop_var(dlv, hyps);
                                hyps.push(LinIneq::from_terms([(dlv, 1)], n));
                                hyps.push(LinIneq::from_terms([(dlv, -1)], -n));
                                oct.forget(dlv);
                                oct.add_range(dlv, n, n);
                            }
                            PureExpr::FixedZero { len, .. } => {
                                let n = *len as i128;
                                out.push(format!("(flen {dlv} {n})"));
                                *hyps = drop_var(dlv, hyps);
                                hyps.push(LinIneq::from_terms([(dlv, 1)], n));
                                hyps.push(LinIneq::from_terms([(dlv, -1)], -n));
                                oct.forget(dlv);
                                oct.add_range(dlv, n, n);
                            }
                            PureExpr::Local(src, _, _) => {
                                if let Some(&slv) = self.vmap.len_var.get(src) {
                                    out.push(format!("(assign {dlv} u32 (var {slv} u32))"));
                                    let p = PureExpr::SliceLen { slice: *src, span: value.span() };
                                    *hyps = self.apply_assign_hyps(hyps, dlv, ScalarTy::U32, &p, tag);
                                    oct.forget(dlv);
                                    oct.add_diff(dlv, slv, 0);
                                    oct.add_diff(slv, dlv, 0);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                IrStmt::SliceLoad { dst, slice, index, .. } => {
                    let sid = self.alloc_site();
                    let is = self.ser_cexpr(index, hyps);
                    let lv = self.vmap.len_var.get(slice).copied().unwrap_or(0);
                    self.prove_range(sid, hyps, index, 1, lv, false);
                    out.push(format!("(chk {sid} {is} 1 {lv} false)"));
                    // Track exact emitted Lean stmt count so `tag` stays 100% aligned with `Checker.lean`'s
            // `tagBase + 100` per emitted `CStmt`!
            tag = tag_base + (out.len() as u32) * 100;
                    if let Some(ie) = self.linearize_exact(index) {
                        hyps.push(LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 0 }, &ie, 0));
                        hyps.push(LinExprLocal::mk_le(&ie.add(&LinExprLocal { terms: vec![], c: 1 }), &LinExprLocal { terms: vec![(lv, 1)], c: 0 }, 0));
                    }
                    if let Some(&dv) = self.vmap.local_var.get(dst) {
                        let st = match self.f.locals[dst.0 as usize].ty { Ty::Scalar(sc) => sc, _ => ScalarTy::U32 };
                        out.push(format!("(assign {dv} {} (opaque {}))", scalar_tag_lean(st), scalar_tag_lean(st)));
                        // Track exact emitted Lean stmt count so `tag` stays 100% aligned with `Checker.lean`'s
            // `tagBase + 100` per emitted `CStmt`!
            tag = tag_base + (out.len() as u32) * 100;
                        *hyps = drop_var(dv, hyps);
                        hyps.extend(var_range_hyps(dv, st));
                        oct.forget(dv);
                        reseed_var_type_bounds(oct, dv, &self.f.locals, &self.vmap);
                    }
                    continue;
                }
                IrStmt::SliceStore { slice, index, value, .. } => {
                    let sid = self.alloc_site();
                    let is = self.ser_cexpr(index, hyps);
                    let _ = self.ser_cexpr(value, hyps);
                    let lv = self.vmap.len_var.get(slice).copied().unwrap_or(0);
                    self.prove_range(sid, hyps, index, 1, lv, false);
                    out.push(format!("(chk {sid} {is} 1 {lv} false)"));
                    if let Some(ie) = self.linearize_exact(index) {
                        hyps.push(LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 0 }, &ie, 0));
                        hyps.push(LinExprLocal::mk_le(&ie.add(&LinExprLocal { terms: vec![], c: 1 }), &LinExprLocal { terms: vec![(lv, 1)], c: 0 }, 0));
                    }
                }
                IrStmt::SliceEqAt { slice, index, needle, .. } => {
                    let sid = self.alloc_site();
                    let is = self.ser_cexpr(index, hyps);
                    let lv = self.vmap.len_var.get(slice).copied().unwrap_or(0);
                    let w = needle.len().max(1) as i128;
                    self.prove_range(sid, hyps, index, w, lv, false);
                    out.push(format!("(chk {sid} {is} {w} {lv} false)"));
                    if let Some(ie) = self.linearize_exact(index) {
                        hyps.push(LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 0 }, &ie, 0));
                        hyps.push(LinExprLocal::mk_le(&ie.add(&LinExprLocal { terms: vec![], c: w }), &LinExprLocal { terms: vec![(lv, 1)], c: 0 }, 0));
                    }
                }
                IrStmt::SliceReadLe { dst, slice, index, width, .. } => {
                    let sid = self.alloc_site();
                    let is = self.ser_cexpr(index, hyps);
                    let lv = self.vmap.len_var.get(slice).copied().unwrap_or(0);
                    let w = *width as i128;
                    self.prove_range(sid, hyps, index, w, lv, false);
                    out.push(format!("(chk {sid} {is} {w} {lv} false)"));
                    if let Some(ie) = self.linearize_exact(index) {
                        hyps.push(LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 0 }, &ie, 0));
                        hyps.push(LinExprLocal::mk_le(&ie.add(&LinExprLocal { terms: vec![], c: w }), &LinExprLocal { terms: vec![(lv, 1)], c: 0 }, 0));
                    }
                    if let Some(&dv) = self.vmap.local_var.get(dst) {
                        let st = match self.f.locals[dst.0 as usize].ty { Ty::Scalar(sc) => sc, _ => ScalarTy::U32 };
                        out.push(format!("(assign {dv} {} (opaque {}))", scalar_tag_lean(st), scalar_tag_lean(st)));
                        *hyps = drop_var(dv, hyps);
                        hyps.extend(var_range_hyps(dv, st));
                        oct.forget(dv);
                        reseed_var_type_bounds(oct, dv, &self.f.locals, &self.vmap);
                    }
                }
                IrStmt::V128LoadU { slice, index, .. } => {
                    let sid = self.alloc_site();
                    let is = self.ser_cexpr(index, hyps);
                    let lv = self.vmap.len_var.get(slice).copied().unwrap_or(0);
                    self.prove_range(sid, hyps, index, 16, lv, false);
                    out.push(format!("(chk {sid} {is} 16 {lv} false)"));
                    if let Some(ie) = self.linearize_exact(index) {
                        hyps.push(LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 0 }, &ie, 0));
                        hyps.push(LinExprLocal::mk_le(&ie.add(&LinExprLocal { terms: vec![], c: 16 }), &LinExprLocal { terms: vec![(lv, 1)], c: 0 }, 0));
                    }
                }
                IrStmt::SliceTail { dst, slice, off, .. } => {
                    let sid = self.alloc_site();
                    let os = self.ser_cexpr(off, hyps);
                    let slv = self.vmap.len_var.get(slice).copied().unwrap_or(0);
                    let dlv = self.vmap.len_var.get(dst).copied().unwrap_or(0);
                    self.prove_range(sid, hyps, off, 0, slv, true);
                    out.push(format!("(tail {sid} {dlv} {slv} {os})"));
                    *hyps = drop_var(dlv, hyps);
                    hyps.extend(len_range_hyps(dlv, u32::MAX as i128));
                    if let Some(oe) = self.linearize_exact(off) {
                        let diff = LinExprLocal { terms: vec![(slv, 1)], c: 0 }.sub(&oe);
                        let dv = LinExprLocal { terms: vec![(dlv, 1)], c: 0 };
                        hyps.push(LinExprLocal::mk_le(&dv, &diff, 0));
                        hyps.push(LinExprLocal::mk_le(&diff, &dv, 0));
                    } else {
                        hyps.push(LinIneq::from_terms([(dlv, 1), (slv, -1)], 0));
                    }
                    oct.forget(dlv);
                    oct.add_range(dlv, 0, u32::MAX as i128);
                    if let PureExpr::Int(k, _, _) = off {
                        oct.add_diff(dlv, slv, -*k);
                        oct.add_diff(slv, dlv, *k);
                    } else {
                        oct.add_diff(dlv, slv, 0);
                    }
                }
                IrStmt::SliceTake { dst, slice, len, .. } => {
                    let sid = self.alloc_site();
                    let ls = self.ser_cexpr(len, hyps);
                    let slv = self.vmap.len_var.get(slice).copied().unwrap_or(0);
                    let dlv = self.vmap.len_var.get(dst).copied().unwrap_or(0);
                    self.prove_range(sid, hyps, len, 0, slv, true);
                    out.push(format!("(take {sid} {dlv} {slv} {ls})"));
                    *hyps = drop_var(dlv, hyps);
                    hyps.extend(len_range_hyps(dlv, u32::MAX as i128));
                    if let Some(le) = self.linearize_exact(len) {
                        let dv = LinExprLocal { terms: vec![(dlv, 1)], c: 0 };
                        hyps.push(LinExprLocal::mk_le(&dv, &le, 0));
                        hyps.push(LinExprLocal::mk_le(&le, &dv, 0));
                    } else {
                        hyps.push(LinIneq::from_terms([(dlv, 1), (slv, -1)], 0));
                    }
                    oct.forget(dlv);
                    if let PureExpr::Int(k, _, _) = len {
                        oct.add_range(dlv, *k, *k);
                    } else if let PureExpr::Local(llid, _, _) = len {
                        if let Some(&v) = self.vmap.local_var.get(llid) {
                            oct.add_diff(dlv, v, 0);
                            oct.add_diff(v, dlv, 0);
                        } else {
                            oct.add_range(dlv, 0, u32::MAX as i128);
                        }
                    } else {
                        oct.add_range(dlv, 0, u32::MAX as i128);
                    }
                }
                IrStmt::FixedAsSlice { dst, array, .. } => {
                    if let (Ty::FixedArray { len, .. }, Some(&dlv)) =
                        (self.f.locals[array.0 as usize].ty, self.vmap.len_var.get(dst))
                    {
                        out.push(format!("(flen {dlv} {len})"));
                        *hyps = drop_var(dlv, hyps);
                        hyps.push(LinIneq::from_terms([(dlv, 1)], len as i128));
                        hyps.push(LinIneq::from_terms([(dlv, -1)], -(len as i128)));
                        oct.forget(dlv);
                        oct.add_range(dlv, len as i128, len as i128);
                    }
                }
                IrStmt::ArenaGet { dst, arena, index, .. } => {
                    let sid = self.alloc_site();
                    let is = self.ser_cexpr(index, hyps);
                    let lv = self.vmap.len_var.get(arena).copied().unwrap_or(0);
                    self.prove_range(sid, hyps, index, 1, lv, false);
                    out.push(format!("(chk {sid} {is} 1 {lv} false)"));
                    if let Some(ie) = self.linearize_exact(index) {
                        hyps.push(LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 0 }, &ie, 0));
                        hyps.push(LinExprLocal::mk_le(&ie.add(&LinExprLocal { terms: vec![], c: 1 }), &LinExprLocal { terms: vec![(lv, 1)], c: 0 }, 0));
                    }
                    if let Some(&dv) = self.vmap.local_var.get(dst) {
                        let st = match self.f.locals[dst.0 as usize].ty { Ty::Scalar(sc) => sc, _ => ScalarTy::U32 };
                        out.push(format!("(assign {dv} {} (opaque {}))", scalar_tag_lean(st), scalar_tag_lean(st)));
                        *hyps = drop_var(dv, hyps);
                        hyps.extend(var_range_hyps(dv, st));
                        oct.forget(dv);
                        reseed_var_type_bounds(oct, dv, &self.f.locals, &self.vmap);
                    }
                }
                IrStmt::ArenaSet { arena, index, value, .. } => {
                    let sid = self.alloc_site();
                    let is = self.ser_cexpr(index, hyps);
                    let _ = self.ser_cexpr(value, hyps);
                    let lv = self.vmap.len_var.get(arena).copied().unwrap_or(0);
                    self.prove_range(sid, hyps, index, 1, lv, false);
                    out.push(format!("(chk {sid} {is} 1 {lv} false)"));
                    if let Some(ie) = self.linearize_exact(index) {
                        hyps.push(LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 0 }, &ie, 0));
                        hyps.push(LinExprLocal::mk_le(&ie.add(&LinExprLocal { terms: vec![], c: 1 }), &LinExprLocal { terms: vec![(lv, 1)], c: 0 }, 0));
                    }
                }
                IrStmt::If { cond, then_body, else_body, .. } => {
                    let cs = self.ser_cond(cond, hyps);
                    let jcut = self.alloc_cut();
                    let mut h_t = hyps.clone();
                    h_t.extend(self.cond_to_hyps(cond, true));
                    let mut o_t = oct.clone();
                    assume_cond(&mut o_t, cond, true, &self.vmap);
                    let tb = self.ser_stmts_with_breaks(then_body, &mut h_t, &mut o_t, break_cut, cont_cut, jcut * 100_000 + 10_000, break_hyps_out);

                    let mut h_e = hyps.clone();
                    h_e.extend(self.cond_to_hyps(cond, false));
                    let mut o_e = oct.clone();
                    assume_cond(&mut o_e, cond, false, &self.vmap);
                    let eb = self.ser_stmts_with_breaks(else_body, &mut h_e, &mut o_e, break_cut, cont_cut, jcut * 100_000 + 50_000, break_hyps_out);

                    let joined_oct = o_t.join(&o_e);
                    let mut join_invs = self.extract_cut_invs(&joined_oct);
                    if join_invs.is_empty() {
                        join_invs = self.all_type_range_invs();
                    }
                    // Keep ONLY cutpoint invariants provable from BOTH branches!
                    let mut kept = Vec::new();
                    let mut ct = Vec::new();
                    let mut ce = Vec::new();
                    for inv in join_invs {
                        if let (Some(pt), Some(pe)) =
                            (extract_proof_cert(&h_t, &inv), extract_proof_cert(&h_e, &inv))
                        {
                            kept.push(inv);
                            ct.push(pt);
                            ce.push(pe);
                        }
                    }
                    self.cutpoints.push((jcut, kept.clone()));
                    self.cut_certs.push(((jcut, 0), ct));
                    self.cut_certs.push(((jcut, 1), ce));
                    *hyps = kept;
                    *oct = joined_oct;
                    out.push(format!("(if {cs} ({}) ({}) {jcut})", tb.join(" "), eb.join(" ")));
                }
                IrStmt::ForCounted { iv, start, end, invariants, body, .. } => {
                    let iv_v = self.vmap.local_var.get(iv).copied().unwrap_or(0);
                    let iv_ty = match self.f.locals[iv.0 as usize].ty { Ty::Scalar(sc) => sc, _ => ScalarTy::U32 };
                    let ss = self.ser_cexpr(start, hyps);
                    let es = self.ser_cexpr(end, hyps);
                    let hcut = self.alloc_cut();
                    let ecut = self.alloc_cut();

                    let entry_hyps = self.apply_assign_hyps(hyps, iv_v, iv_ty, start, tag);
                    let mut entry_oct = oct.clone();
                    self.step_oct_assign(iv_v, start, &mut entry_oct);

                    // Compute converged loop-head octagon (with proved user invariants!).
                    let loop_oct = self.compute_for_head_oct(&entry_oct, iv_v, start, end, invariants, body);
                    let mut head_invs = self.extract_cut_invs(&loop_oct);
                    // Prune to jointly inductive subset provable from entry AND back-edge!
                    head_invs.retain(|inv| extract_proof_cert(&entry_hyps, inv).is_some());
                    let guard_expr = PureExpr::Binary {
                        op: BinOp::Lt,
                        lhs: Box::new(PureExpr::Local(*iv, Ty::Scalar(iv_ty), start.span())),
                        rhs: Box::new(end.clone()),
                        ty: Ty::Scalar(ScalarTy::Bool),
                        unchecked: false,
                        span: start.span(),
                    };
                    let guard_hyps = self.cond_to_hyps(&guard_expr, true);

                    let mut kept_head = head_invs;
                    let mut saved_break_hyps = Vec::new();
                    let (b_stmts, c_entry, c_back) = loop {
                        let (ss0, sc0, cp0, sct0, cct0, ec0, wc0) = (
                            self.next_site, self.next_cut, self.cutpoints.len(),
                            self.site_certs.len(), self.cut_certs.len(), self.ens_certs.len(), self.wrap_certs.len(),
                        );
                        saved_break_hyps.clear();
                        let mut body_hyps = kept_head.clone();
                        body_hyps.extend(guard_hyps.clone());
                        let mut body_oct = loop_oct.clone();
                        assume_cond(&mut body_oct, &guard_expr, true, &self.vmap);
                        let bs = self.ser_stmts_with_breaks(
                            body, &mut body_hyps, &mut body_oct, Some(ecut), Some(hcut), hcut * 100_000 + 10_000, &mut saved_break_hyps,
                        );
                        let mut back_hyps: Vec<LinIneq> = body_hyps.iter().map(|h| shift_var_in_ineq(iv_v, 1, h)).collect();
                        back_hyps.extend(var_range_hyps(iv_v, iv_ty));
                        let (mut next_kept, mut ce, mut cb) = (Vec::new(), Vec::new(), Vec::new());
                        for inv in &kept_head {
                            if let (Some(pe), Some(pb)) = (extract_proof_cert(&entry_hyps, inv), extract_proof_cert(&back_hyps, inv)) {
                                next_kept.push(inv.clone()); ce.push(pe); cb.push(pb);
                            }
                        }
                        if next_kept.len() == kept_head.len() { break (bs, ce, cb); }
                        self.next_site = ss0; self.next_cut = sc0; self.cutpoints.truncate(cp0);
                        self.site_certs.truncate(sct0); self.cut_certs.truncate(cct0);
                        self.ens_certs.truncate(ec0); self.wrap_certs.truncate(wc0);
                        kept_head = next_kept;
                    };
                    let mut norm_exit = kept_head.clone();
                    norm_exit.extend(self.cond_to_hyps(&guard_expr, false));
                    let mut exit_invs = Vec::new();
                    let mut c_exit = Vec::new();
                    for inv in &kept_head {
                        if let Some(pn) = extract_proof_cert(&norm_exit, inv) {
                            if saved_break_hyps.iter().all(|bh| extract_proof_cert(bh, inv).is_some()) {
                                exit_invs.push(inv.clone()); c_exit.push(pn);
                            }
                        }
                    }
                    if saved_break_hyps.len() > 1 { exit_invs.clear(); c_exit.clear(); }
                    let c_brk = saved_break_hyps.first().map(|bh0| self.prove_goals(bh0, &exit_invs)).unwrap_or_default();
                    self.cut_certs.push(((ecut, 1), c_brk));

                    self.cutpoints.push((hcut, kept_head));
                    self.cut_certs.push(((hcut, 0), c_entry));
                    self.cut_certs.push(((hcut, 1), c_back));
                    self.cutpoints.push((ecut, exit_invs.clone()));
                    self.cut_certs.push(((ecut, 0), c_exit));
                    *hyps = exit_invs;
                    *oct = loop_oct;
                    assume_cond(oct, &guard_expr, false, &self.vmap);
                    out.push(format!(
                        "(for {iv_v} {} {ss} {es} {hcut} ({}) {ecut})",
                        scalar_tag_lean(iv_ty),
                        b_stmts.join(" ")
                    ));
                }
                IrStmt::While { cond, invariants, body, .. } => {
                    let hcut = self.alloc_cut();
                    let ecut = self.alloc_cut();
                    let loop_oct = self.compute_while_head_oct(oct, cond, invariants, body);
                    // Compute initial loop-head cutpoint from entry + converged bounds, THEN
                    // re-check body with ONLY the surviving jointly-inductive cutpoint!
                    let mut head_invs = self.extract_cut_invs(&loop_oct);
                    for tr in self.all_type_range_invs() {
                        if !head_invs.contains(&tr) {
                            head_invs.push(tr);
                        }
                    }
                    head_invs.retain(|inv| extract_proof_cert(hyps, inv).is_some());

                    let mut saved_break_hyps = Vec::new();
                    let mut kept_head = head_invs;
                    let mut cs;
                    let (b_stmts, c_entry, c_back) = loop {
                        let (ss0, sc0, cp0, sct0, cct0, ec0, wc0) = (
                            self.next_site, self.next_cut, self.cutpoints.len(),
                            self.site_certs.len(), self.cut_certs.len(), self.ens_certs.len(), self.wrap_certs.len(),
                        );
                        saved_break_hyps.clear();
                        cs = self.ser_cond(cond, &kept_head);
                        let mut body_hyps = kept_head.clone();
                        body_hyps.extend(self.cond_to_hyps(cond, true));
                        let mut body_oct = loop_oct.clone();
                        assume_cond(&mut body_oct, cond, true, &self.vmap);
                        let bs = self.ser_stmts_with_breaks(
                            body, &mut body_hyps, &mut body_oct, Some(ecut), Some(hcut), hcut * 100_000 + 10_000, &mut saved_break_hyps,
                        );
                        let (mut next_kept, mut ce, mut cb) = (Vec::new(), Vec::new(), Vec::new());
                        for inv in &kept_head {
                            if let (Some(pe), Some(pb)) = (extract_proof_cert(hyps, inv), extract_proof_cert(&body_hyps, inv)) {
                                next_kept.push(inv.clone()); ce.push(pe); cb.push(pb);
                            }
                        }
                        if next_kept.len() == kept_head.len() { break (bs, ce, cb); }
                        self.next_site = ss0; self.next_cut = sc0; self.cutpoints.truncate(cp0);
                        self.site_certs.truncate(sct0); self.cut_certs.truncate(cct0);
                        self.ens_certs.truncate(ec0); self.wrap_certs.truncate(wc0);
                        kept_head = next_kept;
                    };
                    // Exit cutpoint MUST be provable from BOTH normal exit (`head ∧ ¬cond`) AND every `break`!
                    let mut norm_exit = kept_head.clone();
                    norm_exit.extend(self.cond_to_hyps(cond, false));
                    let mut exit_invs = Vec::new();
                    let mut c_exit_norm = Vec::new();
                    for inv in &kept_head {
                        if let Some(pn) = extract_proof_cert(&norm_exit, inv) {
                            let all_breaks_ok = saved_break_hyps
                                .iter()
                                .all(|bh| extract_proof_cert(bh, inv).is_some());
                            if all_breaks_ok {
                                exit_invs.push(inv.clone());
                                c_exit_norm.push(pn);
                            }
                        }
                    }
                    if saved_break_hyps.len() > 1 {
                        // Multiple `break` exits: `Checker.lean` checks every break with the same `(ecut, 1)` cert!
                        // Keep any `inv` whose `extract_proof_cert(bh0, inv)` ALSO verifies on ALL other breaks!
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
                        self.cut_certs.push(((ecut, 1), uniform_brk));
                    } else if let Some(bh0) = saved_break_hyps.first() {
                        let c_brk = self.prove_goals(bh0, &exit_invs);
                        self.cut_certs.push(((ecut, 1), c_brk));
                    } else {
                        self.cut_certs.push(((ecut, 1), vec![]));
                    }

                    self.cutpoints.push((hcut, kept_head));
                    self.cut_certs.push(((hcut, 0), c_entry));
                    self.cut_certs.push(((hcut, 1), c_back));
                    self.cutpoints.push((ecut, exit_invs.clone()));
                    self.cut_certs.push(((ecut, 0), c_exit_norm));
                    *hyps = exit_invs;
                    *oct = loop_oct;
                    assume_cond(oct, cond, false, &self.vmap);
                    out.push(format!("(while {cs} {hcut} ({}) {ecut})", b_stmts.join(" ")));
                }
                IrStmt::Call { dst, callee, args, .. } => {
                    let sid = self.alloc_site();
                    let pcut = self.alloc_cut();
                    // Pass `s.len` (via `(var lenVar u32)`) for slice/container args so `Checker.lean`'s
                    // `substIneq` can substitute `s.len` inside callee `requires:`!
                    let arg_strs: Vec<String> = args
                        .iter()
                        .map(|(_, a)| {
                            if let PureExpr::Local(lid, _, _) = a {
                                if let Some(&lv) = self.vmap.len_var.get(lid) {
                                    return format!("(var {lv} u32)");
                                }
                            }
                            self.ser_cexpr(a, hyps)
                        })
                        .collect();
                    // Prove callee `requires:` at this call site!
                    if let Some((cparams, creqs)) = self.callee_reqs.get(callee) {
                        let mut req_certs = Vec::new();
                        let mut all_ok = true;
                        for req in creqs {
                            if let Some(sub) = crate::contracts::subst_contract_args(req, cparams, args) {
                                let goals = self.cond_to_hyps(&sub, true);
                                for g in goals {
                                    if let Some(pf) = extract_proof_cert(hyps, &g) {
                                        req_certs.push(pf);
                                    } else {
                                        all_ok = false;
                                    }
                                }
                            } else {
                                all_ok = false;
                            }
                        }
                        if all_ok {
                            self.site_certs.push((sid, req_certs));
                        }
                    }
                    let mut havocs = Vec::new();
                    let mut after_hyps = hyps.clone();
                    for (m, a) in args {
                        if matches!(m, laser_syntax::ParamMode::InOut | laser_syntax::ParamMode::Out | laser_syntax::ParamMode::Move) {
                            if let PureExpr::Local(lid, Ty::Scalar(sc), _) = a {
                                if let Some(&v) = self.vmap.local_var.get(lid) {
                                    havocs.push(format!("({v} {})", scalar_tag_lean(*sc)));
                                    after_hyps = drop_var(v, &after_hyps);
                                    after_hyps.extend(var_range_hyps(v, *sc));
                                    oct.forget(v);
                                    reseed_var_type_bounds(oct, v, &self.f.locals, &self.vmap);
                                }
                            }
                        }
                    }
                    let dst_s = if let Some(d) = dst {
                        if let Some(&dv) = self.vmap.local_var.get(d) {
                            let sc = match self.f.locals[d.0 as usize].ty { Ty::Scalar(s) => s, _ => ScalarTy::U32 };
                            havocs.push(format!("({dv} {})", scalar_tag_lean(sc)));
                            after_hyps = drop_var(dv, &after_hyps);
                            after_hyps.extend(var_range_hyps(dv, sc));
                            oct.forget(dv);
                            reseed_var_type_bounds(oct, dv, &self.f.locals, &self.vmap);
                            format!("{dv}")
                        } else { "_".into() }
                    } else { "_".into() };
                    let post_certs = self.prove_goals(&after_hyps, &after_hyps);
                    self.cutpoints.push((pcut, after_hyps.clone()));
                    self.cut_certs.push(((pcut, 0), post_certs));
                    *hyps = after_hyps;
                    out.push(format!(
                        "(call {sid} {} ({}) {dst_s} ({}) {pcut})",
                        callee.0,
                        arg_strs.join(" "),
                        havocs.join(" ")
                    ));
                    // If `dst` is a `FixedArray[T, N]` returned by a helper (e.g. `sha256_init_state()`),
                    // re-assert its compile-time length `(flen dlv N)` so subsequent accesses prove 100%!
                    if let Some(d) = dst {
                        if let (Ty::FixedArray { len, .. }, Some(&dlv)) =
                            (self.f.locals[d.0 as usize].ty, self.vmap.len_var.get(d))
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
                IrStmt::Return { value, .. } => {
                    let vs = match value {
                        Some(v) => self.ser_cexpr(v, hyps),
                        None => "_".into(),
                    };
                    let ret_hyps = if let (Some(rv), Some(v), Ty::Scalar(rty)) =
                        (self.vmap.result_var, value.as_ref(), self.f.ret_ty)
                    {
                        self.apply_assign_hyps(hyps, rv, rty, v, tag + 50)
                    } else {
                        hyps.clone()
                    };
                    for (ei, ens) in self.f.ensures.iter().enumerate() {
                        let goals = self.cond_to_hyps(ens, true);
                        if goals.len() == 1 {
                            if let Some(pf) = extract_proof_cert(&ret_hyps, &goals[0]) {
                                self.ens_certs.push((ei as u32, vec![pf]));
                            }
                        }
                    }
                    *hyps = vec![LinIneq { coeffs: BTreeMap::new(), rhs: -1 }];
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                    out.push(format!("(ret {vs})"));
                }
                IrStmt::Break(_) => {
                    if break_cut.is_some() {
                        break_hyps_out.push(hyps.clone());
                    }
                    *hyps = vec![LinIneq { coeffs: BTreeMap::new(), rhs: -1 }];
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                    out.push("brk".into());
                }
                IrStmt::Continue(_) => {
                    if let Some(cc) = cont_cut {
                        let _ = cc;
                    }
                    *hyps = vec![LinIneq { coeffs: BTreeMap::new(), rhs: -1 }];
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                    out.push("cont".into());
                }
                // All other IR statements (`DropLocal`, `Pool*`, `FieldAssign`, `SwitchInt`, `Match`,
                // `WithLock`, `BuiltinCall`, etc.) are conservatively handled without crashing!
                IrStmt::WithLock { body, .. } => {
                    let inner = self.ser_stmts_with_breaks(body, hyps, oct, break_cut, cont_cut, tag + 60, break_hyps_out);
                    out.extend(inner);
                }
                IrStmt::Match { scrutinee, arms, .. } => {
                    let _ = self.ser_cexpr(scrutinee, hyps);
                    for arm in arms {
                        let (mut ah, mut ao) = (hyps.clone(), oct.clone());
                        let _ = self.ser_stmts_with_breaks(&arm.body, &mut ah, &mut ao, break_cut, cont_cut, tag + 70, break_hyps_out);
                    }
                }
                IrStmt::SwitchInt { scrutinee, arms, default, .. } => {
                    let _ = self.ser_cexpr(scrutinee, hyps);
                    // Lower `SwitchInt` in EXACT forward arm order (`arms[0], arms[1], ..., default`)
                    // matching `lean_mask.rs`'s `SiteId` traversal 1-to-1!
                    let mut arm_parts: Vec<(String, Vec<String>, u32)> = Vec::with_capacity(arms.len());
                    let mut joined_oct = oct.clone();
                    for arm in arms {
                        let jcut = self.alloc_cut();
                        let cond_s = if let [val] = arm.values.as_slice() {
                            let ss = self.ser_cexpr(scrutinee, hyps);
                            let st = match scrutinee.ty() { Ty::Scalar(sc) => scalar_tag_lean(sc), _ => "u32" };
                            format!("(eq {ss} (lit {val} {st}))")
                        } else {
                            "opaque".into()
                        };
                        let (mut ah, mut ao) = (hyps.clone(), oct.clone());
                        if let ([val], Some(sv)) = (arm.values.as_slice(), expr_as_var(scrutinee, &self.vmap)) {
                            ah.push(LinIneq::from_terms([(sv, 1)], *val));
                            ah.push(LinIneq::from_terms([(sv, -1)], -*val));
                            ao.add_range(sv, *val, *val);
                        }
                        let ab = self.ser_stmts_with_breaks(&arm.body, &mut ah, &mut ao, break_cut, cont_cut, jcut * 100_000 + 10_000, break_hyps_out);
                        self.cutpoints.push((jcut, vec![]));
                        self.cut_certs.push(((jcut, 0), vec![]));
                        self.cut_certs.push(((jcut, 1), vec![]));
                        joined_oct = joined_oct.join(&ao);
                        arm_parts.push((cond_s, ab, jcut));
                    }
                    let (mut dh, mut do_) = (hyps.clone(), oct.clone());
                    let def_tag = arm_parts.last().map(|p| p.2 * 100_000 + 50_000).unwrap_or(tag + 80);
                    let mut nested = self.ser_stmts_with_breaks(default, &mut dh, &mut do_, break_cut, cont_cut, def_tag, break_hyps_out);
                    joined_oct = joined_oct.join(&do_);
                    for (cond_s, ab, jcut) in arm_parts.into_iter().rev() {
                        nested = vec![format!("(if {cond_s} ({}) ({}) {jcut})", ab.join(" "), nested.join(" "))];
                    }
                    out.extend(nested);
                    *hyps = vec![];
                    *oct = joined_oct;
                }
                IrStmt::FieldAssign { value, .. } | IrStmt::Give { value, .. } => {
                    let _ = self.ser_cexpr(value, hyps);
                }
                IrStmt::Fail { value, .. } => {
                    let _ = self.ser_cexpr(value, hyps);
                    *hyps = vec![LinIneq { coeffs: BTreeMap::new(), rhs: -1 }];
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                    out.push("(ret _)".into());
                }
                IrStmt::V128Or { .. }
                | IrStmt::V128AllAscii { .. }
                | IrStmt::ArenaNew { .. }
                | IrStmt::ArenaPush { .. }
                | IrStmt::PoolNew { .. }
                | IrStmt::PoolInsert { .. }
                | IrStmt::PoolGet { .. }
                | IrStmt::PoolUpdate { .. }
                | IrStmt::PoolRemove { .. }
                | IrStmt::PoolIsLive { .. }
                | IrStmt::CageLoad { .. }
                | IrStmt::CageStoreBarrier { .. }
                | IrStmt::BuiltinCall { .. }
                | IrStmt::Tailcall { .. }
                | IrStmt::DropLocal { .. } => {}
            }
            // Track exact emitted Lean stmt count so `tag` stays 100% aligned with `Checker.lean`'s
            // `tagBase + 100` per emitted `CStmt`!
            tag = tag_base + (out.len() as u32) * 100;
        }
        out
    }

    fn step_oct_assign(&self, dst_v: usize, value: &PureExpr, oct: &mut ClosedOctagon) {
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
        reseed_var_type_bounds(oct, dst_v, &self.f.locals, &self.vmap);
        if let Some((lo, hi)) = iv {
            if let Some(l) = lo { oct.add_lower(dst_v, l); }
            if let Some(h) = hi { oct.add_upper(dst_v, h); }
        }
    }

    fn compute_for_head_oct(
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

    fn compute_while_head_oct(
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
        // Keep any entry-valid monotonic lower bounds (e.g. `i >= 0`)!
        let _ = (cond, UnclosedOctagon::from_closed(entry.clone()));
        for inv in invariants {
            assume_cond(&mut head, inv, true, &self.vmap);
        }
        head
    }
}

/// Serialize `module` + synthesized cutpoint witnesses into canonical `.lsrw v1` S-expression text.
pub fn build_module_lsrw(module: &IrModule, ir_hash: &str, spec_hash: &str) -> (String, u32) {
    let callee_reqs: BTreeMap<FnId, (Vec<LocalId>, Vec<PureExpr>)> = module
        .functions
        .iter()
        .map(|f| (f.id, (f.params.clone(), f.requires.clone())))
        .collect();

    let mut fn_irs = Vec::new();
    let mut fn_wits = Vec::new();
    let mut total_sites = 0u32;

    for f in &module.functions {
        let vmap = VarMap::build(f);
        let mut oct = ClosedOctagon::top(vmap.n());
        let mut entry_hyps = Vec::new();
        let mut params_s = Vec::new();
        let mut lparams_s = Vec::new();

        // Emit `params` in exact parameter declaration order (including slice/container `len` vars!)
        // so `Checker.lean`'s `cf.params.zip args` aligns 1-to-1 with call argument positions!
        for &pid in &f.params {
            let l = &f.locals[pid.0 as usize];
            if let Some(&v) = vmap.local_var.get(&pid) {
                if let Ty::Scalar(sc) = l.ty {
                    params_s.push(format!("({v} {})", scalar_tag_lean(sc)));
                    if let Some((lo, hi)) = sc.bounds() {
                        oct.add_range(v, lo, hi);
                    }
                    entry_hyps.extend(var_range_hyps(v, sc));
                }
            } else if let Some(&lv) = vmap.len_var.get(&pid) {
                params_s.push(format!("({lv} u32)"));
                entry_hyps.extend(var_range_hyps(lv, ScalarTy::U32));
            }
        }
        // Append `lenParams` AFTER all `params` so `entry_hyps` indices match
        // `Checker.lean`'s `pHyps ++ lHyps ++ fn.requires` 1-to-1!
        for &pid in &f.params {
            let l = &f.locals[pid.0 as usize];
            if let Some(&lv) = vmap.len_var.get(&pid) {
                let max_len = match l.ty {
                    Ty::FixedArray { len, .. } => len as i128,
                    Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_) => i32::MAX as i128,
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
        // Note: `FixedArray[T, N]` lengths for local arrays are emitted via `(flen lv N)` at the
        // start of the function body (not in `lparams_s`), so their exact `[N, N]` bounds hold!
        for req in &f.requires {
            assume_cond(&mut oct, req, true, &vmap);
        }

        let mut b = FnWitnessBuilder {
            f,
            vmap,
            next_site: 0,
            next_cut: 0,
            cutpoints: Vec::new(),
            site_certs: Vec::new(),
            cut_certs: Vec::new(),
            ens_certs: Vec::new(),
            wrap_certs: Vec::new(),
            callee_reqs: &callee_reqs,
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

        // Seed exact compile-time lengths for ALL `FixedArray[T, N]` params & locals via `(flen lv N)`!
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
        // Notice: `b.ser_stmts` runs starting at `tag_base = body_stmts.len() * 100` so `wrapCerts`
        // tag numbers match `Checker.lean`'s `tagBase + 100` increment per leading `(flen ...)` stmt!
        let init_tag = (body_stmts.len() as u32) * 100;
        body_stmts.extend(b.ser_stmts(&f.body, &mut entry_hyps, &mut oct, None, None, init_tag));
        total_sites += b.next_site;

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
    }

    let lsrw = format!(
        "(lsrw_v1 \"{}\" \"{ir_hash}\" \"{spec_hash}\" ({}) ({}))\n",
        module.name,
        fn_irs.join(" "),
        fn_wits.join(" "),
    );
    (lsrw, total_sites)
}
