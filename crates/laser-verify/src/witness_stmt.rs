//! Statement-level total `TypedIR -> CheckIr` lowering and cutpoint witness synthesis
//! (`LLP 0019.000 §1.1`). Split out of `witness.rs` to stay cleanly under the 1,500-LOC cap.

use std::collections::BTreeMap;

use laser_ir::*;
use laser_syntax::{BinOp, ParamMode};

use crate::cert_extract::{extract_proof_cert, Prover};
use crate::domain_ops::{
    assume_cond, collect_modified_vars, eval_interval, eval_var_plus_const, expr_as_var,
    reseed_var_type_bounds,
};
use crate::farkas::LinIneq;
use crate::lean_diag::{format_lin_ineq, summarize_hyps, LeanRejectReason};
use crate::lean_mask::{
    drop_var, len_range_hyps, range_hyps, scalar_tag_lean, shift_var_in_ineq, var_range_hyps,
};
use crate::octagon::{ClosedOctagon, UnclosedOctagon};
use crate::witness::{expr_has_trap_site, FnWitnessBuilder, LinExprLocal};

impl<'a> FnWitnessBuilder<'a> {
    pub(crate) fn ser_stmts(
        &mut self,
        stmts: &[IrStmt],
        hyps: &mut Vec<LinIneq>,
        oct: &mut ClosedOctagon,
        break_cut: Option<u32>,
        cont_cut: Option<u32>,
        cont_shift: Option<(usize, ScalarTy, i128)>,
        tag_base: u32,
    ) -> Vec<String> {
        let mut dummy_breaks = Vec::new();
        let mut dummy_conts = Vec::new();
        self.ser_stmts_with_exits(
            stmts,
            hyps,
            oct,
            break_cut,
            cont_cut,
            cont_shift,
            tag_base,
            &mut dummy_breaks,
            &mut dummy_conts,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn ser_stmts_with_exits(
        &mut self,
        stmts: &[IrStmt],
        hyps: &mut Vec<LinIneq>,
        oct: &mut ClosedOctagon,
        break_cut: Option<u32>,
        cont_cut: Option<u32>,
        cont_shift: Option<(usize, ScalarTy, i128)>,
        tag_base: u32,
        break_hyps_out: &mut Vec<Vec<LinIneq>>,
        cont_hyps_out: &mut Vec<Vec<LinIneq>>,
    ) -> Vec<String> {
        let mut out = Vec::new();
        let mut tag = tag_base;
        for s in stmts {
            match s {
                IrStmt::Let { dst, value, .. } | IrStmt::Assign { dst, value, .. } => {
                    if let Some(&dv) = self.vmap.local_var.get(dst) {
                        if let PureExpr::Local(src, _, _) = value {
                            if let Some(&(lo, hi)) = self.builtin_tmp_bounds.get(src) {
                                // Lower `let x = __tN` (from a bounded pure builtin like `ctz64`)
                                // directly to `(havoc ((dv lo hi)))` so Lean proves tight `[lo, hi]`
                                // bounds with zero changes to `lean/`!
                                self.emit_havoc_vars(&[(dv, lo, hi)], hyps, oct, &mut out);
                                self.builtin_tmp_bounds.remove(dst);
                                tag = tag_base + (out.len() as u32) * 100;
                                continue;
                            }
                        }
                        let rs = self.ser_cexpr(value, hyps);
                        let st = match self.f.locals[dst.0 as usize].ty {
                            Ty::Scalar(sc) => sc,
                            _ => ScalarTy::U32,
                        };
                        out.push(format!("(assign {dv} {} {rs})", scalar_tag_lean(st)));
                        *hyps = self.apply_assign_hyps(hyps, dv, st, value, tag);
                        self.step_oct_assign(dv, value, oct);
                        self.builtin_tmp_bounds.remove(dst);
                    } else if let Some(&dlv) = self.vmap.len_var.get(dst) {
                        self.emit_eval_if_needed(value, hyps, &mut out);
                        tag = tag_base + (out.len() as u32) * 100;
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
                                } else {
                                    let (lo, hi) = self.local_len_range(*dst);
                                    self.emit_havoc_vars(&[(dlv, lo, hi)], hyps, oct, &mut out);
                                }
                            }
                            _ => {
                                let (lo, hi) = self.local_len_range(*dst);
                                self.emit_havoc_vars(&[(dlv, lo, hi)], hyps, oct, &mut out);
                            }
                        }
                    } else {
                        self.emit_eval_if_needed(value, hyps, &mut out);
                    }
                }
                IrStmt::SliceLoad { dst, slice, index, site_id, span, .. } => {
                    let sid = *site_id;
                    let is = self.ser_cexpr(index, hyps);
                    let (lv, tracked) = self.resolve_len_var(*slice);
                    if tracked {
                        self.prove_range(sid, "bounds_check", *span, hyps, index, 1, lv, false);
                    } else {
                        self.record_site_diag(
                            sid, "bounds_check", *span, false, Some(LeanRejectReason::ConservativeOp),
                            "slice length untracked (exceeded VarMap MAX_PACK = 32)".into(),
                            "Reduce the number of live tracked locals/containers in this function or split into helper functions.".into(),
                        );
                    }
                    out.push(format!("(chk {sid} {is} 1 {lv} false)"));
                    if let Some(ie) = self.linearize_exact(index) {
                        hyps.push(LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 0 }, &ie, 0));
                        hyps.push(LinExprLocal::mk_le(
                            &ie.add(&LinExprLocal { terms: vec![], c: 1 }),
                            &LinExprLocal { terms: vec![(lv, 1)], c: 0 },
                            0,
                        ));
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
                IrStmt::SliceStore { slice, index, value, site_id, span, .. } => {
                    let sid = *site_id;
                    let is = self.ser_cexpr(index, hyps);
                    let (lv, tracked) = self.resolve_len_var(*slice);
                    if tracked {
                        self.prove_range(sid, "bounds_check", *span, hyps, index, 1, lv, false);
                    } else {
                        self.record_site_diag(
                            sid, "bounds_check", *span, false, Some(LeanRejectReason::ConservativeOp),
                            "slice length untracked (exceeded VarMap MAX_PACK = 32)".into(),
                            "Reduce the number of live tracked locals/containers in this function or split into helper functions.".into(),
                        );
                    }
                    out.push(format!("(chk {sid} {is} 1 {lv} false)"));
                    if let Some(ie) = self.linearize_exact(index) {
                        hyps.push(LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 0 }, &ie, 0));
                        hyps.push(LinExprLocal::mk_le(
                            &ie.add(&LinExprLocal { terms: vec![], c: 1 }),
                            &LinExprLocal { terms: vec![(lv, 1)], c: 0 },
                            0,
                        ));
                    }
                    self.emit_eval_if_needed(value, hyps, &mut out);
                }
                IrStmt::SliceEqAt { slice, index, needle, site_id, span, .. } => {
                    let sid = *site_id;
                    let is = self.ser_cexpr(index, hyps);
                    let (lv, tracked) = self.resolve_len_var(*slice);
                    let w = needle.len().max(1) as i128;
                    if tracked {
                        self.prove_range(sid, "bounds_check", *span, hyps, index, w, lv, false);
                    } else {
                        self.record_site_diag(
                            sid, "bounds_check", *span, false, Some(LeanRejectReason::ConservativeOp),
                            "slice length untracked (exceeded VarMap MAX_PACK = 32)".into(),
                            "Reduce the number of live tracked locals/containers in this function or split into helper functions.".into(),
                        );
                    }
                    out.push(format!("(chk {sid} {is} {w} {lv} false)"));
                    if let Some(ie) = self.linearize_exact(index) {
                        hyps.push(LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 0 }, &ie, 0));
                        hyps.push(LinExprLocal::mk_le(
                            &ie.add(&LinExprLocal { terms: vec![], c: w }),
                            &LinExprLocal { terms: vec![(lv, 1)], c: 0 },
                            0,
                        ));
                    }
                }
                IrStmt::SliceReadLe { dst, slice, index, width, site_id, span, .. } => {
                    let sid = *site_id;
                    let is = self.ser_cexpr(index, hyps);
                    let (lv, tracked) = self.resolve_len_var(*slice);
                    let w = *width as i128;
                    if tracked {
                        self.prove_range(sid, "bounds_check", *span, hyps, index, w, lv, false);
                    } else {
                        self.record_site_diag(
                            sid, "bounds_check", *span, false, Some(LeanRejectReason::ConservativeOp),
                            "slice length untracked (exceeded VarMap MAX_PACK = 32)".into(),
                            "Reduce the number of live tracked locals/containers in this function or split into helper functions.".into(),
                        );
                    }
                    out.push(format!("(chk {sid} {is} {w} {lv} false)"));
                    if let Some(ie) = self.linearize_exact(index) {
                        hyps.push(LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 0 }, &ie, 0));
                        hyps.push(LinExprLocal::mk_le(
                            &ie.add(&LinExprLocal { terms: vec![], c: w }),
                            &LinExprLocal { terms: vec![(lv, 1)], c: 0 },
                            0,
                        ));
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
                IrStmt::V128LoadU { slice, index, site_id, span, .. } => {
                    let sid = *site_id;
                    let is = self.ser_cexpr(index, hyps);
                    let (lv, tracked) = self.resolve_len_var(*slice);
                    if tracked {
                        self.prove_range(sid, "bounds_check", *span, hyps, index, 16, lv, false);
                    } else {
                        self.record_site_diag(
                            sid, "bounds_check", *span, false, Some(LeanRejectReason::ConservativeOp),
                            "slice length untracked (exceeded VarMap MAX_PACK = 32)".into(),
                            "Reduce the number of live tracked locals/containers in this function or split into helper functions.".into(),
                        );
                    }
                    out.push(format!("(chk {sid} {is} 16 {lv} false)"));
                    if let Some(ie) = self.linearize_exact(index) {
                        hyps.push(LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 0 }, &ie, 0));
                        hyps.push(LinExprLocal::mk_le(
                            &ie.add(&LinExprLocal { terms: vec![], c: 16 }),
                            &LinExprLocal { terms: vec![(lv, 1)], c: 0 },
                            0,
                        ));
                    }
                }
                IrStmt::SliceTail { dst, slice, off, site_id, span, .. } => {
                    let sid = *site_id;
                    let os = self.ser_cexpr(off, hyps);
                    let (slv, src_tracked) = self.resolve_len_var(*slice);
                    let (dlv, dst_tracked) = self.resolve_len_var(*dst);
                    if src_tracked {
                        self.prove_range(sid, "slice_tail", *span, hyps, off, 0, slv, true);
                    } else {
                        self.record_site_diag(
                            sid, "slice_tail", *span, false, Some(LeanRejectReason::ConservativeOp),
                            "source slice length untracked (exceeded VarMap MAX_PACK = 32)".into(),
                            "Reduce the number of live tracked locals/containers or split into helper functions.".into(),
                        );
                    }
                    out.push(format!("(tail {sid} {dlv} {slv} {os})"));
                    let src_bounded = self.var_fits_range(hyps, slv, 0, u32::MAX as i128);
                    self.needs_full_ranges |= !src_bounded;
                    let off_mentions_dst = self.expr_mentions_var(off, dlv);
                    *hyps = drop_var(dlv, hyps);
                    hyps.extend(len_range_hyps(dlv, u32::MAX as i128));
                    if dlv != slv && src_bounded {
                        if let Some(oe) = self.linearize_exact(off) {
                            if !off_mentions_dst {
                                let diff = LinExprLocal { terms: vec![(slv, 1)], c: 0 }.sub(&oe);
                                let dv = LinExprLocal { terms: vec![(dlv, 1)], c: 0 };
                                hyps.push(LinExprLocal::mk_le(&dv, &diff, 0));
                                hyps.push(LinExprLocal::mk_le(&diff, &dv, 0));
                            }
                        } else {
                            hyps.push(LinIneq::from_terms([(dlv, 1), (slv, -1)], 0));
                        }
                    }
                    if dst_tracked {
                        oct.forget(dlv);
                        oct.add_range(dlv, 0, u32::MAX as i128);
                        if dlv != slv && src_tracked {
                            if let PureExpr::Int(k, _, _) = off {
                                oct.add_diff(dlv, slv, -*k);
                                oct.add_diff(slv, dlv, *k);
                            } else {
                                oct.add_diff(dlv, slv, 0);
                            }
                        }
                    }
                }
                IrStmt::SliceTake { dst, slice, len, site_id, span, .. } => {
                    let sid = *site_id;
                    let ls = self.ser_cexpr(len, hyps);
                    let (slv, src_tracked) = self.resolve_len_var(*slice);
                    let (dlv, dst_tracked) = self.resolve_len_var(*dst);
                    if src_tracked {
                        self.prove_range(sid, "slice_take", *span, hyps, len, 0, slv, true);
                    } else {
                        self.record_site_diag(
                            sid, "slice_take", *span, false, Some(LeanRejectReason::ConservativeOp),
                            "source slice length untracked (exceeded VarMap MAX_PACK = 32)".into(),
                            "Reduce the number of live tracked locals/containers or split into helper functions.".into(),
                        );
                    }
                    out.push(format!("(take {sid} {dlv} {slv} {ls})"));
                    let src_bounded = self.var_fits_range(hyps, slv, 0, u32::MAX as i128);
                    self.needs_full_ranges |= !src_bounded;
                    let len_mentions_dst = self.expr_mentions_var(len, dlv);
                    *hyps = drop_var(dlv, hyps);
                    hyps.extend(len_range_hyps(dlv, u32::MAX as i128));
                    if dlv != slv && src_bounded && !len_mentions_dst {
                        if let Some(le) = self.linearize_exact(len) {
                            let dv = LinExprLocal { terms: vec![(dlv, 1)], c: 0 };
                            hyps.push(LinExprLocal::mk_le(&dv, &le, 0));
                            hyps.push(LinExprLocal::mk_le(&le, &dv, 0));
                        } else {
                            hyps.push(LinIneq::from_terms([(dlv, 1), (slv, -1)], 0));
                        }
                    }
                    if dst_tracked {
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
                IrStmt::ArenaNew { dst, budget_bytes, .. } => {
                    self.emit_eval_if_needed(budget_bytes, hyps, &mut out);
                    if let Some(&dlv) = self.vmap.len_var.get(dst) {
                        out.push(format!("(flen {dlv} 0)"));
                        *hyps = drop_var(dlv, hyps);
                        hyps.push(LinIneq::from_terms([(dlv, 1)], 0));
                        hyps.push(LinIneq::from_terms([(dlv, -1)], 0));
                        oct.forget(dlv);
                        oct.add_range(dlv, 0, 0);
                    }
                }
                IrStmt::PoolNew { dst, cap, .. } => {
                    self.emit_eval_if_needed(cap, hyps, &mut out);
                    if let Some(&dlv) = self.vmap.len_var.get(dst) {
                        out.push(format!("(flen {dlv} 0)"));
                        *hyps = drop_var(dlv, hyps);
                        hyps.push(LinIneq::from_terms([(dlv, 1)], 0));
                        hyps.push(LinIneq::from_terms([(dlv, -1)], 0));
                        oct.forget(dlv);
                        oct.add_range(dlv, 0, 0);
                    }
                }
                IrStmt::ArenaPush { arena, value, .. } => {
                    self.emit_eval_if_needed(value, hyps, &mut out);
                    if let Some(&alv) = self.vmap.len_var.get(arena) {
                        self.emit_havoc_vars(&[(alv, 0, i32::MAX as i128)], hyps, oct, &mut out);
                    }
                }
                // @ref LLP 0029.000#summary — Step 14.0b: exact `(flen lv 0)` for `Arena::clear()` (0 oracle steps)
                // and `(havoc ((lv 0 2147483647)))` for `Arena::fill(count, value)` (`0` lines in `lean/`).
                // Note: match `Checker.lean:469-471` exact hyp order (`+1 <= 0`, then `-1 <= 0`), NOT `range_hyps`!
                IrStmt::ArenaClear { arena, .. } => {
                    if let Some(&alv) = self.vmap.len_var.get(arena) {
                        out.push(format!("(flen {alv} 0)"));
                        *hyps = drop_var(alv, hyps);
                        hyps.push(LinIneq::from_terms([(alv, 1)], 0));
                        hyps.push(LinIneq::from_terms([(alv, -1)], 0));
                        oct.forget(alv);
                        oct.add_range(alv, 0, 0);
                    }
                }
                IrStmt::ArenaFill { arena, count, value, .. } => {
                    self.emit_eval_if_needed(count, hyps, &mut out);
                    self.emit_eval_if_needed(value, hyps, &mut out);
                    if let Some(&alv) = self.vmap.len_var.get(arena) {
                        self.emit_havoc_vars(&[(alv, 0, i32::MAX as i128)], hyps, oct, &mut out);
                    }
                }
                IrStmt::PoolInsert { dst, pool, value, .. } => {
                    self.emit_eval_if_needed(value, hyps, &mut out);
                    let mut hv = Vec::new();
                    if let Some(&plv) = self.vmap.len_var.get(pool) {
                        hv.push((plv, 0, i32::MAX as i128));
                    }
                    if let Some(&dv) = self.vmap.local_var.get(dst) {
                        let (lo, hi) = match self.f.locals[dst.0 as usize].ty {
                            Ty::Scalar(sc) => sc.bounds().unwrap_or((0, u32::MAX as i128)),
                            _ => (0, u32::MAX as i128),
                        };
                        hv.push((dv, lo, hi));
                    }
                    self.emit_havoc_vars(&hv, hyps, oct, &mut out);
                }
                IrStmt::PoolRemove { pool, handle, .. } => {
                    self.emit_eval_if_needed(handle, hyps, &mut out);
                    if let Some(&plv) = self.vmap.len_var.get(pool) {
                        self.emit_havoc_vars(&[(plv, 0, i32::MAX as i128)], hyps, oct, &mut out);
                    }
                }
                IrStmt::PoolGet { dst, handle, .. } => {
                    self.emit_eval_if_needed(handle, hyps, &mut out);
                    if let Some(&dv) = self.vmap.local_var.get(dst) {
                        let (lo, hi) = match self.f.locals[dst.0 as usize].ty {
                            Ty::Scalar(sc) => sc.bounds().unwrap_or((0, u32::MAX as i128)),
                            _ => (0, u32::MAX as i128),
                        };
                        self.emit_havoc_vars(&[(dv, lo, hi)], hyps, oct, &mut out);
                    }
                }
                IrStmt::PoolUpdate { handle, value, .. } => {
                    self.emit_eval_if_needed(handle, hyps, &mut out);
                    self.emit_eval_if_needed(value, hyps, &mut out);
                }
                IrStmt::PoolIsLive { handle, .. } => {
                    self.emit_eval_if_needed(handle, hyps, &mut out);
                }
                IrStmt::ArenaGet { dst, arena, index, site_id, span, .. } => {
                    let sid = *site_id;
                    let is = self.ser_cexpr(index, hyps);
                    let (lv, tracked) = self.resolve_len_var(*arena);
                    if tracked {
                        self.prove_range(sid, "bounds_check", *span, hyps, index, 1, lv, false);
                    } else {
                        self.record_site_diag(
                            sid, "bounds_check", *span, false, Some(LeanRejectReason::ConservativeOp),
                            "arena length untracked (exceeded VarMap MAX_PACK = 32)".into(),
                            "Reduce the number of live tracked locals/containers or split into helper functions.".into(),
                        );
                    }
                    out.push(format!("(chk {sid} {is} 1 {lv} false)"));
                    if let Some(ie) = self.linearize_exact(index) {
                        hyps.push(LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 0 }, &ie, 0));
                        hyps.push(LinExprLocal::mk_le(
                            &ie.add(&LinExprLocal { terms: vec![], c: 1 }),
                            &LinExprLocal { terms: vec![(lv, 1)], c: 0 },
                            0,
                        ));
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
                IrStmt::ArenaSet { arena, index, value, site_id, span, .. } => {
                    let sid = *site_id;
                    let is = self.ser_cexpr(index, hyps);
                    let (lv, tracked) = self.resolve_len_var(*arena);
                    if tracked {
                        self.prove_range(sid, "bounds_check", *span, hyps, index, 1, lv, false);
                    } else {
                        self.record_site_diag(
                            sid, "bounds_check", *span, false, Some(LeanRejectReason::ConservativeOp),
                            "arena length untracked (exceeded VarMap MAX_PACK = 32)".into(),
                            "Reduce the number of live tracked locals/containers or split into helper functions.".into(),
                        );
                    }
                    out.push(format!("(chk {sid} {is} 1 {lv} false)"));
                    if let Some(ie) = self.linearize_exact(index) {
                        hyps.push(LinExprLocal::mk_le(&LinExprLocal { terms: vec![], c: 0 }, &ie, 0));
                        hyps.push(LinExprLocal::mk_le(
                            &ie.add(&LinExprLocal { terms: vec![], c: 1 }),
                            &LinExprLocal { terms: vec![(lv, 1)], c: 0 },
                            0,
                        ));
                    }
                    self.emit_eval_if_needed(value, hyps, &mut out);
                }
                IrStmt::CageLoad { dst, offset, site_id, span, .. } => {
                    // Emit unprovable conservative `(chk sid offset 1 0 false)` so intrinsic `site_id`
                    // stays in 1-to-1 bijection while NEVER being approved, then havoc `dst`!
                    let sid = *site_id;
                    let os = self.ser_cexpr(offset, hyps);
                    self.record_site_diag(
                        sid, "bounds_check", *span, false, Some(LeanRejectReason::ConservativeOp),
                        "Tier-2 CageLoad is conservatively kept runtime-checked in Lean CheckIr".into(),
                        "Keep CageLoad runtime-checked or lower to a Tier-1 Slice/SlabView if static bounds elimination is needed.".into(),
                    );
                    out.push(format!("(chk {sid} {os} 1 0 false)"));
                    if let Some(&dv) = self.vmap.local_var.get(dst) {
                        let (lo, hi) = match self.f.locals[dst.0 as usize].ty {
                            Ty::Scalar(sc) => sc.bounds().unwrap_or((0, u32::MAX as i128)),
                            _ => (0, u32::MAX as i128),
                        };
                        self.emit_havoc_vars(&[(dv, lo, hi)], hyps, oct, &mut out);
                    }
                }
                IrStmt::CageStoreBarrier { offset, value, site_id, span, .. } => {
                    let sid = *site_id;
                    let os = self.ser_cexpr(offset, hyps);
                    self.record_site_diag(
                        sid, "bounds_check", *span, false, Some(LeanRejectReason::ConservativeOp),
                        "Tier-2 CageStoreBarrier is conservatively kept runtime-checked in Lean CheckIr".into(),
                        "Keep CageStoreBarrier runtime-checked or lower to a Tier-1 MutSlice.".into(),
                    );
                    out.push(format!("(chk {sid} {os} 1 0 false)"));
                    self.emit_eval_if_needed(value, hyps, &mut out);
                }
                IrStmt::BuiltinCall { dst, name, args, .. } => {
                    // Evaluate args (preserving any nested arithmetic trap SiteIds!) and havoc dst & mut args!
                    for (_, a) in args {
                        self.emit_eval_if_needed(a, hyps, &mut out);
                    }
                    let mut hv = Vec::new();
                    for (m, a) in args {
                        if matches!(m, ParamMode::InOut | ParamMode::Out | ParamMode::Move) {
                            if let PureExpr::Local(lid, _, _) = a {
                                if let Some(&v) = self.vmap.local_var.get(lid) {
                                    let (lo, hi) = match self.f.locals[lid.0 as usize].ty {
                                        Ty::Scalar(sc) => sc.bounds().unwrap_or((0, u32::MAX as i128)),
                                        _ => (0, u32::MAX as i128),
                                    };
                                    hv.push((v, lo, hi));
                                }
                                if let Some(&lv) = self.vmap.len_var.get(lid) {
                                    let (lo, hi) = self.local_len_range(*lid);
                                    hv.push((lv, lo, hi));
                                }
                            }
                        }
                    }
                    if let Some(d) = dst {
                        if let Some(&dv) = self.vmap.local_var.get(d) {
                            let (lo, hi) = pure_builtin_int_bounds(name).unwrap_or_else(|| {
                                match self.f.locals[d.0 as usize].ty {
                                    Ty::Scalar(sc) => sc.bounds().unwrap_or((0, u32::MAX as i128)),
                                    _ => (0, u32::MAX as i128),
                                }
                            });
                            hv.push((dv, lo, hi));
                        } else if let Some((lo, hi)) = pure_builtin_int_bounds(name) {
                            self.builtin_tmp_bounds.insert(*d, (lo, hi));
                        }
                        if let Some(&dlv) = self.vmap.len_var.get(d) {
                            let (lo, hi) = self.local_len_range(*d);
                            hv.push((dlv, lo, hi));
                        }
                    }
                    self.emit_havoc_vars(&hv, hyps, oct, &mut out);
                }
                IrStmt::If { cond, then_body, else_body, .. } => {
                    let cs = self.ser_cond(cond, hyps);
                    let prev_guard_hint = self.nonlinear_guard_hint.clone();
                    self.detect_nonlinear_guard(cond);
                    let jcut = self.alloc_cut();
                    let mut h_t = hyps.clone();
                    h_t.extend(self.cond_to_hyps(cond, true));
                    let mut o_t = oct.clone();
                    assume_cond(&mut o_t, cond, true, &self.vmap);
                    let tb = self.ser_stmts_with_exits(
                        then_body, &mut h_t, &mut o_t, break_cut, cont_cut, cont_shift,
                        jcut * 100_000 + 10_000, break_hyps_out, cont_hyps_out,
                    );

                    let mut h_e = hyps.clone();
                    h_e.extend(self.cond_to_hyps(cond, false));
                    let mut o_e = oct.clone();
                    assume_cond(&mut o_e, cond, false, &self.vmap);
                    let eb = self.ser_stmts_with_exits(
                        else_body, &mut h_e, &mut o_e, break_cut, cont_cut, cont_shift,
                        jcut * 100_000 + 50_000, break_hyps_out, cont_hyps_out,
                    );

                    let joined_oct = o_t.join(&o_e);
                    let join_invs = self.cut_candidates(&joined_oct);
                    let mut kept = Vec::new();
                    let mut ct = Vec::new();
                    let mut ce = Vec::new();
                    let mut prove_then = Prover::new(&h_t);
                    let mut prove_else = Prover::new(&h_e);
                    for inv in join_invs {
                        if let (Some(pt), Some(pe)) =
                            (prove_then.prove(&inv), prove_else.prove(&inv))
                        {
                            kept.push(inv);
                            ct.push(pt);
                            ce.push(pe);
                        }
                    }
                    self.cutpoints.push((jcut, kept.clone()));
                    self.cut_certs.push(((jcut, 0), ct));
                    self.cut_certs.push(((jcut, 1), ce));
                    // If one branch unconditionally terminates (early-return / break / continue guard!),
                    // preserve any non-linear guard hint for subsequent statements that depended on the guard!
                    let one_branch_exits = h_t.iter().any(|h| h.coeffs.is_empty() && h.rhs < 0)
                        || h_e.iter().any(|h| h.coeffs.is_empty() && h.rhs < 0);
                    if !one_branch_exits {
                        self.nonlinear_guard_hint = prev_guard_hint;
                    }
                    *hyps = kept;
                    *oct = joined_oct;
                    out.push(format!("(if {cs} ({}) ({}) {jcut})", tb.join(" "), eb.join(" ")));
                }
                IrStmt::ForCounted { iv, start, end, invariants, body, span, .. } => {
                    // Lean checks `exprValueFitsTy hyps ivTy endE` on `ForCounted`.
                    self.needs_full_ranges = true;
                    let (iv_v, iv_tracked) = self.resolve_iv_var(*iv);
                    let iv_ty = match self.f.locals[iv.0 as usize].ty { Ty::Scalar(sc) => sc, _ => ScalarTy::U32 };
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
                    let mut dropped_user_invs = Vec::new();
                    for inv_expr in invariants {
                        for ih in self.cond_to_hyps(inv_expr, true) {
                            if prove_entry.prove(&ih).is_none() {
                                dropped_user_invs.push(format_lin_ineq(&ih, &self.vmap, &self.local_names));
                            }
                        }
                    }
                    head_invs.retain(|inv| prove_entry.prove(inv).is_some());
                    if !dropped_user_invs.is_empty() {
                        self.record_fn_note(
                            *span,
                            LeanRejectReason::CutpointFail,
                            format!("`for` loop invariant not proved on entry: {}", dropped_user_invs.join(", ")),
                            "Ensure every `invariant` holds immediately on loop entry (before iteration 0).".into(),
                        );
                    }
                    let guard_expr = PureExpr::Binary {
                        op: BinOp::Lt,
                        lhs: Box::new(PureExpr::Local(*iv, Ty::Scalar(iv_ty), start.span())),
                        rhs: Box::new(end.clone()),
                        ty: Ty::Scalar(ScalarTy::Bool),
                        unchecked: false,
                        site_id: 0,
                        span: start.span(),
                    };
                    let guard_hyps = self.cond_to_hyps(&guard_expr, true);

                    let mut kept_head = head_invs;
                    let mut saved_break_hyps = Vec::new();
                    let mut saved_cont_hyps = Vec::new();
                    let (b_stmts, c_entry, c_back, c_cont) = loop {
                        let (sc0, cp0, sct0, cct0, ec0, wc0, dn0) = (
                            self.next_cut, self.cutpoints.len(), self.site_certs.len(),
                            self.cut_certs.len(), self.ens_certs.len(), self.wrap_certs.len(),
                            self.diag_notes.len(),
                        );
                        saved_break_hyps.clear();
                        saved_cont_hyps.clear();
                        let mut body_hyps = kept_head.clone();
                        body_hyps.extend(guard_hyps.clone());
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
                        kept_head = next_kept;
                    };
                    for inv_expr in invariants {
                        for ih in self.cond_to_hyps(inv_expr, true) {
                            if !kept_head.contains(&ih) && prove_entry.prove(&ih).is_some() {
                                self.record_fn_note(
                                    *span,
                                    LeanRejectReason::CutpointFail,
                                    format!("`for` loop invariant `{}` not inductive across back-edge/continue", format_lin_ineq(&ih, &self.vmap, &self.local_names)),
                                    "Ensure the invariant is preserved by every path through the loop body (and any `continue`).".into(),
                                );
                            }
                        }
                    }
                    let mut norm_exit = kept_head.clone();
                    norm_exit.extend(self.cond_to_hyps(&guard_expr, false));
                    let mut exit_invs = Vec::new();
                    let mut c_exit = Vec::new();
                    let mut prove_exit = Prover::new(&norm_exit);
                    let mut prove_breaks: Vec<Prover<'_>> = saved_break_hyps.iter().map(|bh| Prover::new(bh)).collect();
                    for inv in &kept_head {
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
                IrStmt::While { cond, invariants, body, span, .. } => {
                    self.needs_full_ranges |= !invariants.is_empty();
                    let hcut = self.alloc_cut();
                    let ecut = self.alloc_cut();
                    let prev_guard_hint = self.nonlinear_guard_hint.clone();
                    self.detect_nonlinear_guard(cond);
                    let loop_oct = self.compute_while_head_oct(oct, cond, invariants, body);
                    let mut head_invs = self.cut_candidates(&loop_oct);
                    let mut prove_entry = Prover::new(hyps);
                    let mut dropped_entry_invs = Vec::new();
                    for inv_expr in invariants {
                        for ih in self.cond_to_hyps(inv_expr, true) {
                            if prove_entry.prove(&ih).is_none() {
                                dropped_entry_invs.push(format_lin_ineq(&ih, &self.vmap, &self.local_names));
                            }
                        }
                    }
                    head_invs.retain(|inv| prove_entry.prove(inv).is_some());
                    if !dropped_entry_invs.is_empty() {
                        self.record_fn_note(
                            *span,
                            LeanRejectReason::CutpointFail,
                            format!("`while` loop invariant not proved on entry: {}", dropped_entry_invs.join(", ")),
                            "Ensure every `invariant` holds before entering the `while` loop.".into(),
                        );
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
                        saved_break_hyps.clear();
                        saved_cont_hyps.clear();
                        cs = self.ser_cond(cond, &kept_head);
                        let mut body_hyps = kept_head.clone();
                        body_hyps.extend(self.cond_to_hyps(cond, true));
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
                        kept_head = next_kept;
                    };
                    for inv_expr in invariants {
                        for ih in self.cond_to_hyps(inv_expr, true) {
                            if !kept_head.contains(&ih) && prove_entry.prove(&ih).is_some() {
                                self.record_fn_note(
                                    *span,
                                    LeanRejectReason::CutpointFail,
                                    format!("`while` loop invariant `{}` not inductive across back-edge/continue", format_lin_ineq(&ih, &self.vmap, &self.local_names)),
                                    "Strengthen or fix the `while` loop `invariant` so it holds after every iteration and `continue`.".into(),
                                );
                            }
                        }
                    }
                    self.nonlinear_guard_hint = prev_guard_hint;
                    let mut norm_exit = kept_head.clone();
                    norm_exit.extend(self.cond_to_hyps(cond, false));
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
                IrStmt::Call { dst, callee, args, site_id, span, .. } => {
                    let sid = *site_id;
                    let pcut = self.alloc_cut();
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
                    let mut callee_is_known = self.callee_meta.contains_key(callee);
                    let mut missing_call_goal: Option<String> = None;
                    if let Some(meta) = self.callee_meta.get(callee) {
                        // Mirror `Checker.lean:358,394-404,540-554` (`substIneq` + `calleeLenParamGoals`):
                        // callees with contracts OR constrained container params (`Arena`/`Pool`/`FixedArray`)
                        // check argument range hyps in Lean!
                        self.needs_full_ranges |= !meta.requires.is_empty()
                            || meta.has_ensures
                            || meta.len_max_by_idx.iter().any(|&(_, ml)| ml < u32::MAX as i128);
                        // Also check that `callee` appears BEFORE `self.f` in topological order!
                        if callee.0 >= self.f.id.0 {
                            callee_is_known = false;
                        }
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
                                                missing_call_goal = Some(format_lin_ineq(&g, &self.vmap, &self.local_names));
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
                            if let Some(sub) = crate::contracts::subst_contract_args(req, &meta.params, args) {
                                let goals = self.cond_to_hyps(&sub, true);
                                for g in goals {
                                    if let Some(pf) = extract_proof_cert(hyps, &g) {
                                        req_certs.push(pf);
                                    } else {
                                        if missing_call_goal.is_none() {
                                            missing_call_goal = Some(format_lin_ineq(&g, &self.vmap, &self.local_names));
                                        }
                                        all_ok = false;
                                    }
                                }
                            } else {
                                all_ok = false;
                            }
                        }
                        if callee_is_known && all_ok {
                            self.site_certs.push((sid, req_certs));
                            self.record_site_diag(
                                sid, "call_requires", *span, true, None,
                                "callee preconditions proved".into(), String::new(),
                            );
                        } else if callee_is_known {
                            let goal_s = missing_call_goal.unwrap_or_else(|| "callee requires clause".into());
                            let facts_s = summarize_hyps(hyps, &self.vmap, &self.local_names, 6);
                            self.record_site_diag(
                                sid, "call_requires", *span, false, Some(LeanRejectReason::CertMissing),
                                format!("cannot prove callee precondition `{goal_s}` from cutpoint facts: {facts_s}"),
                                format!("Establish `{goal_s}` before this call."),
                            );
                        }
                    }
                    if !callee_is_known {
                        if *callee == self.f.id {
                            self.record_fn_note(
                                *span,
                                LeanRejectReason::RecursiveOrForwardCall,
                                format!("function `{}` makes a direct recursive call (rejected fail-closed by Lean acyclic call checker)", self.f.name),
                                "Rewrite recursion as a bounded `for`/`while` loop so Lean can certify sites.".into(),
                            );
                            self.record_site_diag(
                                sid, "call_requires", *span, false, Some(LeanRejectReason::RecursiveOrForwardCall),
                                format!("recursive call in `{}` rejected fail-closed by Lean acyclic checker", self.f.name),
                                "Eliminate recursion (use a bounded loop) so Lean can certify this function.".into(),
                            );
                        } else if self.callee_meta.contains_key(callee) {
                            self.record_site_diag(
                                sid, "call_requires", *span, false, Some(LeanRejectReason::RecursiveOrForwardCall),
                                "forward intra-module call (callee declared after caller) is conservative in Lean topological order".into(),
                                "Define helper callee earlier in the module so Lean checks it bottom-up before callers.".into(),
                            );
                        } else {
                            self.record_site_diag(
                                sid, "call_requires", *span, false, Some(LeanRejectReason::ConservativeOp),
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
                    let dst_s = if let Some(d) = dst {
                        if let Some(&dv) = self.vmap.local_var.get(d) {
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
                            if let Some(&dlv) = self.vmap.len_var.get(d) {
                                let (lo, hi) = self.local_len_range(*d);
                                havocs.push(format!("({dlv} {lo} {hi})"));
                                after_hyps = drop_var(dlv, &after_hyps);
                                after_hyps.extend(range_hyps(dlv, lo, hi));
                                oct.forget(dlv);
                                reseed_var_type_bounds(oct, dlv, &self.f.locals, &self.vmap);
                            }
                            "_".into()
                        }
                    } else { "_".into() };
                    let post_certs = self.prove_goals(&after_hyps, &after_hyps);
                    self.cutpoints.push((pcut, after_hyps.clone()));
                    self.cut_certs.push(((pcut, 0), post_certs));
                    *hyps = after_hyps;
                    if callee_is_known {
                        out.push(format!(
                            "(call {sid} {} ({}) {dst_s} ({}) {pcut})",
                            callee.0,
                            arg_strs.join(" "),
                            havocs.join(" ")
                        ));
                    } else if *callee == self.f.id {
                        // Self-recursive call: keep `(call ...)` so `Checker.lean`'s `allAcyclic`
                        // rejects the recursive SCC fail-closed (`Mut 7`)!
                        out.push(format!(
                            "(call {sid} {} ({}) {dst_s} ({}) {pcut})",
                            callee.0,
                            arg_strs.join(" "),
                            havocs.join(" ")
                        ));
                    } else {
                        // Cross-module / forward callee: emit unprovable conservative check at `sid`
                        // + evaluate args + havoc dst/mut vars!
                        out.push(format!("(chk {sid} (opaque u32) 1 0 false)"));
                        for (_, a) in args {
                            self.emit_eval_if_needed(a, hyps, &mut out);
                        }
                        if !havocs.is_empty() {
                            out.push(format!("(havoc ({}))", havocs.join(" ")));
                        }
                    }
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
                IrStmt::Tailcall { args, .. } => {
                    for (_, a) in args {
                        self.emit_eval_if_needed(a, hyps, &mut out);
                    }
                    *hyps = vec![LinIneq { coeffs: BTreeMap::new(), rhs: -1 }];
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                    out.push("(ret _)".into());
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
                    if cont_cut.is_some() {
                        let c_hyps = if let Some((iv_v, iv_ty, delta)) = cont_shift {
                            let mut shifted: Vec<LinIneq> =
                                hyps.iter().map(|h| shift_var_in_ineq(iv_v, delta, h)).collect();
                            shifted.extend(var_range_hyps(iv_v, iv_ty));
                            shifted
                        } else {
                            hyps.clone()
                        };
                        cont_hyps_out.push(c_hyps);
                    }
                    *hyps = vec![LinIneq { coeffs: BTreeMap::new(), rhs: -1 }];
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                    out.push("cont".into());
                }
                IrStmt::WithLock { init_call, body, .. } => {
                    if let Some(ic) = init_call {
                        let init_stmts = self.ser_stmts_with_exits(
                            std::slice::from_ref(ic.as_ref()), hyps, oct, break_cut, cont_cut, cont_shift,
                            tag, break_hyps_out, cont_hyps_out,
                        );
                        out.extend(init_stmts);
                        tag = tag_base + (out.len() as u32) * 100;
                    }
                    let inner = self.ser_stmts_with_exits(
                        body, hyps, oct, break_cut, cont_cut, cont_shift,
                        tag, break_hyps_out, cont_hyps_out,
                    );
                    out.extend(inner);
                }
                IrStmt::Match { scrutinee, arms, .. } => {
                    self.emit_eval_if_needed(scrutinee, hyps, &mut out);
                    let mut arm_parts: Vec<(Vec<String>, u32)> = Vec::with_capacity(arms.len());
                    let mut joined_oct = ClosedOctagon::bottom(self.vmap.n());
                    for arm in arms {
                        let jcut = self.alloc_cut();
                        let (mut ah, mut ao) = (hyps.clone(), oct.clone());
                        let ab = self.ser_stmts_with_exits(
                            &arm.body, &mut ah, &mut ao, break_cut, cont_cut, cont_shift,
                            jcut * 100_000 + 10_000, break_hyps_out, cont_hyps_out,
                        );
                        self.cutpoints.push((jcut, vec![]));
                        self.cut_certs.push(((jcut, 0), vec![]));
                        self.cut_certs.push(((jcut, 1), vec![]));
                        joined_oct = joined_oct.join(&ao);
                        arm_parts.push((ab, jcut));
                    }
                    let mut nested: Vec<String> = Vec::new();
                    for (ab, jcut) in arm_parts.into_iter().rev() {
                        nested = vec![format!("(if opaque ({}) ({}) {jcut})", ab.join(" "), nested.join(" "))];
                    }
                    out.extend(nested);
                    *hyps = vec![];
                    *oct = joined_oct;
                }
                IrStmt::SwitchInt { scrutinee, arms, default, .. } => {
                    self.emit_eval_if_needed(scrutinee, hyps, &mut out);
                    let mut arm_parts: Vec<(String, Vec<String>, u32, Vec<LinIneq>)> =
                        Vec::with_capacity(arms.len());
                    let mut joined_oct = ClosedOctagon::bottom(self.vmap.n());
                    let scrut_has_sites = expr_has_trap_site(scrutinee);
                    for arm in arms {
                        let jcut = self.alloc_cut();
                        // Avoid duplicating `scrutinee`'s intrinsic `SiteId`s across multiple arms!
                        let cond_s = if !scrut_has_sites {
                            if let [val] = arm.values.as_slice() {
                                let ss = self.ser_cexpr(scrutinee, hyps);
                                let st = match scrutinee.ty() { Ty::Scalar(sc) => scalar_tag_lean(sc), _ => "u32" };
                                format!("(eq {ss} (lit {val} {st}))")
                            } else {
                                "opaque".into()
                            }
                        } else {
                            "opaque".into()
                        };
                        let (mut ah, mut ao) = (hyps.clone(), oct.clone());
                        if !scrut_has_sites {
                            if let ([val], Some(sv)) = (arm.values.as_slice(), expr_as_var(scrutinee, &self.vmap)) {
                                ah.push(LinIneq::from_terms([(sv, 1)], *val));
                                ah.push(LinIneq::from_terms([(sv, -1)], -*val));
                                ao.add_range(sv, *val, *val);
                            }
                        }
                        let ab = self.ser_stmts_with_exits(
                            &arm.body, &mut ah, &mut ao, break_cut, cont_cut, cont_shift,
                            jcut * 100_000 + 10_000, break_hyps_out, cont_hyps_out,
                        );
                        joined_oct = joined_oct.join(&ao);
                        arm_parts.push((cond_s, ab, jcut, ah));
                    }
                    let (mut dh, mut do_) = (hyps.clone(), oct.clone());
                    let def_tag = arm_parts.last().map(|p| p.2 * 100_000 + 50_000).unwrap_or(tag + 80);
                    let mut nested = self.ser_stmts_with_exits(
                        default, &mut dh, &mut do_, break_cut, cont_cut, cont_shift,
                        def_tag, break_hyps_out, cont_hyps_out,
                    );
                    joined_oct = joined_oct.join(&do_);
                    // Synthesize bottom-up join cutpoints preserving all shared invariants (e.g. `bytes.len <= u32::MAX`)!
                    let candidates = self.cut_candidates(&joined_oct);
                    let mut cur_else_hyps = dh;
                    for (cond_s, ab, jcut, ah) in arm_parts.into_iter().rev() {
                        let mut kept = Vec::new();
                        let mut ct = Vec::new();
                        let mut ce = Vec::new();
                        let mut prove_arm = Prover::new(&ah);
                        let mut prove_else = Prover::new(&cur_else_hyps);
                        for inv in &candidates {
                            if let (Some(pt), Some(pe)) =
                                (prove_arm.prove(inv), prove_else.prove(inv))
                            {
                                kept.push(inv.clone());
                                ct.push(pt);
                                ce.push(pe);
                            }
                        }
                        self.cutpoints.push((jcut, kept.clone()));
                        self.cut_certs.push(((jcut, 0), ct));
                        self.cut_certs.push(((jcut, 1), ce));
                        cur_else_hyps = kept;
                        nested = vec![format!("(if {cond_s} ({}) ({}) {jcut})", ab.join(" "), nested.join(" "))];
                    }
                    out.extend(nested);
                    *hyps = cur_else_hyps;
                    *oct = joined_oct;
                }
                IrStmt::FieldAssign { value, .. } | IrStmt::Give { value, .. } => {
                    self.emit_eval_if_needed(value, hyps, &mut out);
                }
                IrStmt::Fail { value, .. } => {
                    self.emit_eval_if_needed(value, hyps, &mut out);
                    *hyps = vec![LinIneq { coeffs: BTreeMap::new(), rhs: -1 }];
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                    out.push("(ret _)".into());
                }
                IrStmt::V128Or { lhs, rhs, .. } => {
                    self.emit_eval_if_needed(lhs, hyps, &mut out);
                    self.emit_eval_if_needed(rhs, hyps, &mut out);
                }
                IrStmt::V128AllAscii { val, .. } => {
                    self.emit_eval_if_needed(val, hyps, &mut out);
                }
                IrStmt::DropLocal { .. } => {}
            }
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
        let _ = (cond, UnclosedOctagon::from_closed(entry.clone()));
        for inv in invariants {
            assume_cond(&mut head, inv, true, &self.vmap);
        }
        head
    }
}
