//! Statement-level total `TypedIR -> CheckIr` lowering and cutpoint witness synthesis
//! (`LLP 0019.000 §1.1`). Split out of `witness.rs` to stay cleanly under the 1,500-LOC cap.

use laser_ir::*;
use laser_syntax::ParamMode;

use crate::cert_extract::{extract_proof_cert, Prover};
use crate::domain_ops::{
    assume_cond, eval_interval, eval_var_plus_const, expr_as_var, reseed_var_type_bounds,
};
use crate::farkas::LinIneq;
use crate::lean_diag::LeanRejectReason;
use crate::lean_mask::{
    drop_var, len_range_hyps, scalar_tag_lean, shift_var_in_ineq, var_range_hyps,
};
use crate::octagon::ClosedOctagon;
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
    pub(crate) fn ser_stmts_with_exits(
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
                    let w = needle.len() as i128;
                    if tracked {
                        self.prove_range(sid, "bounds_check", *span, hyps, index, w, lv, w == 0);
                    } else {
                        self.record_site_diag(
                            sid, "bounds_check", *span, false, Some(LeanRejectReason::ConservativeOp),
                            "slice length untracked (exceeded VarMap MAX_PACK = 32)".into(),
                            "Reduce the number of live tracked locals/containers in this function or split into helper functions.".into(),
                        );
                    }
                    out.push(format!("(chk {sid} {is} {w} {lv} {})", w == 0));
                    if !tracked { continue; }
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
                IrStmt::V128LoadU { slice, index, width, site_id, span, .. } => {
                    let sid = *site_id;
                    let w = *width as i128;
                    let is = self.ser_cexpr(index, hyps);
                    let (lv, tracked) = self.resolve_len_var(*slice);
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
                // @ref LLP 0041.007#trial-revision — reacquire from the
                // current length, never keep an earlier iteration's facts.
                IrStmt::ArenaAsSlice {
                    dst, arena, span, ..
                } => {
                    if let Some(&dlv) = self.vmap.len_var.get(dst) {
                        if let Some(&slv) = self.vmap.len_var.get(arena) {
                            out.push(format!("(assign {dlv} u32 (var {slv} u32))"));
                            let p = PureExpr::ContainerLen {
                                container: *arena,
                                span: *span,
                            };
                            *hyps = self.apply_assign_hyps(hyps, dlv, ScalarTy::U32, &p, tag);
                            oct.forget(dlv);
                            oct.add_diff(dlv, slv, 0);
                            oct.add_diff(slv, dlv, 0);
                        } else {
                            self.emit_havoc_vars(
                                &[(dlv, 0, u32::MAX as i128)],
                                hyps,
                                oct,
                                &mut out,
                            );
                        }
                    }
                }
                IrStmt::FixedAsSlice { dst, .. } => {
                    if let (Some(len), Some(&dlv)) = (
                        s.fixed_view_len(&self.f.locals, self.records),
                        self.vmap.len_var.get(dst),
                    ) {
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
                IrStmt::ArenaPop { arena, .. } => {
                    if let Some(&alv) = self.vmap.len_var.get(arena) {
                        self.emit_havoc_vars(&[(alv, 0, i32::MAX as i128)], hyps, oct, &mut out);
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
                    h_t.extend(self.cond_to_hyps_in(cond, true, hyps));
                    let mut o_t = oct.clone();
                    assume_cond(&mut o_t, cond, true, &self.vmap);
                    let tb = self.ser_stmts_with_exits(
                        then_body, &mut h_t, &mut o_t, break_cut, cont_cut, cont_shift,
                        jcut * 100_000 + 10_000, break_hyps_out, cont_hyps_out,
                    );

                    let mut h_e = hyps.clone();
                    h_e.extend(self.cond_to_hyps_in(cond, false, hyps));
                    let mut o_e = oct.clone();
                    assume_cond(&mut o_e, cond, false, &self.vmap);
                    let eb = self.ser_stmts_with_exits(
                        else_body, &mut h_e, &mut o_e, break_cut, cont_cut, cont_shift,
                        jcut * 100_000 + 50_000, break_hyps_out, cont_hyps_out,
                    );

                    let joined_oct = o_t.join(&o_e);
                    let mut join_invs = self.cut_candidates(&joined_oct);
                    crate::stride::propose_bounds(&mut join_invs, hyps);
                    let then_exits = h_t.iter().any(|h| h.coeffs.is_empty() && h.rhs < 0);
                    self.propose_capacity(&mut join_invs, if then_exits { &h_e } else { &h_t });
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
                    let one_branch_exits = then_exits
                        || h_e.iter().any(|h| h.coeffs.is_empty() && h.rhs < 0);
                    if !one_branch_exits {
                        self.nonlinear_guard_hint = prev_guard_hint;
                    }
                    *hyps = kept;
                    *oct = joined_oct;
                    out.push(format!("(if {cs} ({}) ({}) {jcut})", tb.join(" "), eb.join(" ")));
                }
                IrStmt::ForCounted { iv, start, end, invariants, body, span, .. } => {
                    self.ser_for_counted(*iv, start, end, invariants, body, *span, hyps, oct, tag, &mut out);
                }
                IrStmt::While { cond, invariants, body, span, .. } => {
                    self.ser_while(cond, invariants, body, *span, hyps, oct, &mut out);
                }
                IrStmt::Call { dst, callee, args, site_id, span, .. } => {
                    self.ser_call(*dst, *callee, args, *site_id, *span, hyps, oct, &mut out);
                }
                IrStmt::Tailcall { args, .. } => {
                    for (_, a) in args {
                        self.emit_eval_if_needed(a, hyps, &mut out);
                    }
                    *hyps = vec![LinIneq::from_terms([], -1)];
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                    if !self.ens_goals.is_empty() {
                        self.ens_certs.push(vec![None; self.ens_goals.len()]);
                    }
                    out.push("(ret _)".into());
                }
                IrStmt::Return { value, .. } => {
                    // @ref LLP 0048.000#revision — one scalar operand
                    // carries the result of the nominal constructor.
                    // @ref LLP 0043.043.000#length-evidence — project the
                    // actual returned descriptor at every successful exit.
                    let len;
                    let value = match (&self.vmap.record_result, value.as_ref()) {
                        (_, Some(PureExpr::Local(id, Ty::Slice { .. }, span))) if self.f.returns_window() => {
                            len = PureExpr::SliceLen { slice: *id, span: *span };
                            Some(&len)
                        }
                        (Some(id), Some(PureExpr::RecordLit { record, fields, .. })) if id == record => fields.first(),
                        (_, value) => value,
                    };
                    let vs = match value {
                        Some(v) => self.ser_cexpr(v, hyps),
                        None => "_".into(),
                    };
                    let ret_hyps = if let (Some(rv), Some(v), Ty::Scalar(rty)) =
                        (self.vmap.result_var, value, if self.vmap.record_result.is_some() || self.f.returns_window() { Ty::Scalar(ScalarTy::U32) } else { self.f.ret_ty })
                    {
                        self.apply_assign_hyps(hyps, rv, rty, v, tag + 50)
                    } else {
                        hyps.clone()
                    };
                    if !self.ens_goals.is_empty() {
                        self.ens_certs.push(self.ens_goals.iter()
                            .map(|goal| extract_proof_cert(&ret_hyps, goal)).collect());
                    }
                    *hyps = vec![LinIneq::from_terms([], -1)];
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                    out.push(format!("(ret {vs})"));
                }
                IrStmt::Break(_) => {
                    if break_cut.is_some() {
                        break_hyps_out.push(hyps.clone());
                    }
                    *hyps = vec![LinIneq::from_terms([], -1)];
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
                    *hyps = vec![LinIneq::from_terms([], -1)];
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
                    // @ref LLP 0043.012#second-revision — include the empty opaque
                    // alternative. No proof relies on the last arm always firing.
                    let mut joined_oct = if arms.iter().any(|arm| !arm.bindings.is_empty()) {
                        oct.clone()
                    } else {
                        ClosedOctagon::bottom(self.vmap.n())
                    };
                    for arm in arms {
                        let jcut = self.alloc_cut();
                        let (mut ah, mut ao) = (hyps.clone(), oct.clone());
                        let mut ab = Vec::new();
                        for id in &arm.bindings {
                            if let Some(&v) = self.vmap.local_var.get(id)
                                && let Ty::Scalar(sc) = self.f.locals[id.0 as usize].ty
                                && let Some((lo, hi)) = sc.bounds()
                            {
                                self.emit_havoc_vars(&[(v, lo, hi)], &mut ah, &mut ao, &mut ab);
                            } else if let Some(&v) = self.vmap.len_var.get(id) {
                                let (lo, hi) = self.local_len_range(*id);
                                self.emit_havoc_vars(&[(v, lo, hi)], &mut ah, &mut ao, &mut ab);
                            }
                        }
                        ab.extend(self.ser_stmts_with_exits(
                            &arm.body, &mut ah, &mut ao, break_cut, cont_cut, cont_shift,
                            jcut * 100_000 + 10_000, break_hyps_out, cont_hyps_out,
                        ));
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
                    *hyps = vec![LinIneq::from_terms([], -1)];
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                    if !self.ens_goals.is_empty() {
                        self.ens_certs.push(vec![None; self.ens_goals.len()]);
                    }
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

    pub(crate) fn step_oct_assign(&self, dst_v: usize, value: &PureExpr, oct: &mut ClosedOctagon) {
        if let Some((v, c)) = eval_var_plus_const(value, &self.vmap) {
            if v == dst_v {
                oct.assign_increment(dst_v, c);
            } else {
                oct.forget(dst_v);
                oct.add_eq_offset(dst_v, v, c);
            }
            // @ref LLP 0041#counted-loop-expressions — a successful
            // assignment still fits its declared type. Keep the check on
            // the RHS independent from every fact about the result.
            reseed_var_type_bounds(oct, dst_v, &self.f.locals, &self.vmap);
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
}
