//! Tier-1 Octagon variable packing (`VarMap`), condition transfer (`assume_cond` / `assume_le`),
//! interval/linear evaluation, and conservative loop modification analysis (`LLP 0015.001 §1`,
//! `LLP 0015.003 §1a`).
//!
//! Split out of `verify_t1.rs` to stay cleanly under the 1,500-line file cap.
//!
//! @ref LLP 0015.001#1-runtime-length-cap--per-site-arenalen-proof-regressions-positive--negative — Arena.len packing and loop mutability

use std::collections::{BTreeMap, BTreeSet};

use laser_ir::*;
use laser_syntax::{BinOp, ParamMode};

use crate::farkas::LinIneq;
use crate::octagon::ClosedOctagon;

#[derive(Clone)]
pub(crate) struct VarMap {
    /// Map `LocalId` (scalar integer) -> octagon var index.
    pub(crate) local_var: BTreeMap<LocalId, usize>,
    /// Map `LocalId` (slice/slab/frame/arena/pool) -> octagon var index for its `.len` / `.cap`.
    pub(crate) len_var: BTreeMap<LocalId, usize>,
    /// Dedicated octagon var for scalar `result` when checking `ensures:` at `Return` (`LLP 0018.000 §1.1`).
    pub(crate) result_var: Option<usize>,
    /// End of the prefix `[0..index_vars)` holding container lengths, indices, and length-guard vars
    /// (`LLP 0028.000` Step 13.0 projected cutpoint candidates).
    pub(crate) index_vars: usize,
    names: Vec<String>,
}

impl VarMap {
    pub(crate) fn build(f: &IrFunction) -> Self {
        Self::pack(f, |_| false)
    }

    pub(crate) fn pack(f: &IrFunction, has_result: impl Fn(FnId) -> bool) -> Self {
        let mut local_var = BTreeMap::new();
        let mut len_var = BTreeMap::new();
        let mut names = Vec::new();
        // Prioritize slices/containers first, then integer locals actually referenced in bounds
        // indices/guards (`index_priority`), then remaining user-named integer locals (`k <= 32`).
        // This guarantees variables like `ji`, `tgt`, `try_start`, `handler_pc`, `jmp_tgt`, `next_pc`
        // ALWAYS enter the octagon pack even in 40-local verifier functions (`LLP 0015.001 §1`)!
        const MAX_PACK: usize = 32;
        for l in &f.locals {
            if names.len() >= MAX_PACK {
                break;
            }
            if matches!(
                l.ty,
                Ty::Slice { .. }
                    | Ty::SlabView(_) | Ty::RowEdit(_)
                    | Ty::FrameBuffer(_)
                    | Ty::Arena(_)
                    | Ty::ArenaScalar(_)
                    | Ty::ArenaHandle(_)
                    | Ty::Pool(_)
                    | Ty::FixedArray { .. }
            ) {
                let idx = names.len();
                len_var.insert(l.id, idx);
                names.push(format!("{}.len", l.name));
            }
        }
        let mut hot_ints = BTreeSet::new();
        let mut returns = Vec::new();
        collect_bounds_indexed_locals(&f.body, &mut hot_ints, &mut |dst, callee| {
            if callee.0 < f.id.0 && has_result(callee) {
                returns.push(dst);
            }
        });
        for l in &f.locals {
            if names.len() >= MAX_PACK {
                break;
            }
            if !l.field_snapshot && l.ty.is_int() && !l.name.starts_with("__t") && hot_ints.contains(&l.id) {
                let idx = names.len();
                local_var.insert(l.id, idx);
                names.push(l.name.clone());
            }
        }
        let index_vars = names.len();
        for l in &f.locals {
            if names.len() >= MAX_PACK {
                break;
            }
            if !l.field_snapshot && l.ty.is_int() && !l.name.starts_with("__t") && !local_var.contains_key(&l.id) {
                let idx = names.len();
                local_var.insert(l.id, idx);
                names.push(l.name.clone());
            }
        }
        let mut result_var = None;
        if f.ret_ty.is_int() && !f.ensures.is_empty() && names.len() < MAX_PACK {
            let idx = names.len();
            result_var = Some(idx);
            names.push("result".to_string());
        }
        // Use spare slots only. A helper must never evict a user local,
        // a length, or the function's own result from the bounded pack.
        // @ref LLP 0034.007#guarded-record-reads — field snapshots must
        // also leave the original call-result allocation undisturbed.
        let fields = f.locals.iter().filter(|l| l.field_snapshot).map(|l| l.id);
        for dst in returns.into_iter().chain(fields) {
            if names.len() == MAX_PACK {
                break;
            }
            if !local_var.contains_key(&dst) && f.locals[dst.0 as usize].ty.is_int() {
                local_var.insert(dst, names.len());
                names.push(f.locals[dst.0 as usize].name.clone());
            }
        }
        Self {
            local_var,
            len_var,
            result_var,
            index_vars,
            names,
        }
    }

    pub(crate) fn n(&self) -> usize {
        self.names.len()
    }

    pub(crate) fn format_facts(&self, oct: &ClosedOctagon) -> Vec<String> {
        let mut out = Vec::new();
        if oct.is_bottom() {
            out.push("unreachable (bottom)".into());
            return out;
        }
        for i in 0..self.n() {
            let (lo, hi) = oct.bounds(i);
            if lo.is_some() || hi.is_some() {
                let lo_s = lo.map(|v| v.to_string()).unwrap_or_else(|| "-inf".into());
                let hi_s = hi.map(|v| v.to_string()).unwrap_or_else(|| "+inf".into());
                out.push(format!("{} in [{lo_s}, {hi_s}]", self.names[i]));
            }
            for j in 0..self.n() {
                if i != j {
                    if let Some(d) = oct.diff_upper(i, j) {
                        if d.abs() <= 4 {
                            out.push(format!("{} - {} <= {d}", self.names[i], self.names[j]));
                        }
                    }
                }
            }
        }
        out
    }

    pub(crate) fn collect_lin_hyps(&self, oct: &ClosedOctagon) -> Vec<LinIneq> {
        let mut hyps = Vec::new();
        if oct.is_bottom() {
            return hyps;
        }
        for i in 0..self.n() {
            let (lo, hi) = oct.bounds(i);
            if let Some(h) = hi {
                hyps.push(LinIneq::from_terms([(i, 1)], h));
            }
            if let Some(l) = lo {
                hyps.push(LinIneq::from_terms([(i, -1)], -l));
            }
            for j in 0..self.n() {
                if i != j {
                    if let Some(d) = oct.diff_upper(i, j) {
                        hyps.push(LinIneq::from_terms([(i, 1), (j, -1)], d));
                    }
                    if let Some(s) = oct.sum_upper(i, j) {
                        hyps.push(LinIneq::from_terms([(i, 1), (j, 1)], s));
                    }
                }
            }
        }
        hyps
    }
}

fn collect_expr_locals(e: &PureExpr, out: &mut BTreeSet<LocalId>) {
    match e {
        PureExpr::Local(lid, _, _) => {
            out.insert(*lid);
        }
        PureExpr::Unary { expr, .. } | PureExpr::Cast { expr, .. } => {
            collect_expr_locals(expr, out)
        }
        PureExpr::Binary { lhs, rhs, .. } => {
            collect_expr_locals(lhs, out);
            collect_expr_locals(rhs, out);
        }
        PureExpr::FieldGet { base, .. } => collect_expr_locals(base, out),
        _ => {}
    }
}

fn collect_bounds_indexed_locals(
    stmts: &[IrStmt],
    out: &mut BTreeSet<LocalId>,
    call: &mut impl FnMut(LocalId, FnId),
) {
    for s in stmts {
        match s {
            IrStmt::Call { dst: Some(dst), callee, .. } => call(*dst, *callee),
            IrStmt::SliceLoad { index, .. }
            | IrStmt::SliceStore { index, .. }
            | IrStmt::SliceEqAt { index, .. }
            | IrStmt::SliceReadLe { index, .. }
            | IrStmt::V128LoadU { index, .. }
            | IrStmt::ArenaGet { index, .. }
            | IrStmt::ArenaSet { index, .. } => collect_expr_locals(index, out),
            IrStmt::SliceTail { off, .. } => collect_expr_locals(off, out),
            IrStmt::SliceTake { len, .. } => collect_expr_locals(len, out),
            IrStmt::If {
                cond,
                then_body,
                else_body,
                ..
            } => {
                if expr_mentions_len(cond) {
                    collect_expr_locals(cond, out);
                }
                collect_bounds_indexed_locals(then_body, out, call);
                collect_bounds_indexed_locals(else_body, out, call);
            }
            IrStmt::ForCounted {
                iv,
                start,
                end,
                body,
                ..
            } => {
                out.insert(*iv);
                collect_expr_locals(start, out);
                collect_expr_locals(end, out);
                collect_bounds_indexed_locals(body, out, call);
            }
            IrStmt::While { cond, body, .. } => {
                if expr_mentions_len(cond) {
                    collect_expr_locals(cond, out);
                }
                collect_bounds_indexed_locals(body, out, call);
            }
            IrStmt::WithLock { body, .. } => collect_bounds_indexed_locals(body, out, call),
            IrStmt::Match { arms, .. } => {
                for a in arms {
                    collect_bounds_indexed_locals(&a.body, out, call);
                }
            }
            IrStmt::SwitchInt { arms, default, .. } => {
                for a in arms {
                    collect_bounds_indexed_locals(&a.body, out, call);
                }
                collect_bounds_indexed_locals(default, out, call);
            }
            _ => {}
        }
    }
}

fn expr_mentions_len(e: &PureExpr) -> bool {
    match e {
        PureExpr::SliceLen { .. } | PureExpr::ContainerLen { .. } => true,
        PureExpr::Unary { expr, .. } | PureExpr::Cast { expr, .. } => expr_mentions_len(expr),
        PureExpr::Binary { lhs, rhs, .. } => expr_mentions_len(lhs) || expr_mentions_len(rhs),
        _ => false,
    }
}

/// Conservatively collect every octagon variable (both scalar `local_var` and container `len_var`)
/// that MAY be modified inside `stmts` (`LLP 0015.001 §1` conservative loop-mutability rule):
/// - Any `ArenaPush`, `PoolInsert`, `PoolRemove`, OR any `Call`/`BuiltinCall` passing a container
///   with `Out`/`InOut`/`Move` mode conservatively havocs that container's `len_var`!
/// - Read-only containers (`ArenaGet`, `in` call args) are NOT marked modified!
pub(crate) fn collect_modified_vars(stmts: &[IrStmt], vmap: &VarMap) -> Vec<usize> {
    let mut out = Vec::new();
    fn push_uniq(out: &mut Vec<usize>, v: usize) {
        if !out.contains(&v) {
            out.push(v);
        }
    }
    fn walk(stmts: &[IrStmt], vmap: &VarMap, out: &mut Vec<usize>) {
        for s in stmts {
            match s {
                IrStmt::Let { dst, .. }
                | IrStmt::Assign { dst, .. }
                | IrStmt::SliceLoad { dst, .. }
                | IrStmt::SliceReadLe { dst, .. }
                | IrStmt::ArenaGet { dst, .. }
                | IrStmt::CageLoad { dst, .. } => {
                    if let Some(&v) = vmap.local_var.get(dst) {
                        push_uniq(out, v);
                    }
                }
                IrStmt::ArenaNew { dst, .. }
                | IrStmt::PoolNew { dst, .. }
                | IrStmt::SliceTail { dst, .. }
                | IrStmt::SliceTake { dst, .. }
                | IrStmt::FixedAsSlice { dst, .. } => {
                    if let Some(&v) = vmap.len_var.get(dst) {
                        push_uniq(out, v);
                    }
                }
                IrStmt::ArenaPush { arena, .. }
                | IrStmt::ArenaPop { arena, .. } | IrStmt::ArenaClear { arena, .. }
                | IrStmt::ArenaFill { arena, .. } => {
                    if let Some(&v) = vmap.len_var.get(arena) {
                        push_uniq(out, v);
                    }
                }
                IrStmt::PoolInsert { pool, .. } | IrStmt::PoolRemove { pool, .. } => {
                    if let Some(&v) = vmap.len_var.get(pool) {
                        push_uniq(out, v);
                    }
                }
                IrStmt::Call { dst, args, .. } | IrStmt::BuiltinCall { dst, args, .. } => {
                    if let Some(d) = dst {
                        if let Some(&v) = vmap.local_var.get(d) {
                            push_uniq(out, v);
                        }
                        if let Some(&v) = vmap.len_var.get(d) {
                            push_uniq(out, v);
                        }
                    }
                    for (m, a) in args {
                        if matches!(m, ParamMode::Out | ParamMode::InOut | ParamMode::Move) {
                            if let PureExpr::Local(l, _, _) = a {
                                if let Some(&v) = vmap.local_var.get(l) {
                                    push_uniq(out, v);
                                }
                                if let Some(&v) = vmap.len_var.get(l) {
                                    push_uniq(out, v);
                                }
                            }
                        }
                    }
                }
                IrStmt::If {
                    then_body,
                    else_body,
                    ..
                } => {
                    walk(then_body, vmap, out);
                    walk(else_body, vmap, out);
                }
                IrStmt::ForCounted { iv, body, .. } => {
                    if let Some(&v) = vmap.local_var.get(iv) {
                        push_uniq(out, v);
                    }
                    walk(body, vmap, out);
                }
                IrStmt::While { body, .. } | IrStmt::WithLock { body, .. } => {
                    walk(body, vmap, out);
                }
                IrStmt::Match { arms, .. } => {
                    for a in arms {
                        walk(&a.body, vmap, out);
                    }
                }
                IrStmt::SwitchInt { arms, default, .. } => {
                    for a in arms {
                        walk(&a.body, vmap, out);
                    }
                    walk(default, vmap, out);
                }
                _ => {}
            }
        }
    }
    walk(stmts, vmap, &mut out);
    out
}

/// Reseed declared runtime bounds for `v` (covering BOTH scalar integer `local_var` AND
/// container/slice `len_var`, which is runtime-capped at `[0, i32::MAX]` by `rt_h.rs`!).
pub(crate) fn reseed_var_type_bounds(
    oct: &mut ClosedOctagon,
    v: usize,
    locals: &[LocalDecl],
    vmap: &VarMap,
) {
    for (&lid, &idx) in &vmap.local_var {
        if idx == v {
            if let Ty::Scalar(s) = locals[lid.0 as usize].ty {
                if let Some((lo, hi)) = s.bounds() {
                    oct.add_range(v, lo, hi);
                }
            }
            return;
        }
    }
    for (&lid, &idx) in &vmap.len_var {
        if idx == v {
            let ty = locals[lid.0 as usize].ty;
            match ty {
                Ty::FixedArray { len, .. } => oct.add_range(v, len as i128, len as i128),
                Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_) => {
                    oct.add_range(v, 0, i32::MAX as i128);
                }
                _ => {
                    // Uniform `[0, u32::MAX]` length invariant for `Slice` / `SlabView` (`LLP 0018.000 §1.1`).
                    oct.add_range(v, 0, u32::MAX as i128);
                }
            }
            return;
        }
    }
}

pub(crate) fn assume_cond(oct: &mut ClosedOctagon, cond: &PureExpr, want_true: bool, vmap: &VarMap) {
    match cond {
        PureExpr::Bool(b, _) => {
            if *b != want_true {
                *oct = ClosedOctagon::bottom(oct.vars());
            }
        }
        PureExpr::Unary {
            op: laser_syntax::UnaryOp::Not,
            expr,
            ..
        } => assume_cond(oct, expr, !want_true, vmap),
        PureExpr::Binary { op, lhs, rhs, .. } => match (op, want_true) {
            (BinOp::And, true) => {
                assume_cond(oct, lhs, true, vmap);
                assume_cond(oct, rhs, true, vmap);
            }
            (BinOp::Or, false) => {
                assume_cond(oct, lhs, false, vmap);
                assume_cond(oct, rhs, false, vmap);
            }
            (BinOp::Le, true) | (BinOp::Gt, false) => assume_le(oct, lhs, rhs, 0, vmap),
            (BinOp::Lt, true) | (BinOp::Ge, false) => assume_le(oct, lhs, rhs, -1, vmap),
            (BinOp::Ge, true) | (BinOp::Lt, false) => assume_le(oct, rhs, lhs, 0, vmap),
            (BinOp::Gt, true) | (BinOp::Le, false) => assume_le(oct, rhs, lhs, -1, vmap),
            (BinOp::Eq, true) | (BinOp::Ne, false) => {
                assume_le(oct, lhs, rhs, 0, vmap);
                assume_le(oct, rhs, lhs, 0, vmap);
            }
            (BinOp::Ne, true) | (BinOp::Eq, false) => {
                let pair = if let (Some(v), Some((Some(c), Some(c2)))) =
                    (expr_as_var(lhs, vmap), eval_interval(rhs, oct, vmap))
                {
                    if c == c2 { Some((v, c)) } else { None }
                } else if let (Some(v), Some((Some(c), Some(c2)))) =
                    (expr_as_var(rhs, vmap), eval_interval(lhs, oct, vmap))
                {
                    if c == c2 { Some((v, c)) } else { None }
                } else {
                    None
                };
                if let Some((v, c)) = pair {
                    let (lo, hi) = oct.bounds(v);
                    if lo == Some(c) {
                        oct.add_lower(v, c + 1);
                    } else if hi == Some(c) {
                        oct.add_upper(v, c - 1);
                    }
                }
            }
            _ => {}
        },
        _ => {}
    }
}

/// Conjoin `lhs - rhs <= off` into `oct`.
pub(crate) fn assume_le(
    oct: &mut ClosedOctagon,
    lhs: &PureExpr,
    rhs: &PureExpr,
    off: i128,
    vmap: &VarMap,
) {
    match (eval_var_plus_const(lhs, vmap), eval_var_plus_const(rhs, vmap)) {
        (Some((lv, lc)), Some((rv, rc))) => {
            oct.add_diff(lv, rv, off + rc - lc);
        }
        (Some((lv, lc)), None) => {
            if let Some((_, Some(rhi))) = eval_interval(rhs, oct, vmap) {
                oct.add_upper(lv, rhi + off - lc);
            }
        }
        (None, Some((rv, rc))) => {
            if let Some((Some(llo), _)) = eval_interval(lhs, oct, vmap) {
                oct.add_lower(rv, llo - off - rc);
            }
        }
        (None, None) => {
            if let (Some((Some(llo), _)), Some((_, Some(rhi)))) =
                (eval_interval(lhs, oct, vmap), eval_interval(rhs, oct, vmap))
            {
                // Pure constant contradiction (e.g. `10 - 1000 <= -1` false when negating `10 <= 1000`!).
                if llo - rhi > off {
                    *oct = ClosedOctagon::bottom(oct.vars());
                    return;
                }
            }
            if let PureExpr::Binary {
                op: BinOp::Add,
                lhs: a,
                rhs: b,
                ..
            } = lhs
            {
                if let (Some(av), Some(bv)) = (expr_as_var(a, vmap), expr_as_var(b, vmap)) {
                    if let Some((_, Some(rhi))) = eval_interval(rhs, oct, vmap) {
                        oct.add_sum_upper(av, bv, rhi + off);
                    }
                }
            }
        }
    }
    if let Some((av, bv, is_wrap, is_signed)) = extract_var_diff(lhs, vmap) {
        // Soundness (`LLP 0018.000 §1.1`): unsigned `a -% b` does not wrap iff `b <= a`;
        // signed `a -% b` can wrap even when `b <= a` (e.g. `INT_MAX -% (-1)`), so never
        // promote signed `WrapSub` to mathematical subtraction here!
        if !is_wrap || (!is_signed && oct.diff_upper(bv, av).is_some_and(|d| d <= 0)) {
            if let Some((_, Some(rhi))) = eval_interval(rhs, oct, vmap) {
                oct.add_diff(av, bv, rhi + off);
            }
        }
    }
    if let Some((av, bv, is_wrap, is_signed)) = extract_var_diff(rhs, vmap) {
        if !is_wrap || (!is_signed && oct.diff_upper(bv, av).is_some_and(|d| d <= 0)) {
            if let Some((Some(llo), _)) = eval_interval(lhs, oct, vmap) {
                oct.add_diff(bv, av, off - llo);
            }
        }
    }
    // Also handle constant-minus-var (`(K -% x) >= c` or `(K -% x) < c`) when `x <= K` is known!
    // e.g. `if (rom_off <= 1024) && ((1024 -% rom_off) >= 4)` -> `rom_off <= 1020`!
    if let Some((k, xv, is_wrap, is_signed)) = extract_const_minus_var(lhs, vmap) {
        if !is_wrap || (!is_signed && oct.bounds(xv).1.is_some_and(|hi| hi <= k)) {
            if let Some((_, Some(rhi))) = eval_interval(rhs, oct, vmap) {
                // (k - xv) - rhi <= off  <==>  xv >= k - rhi - off
                oct.add_lower(xv, k - rhi - off);
            }
        }
    }
    if let Some((k, xv, is_wrap, is_signed)) = extract_const_minus_var(rhs, vmap) {
        if !is_wrap || (!is_signed && oct.bounds(xv).1.is_some_and(|hi| hi <= k)) {
            if let Some((Some(llo), _)) = eval_interval(lhs, oct, vmap) {
                // llo - (k - xv) <= off  <==>  xv <= k - llo + off
                oct.add_upper(xv, k - llo + off);
            }
        }
    }
}

fn extract_const_minus_var(expr: &PureExpr, vmap: &VarMap) -> Option<(i128, usize, bool, bool)> {
    if let PureExpr::Binary { op, lhs, rhs, ty, .. } = expr {
        if matches!(op, BinOp::Sub | BinOp::WrapSub) {
            if let (PureExpr::Int(k, _, _), Some(xv)) = (lhs.as_ref(), expr_as_var(rhs, vmap)) {
                let is_signed = matches!(ty, Ty::Scalar(s) if s.is_signed());
                return Some((*k, xv, *op == BinOp::WrapSub, is_signed));
            }
        }
    }
    None
}

fn extract_var_diff(expr: &PureExpr, vmap: &VarMap) -> Option<(usize, usize, bool, bool)> {
    if let PureExpr::Binary { op, lhs, rhs, ty, .. } = expr {
        if matches!(op, BinOp::Sub | BinOp::WrapSub) {
            if let (Some(av), Some(bv)) = (expr_as_var(lhs, vmap), expr_as_var(rhs, vmap)) {
                let is_signed = matches!(ty, Ty::Scalar(s) if s.is_signed());
                return Some((av, bv, *op == BinOp::WrapSub, is_signed));
            }
        }
    }
    None
}

pub(crate) fn assume_lt_expr(oct: &mut ClosedOctagon, lhs_v: usize, rhs: &PureExpr, vmap: &VarMap) {
    if let Some((rv, rc)) = eval_var_plus_const(rhs, vmap) {
        oct.add_diff(lhs_v, rv, rc - 1);
    } else if let Some((_, Some(rhi))) = eval_interval(rhs, oct, vmap) {
        oct.add_upper(lhs_v, rhi - 1);
    }
}

pub(crate) fn expr_as_var(expr: &PureExpr, vmap: &VarMap) -> Option<usize> {
    match expr {
        PureExpr::Local(lid, _, _) => vmap.local_var.get(lid).copied(),
        PureExpr::SliceLen { slice, .. } => vmap.len_var.get(slice).copied(),
        PureExpr::ContainerLen { container, .. } => vmap.len_var.get(container).copied(),
        PureExpr::ResultVal(_, _) => vmap.result_var,
        _ => None,
    }
}

pub(crate) fn eval_var_plus_const(expr: &PureExpr, vmap: &VarMap) -> Option<(usize, i128)> {
    if let Some(v) = expr_as_var(expr, vmap) {
        return Some((v, 0));
    }
    if let PureExpr::Binary { op, lhs, rhs, .. } = expr {
        match op {
            BinOp::Add => {
                if let (Some(v), PureExpr::Int(c, _, _)) = (expr_as_var(lhs, vmap), rhs.as_ref()) {
                    return Some((v, *c));
                }
                if let (PureExpr::Int(c, _, _), Some(v)) = (lhs.as_ref(), expr_as_var(rhs, vmap)) {
                    return Some((v, *c));
                }
            }
            BinOp::Sub => {
                if let (Some(v), PureExpr::Int(c, _, _)) = (expr_as_var(lhs, vmap), rhs.as_ref()) {
                    return Some((v, -*c));
                }
            }
            _ => {}
        }
    }
    None
}

pub(crate) fn eval_linear_form(expr: &PureExpr, vmap: &VarMap) -> Option<(Vec<(usize, i128)>, i128)> {
    match expr {
        PureExpr::Int(c, _, _) => Some((Vec::new(), *c)),
        _ if expr_as_var(expr, vmap).is_some() => Some((vec![(expr_as_var(expr, vmap)?, 1)], 0)),
        PureExpr::Binary {
            op: BinOp::Add,
            lhs,
            rhs,
            ..
        } => {
            let (mut lt, lc) = eval_linear_form(lhs, vmap)?;
            let (rt, rc) = eval_linear_form(rhs, vmap)?;
            lt.extend(rt);
            Some((lt, lc + rc))
        }
        PureExpr::Binary {
            op: BinOp::Sub,
            lhs,
            rhs,
            ..
        } => {
            let (mut lt, lc) = eval_linear_form(lhs, vmap)?;
            let (rt, rc) = eval_linear_form(rhs, vmap)?;
            for (v, c) in rt {
                lt.push((v, -c));
            }
            Some((lt, lc - rc))
        }
        _ => None,
    }
}

pub(crate) fn eval_interval(
    expr: &PureExpr,
    oct: &ClosedOctagon,
    vmap: &VarMap,
) -> Option<(Option<i128>, Option<i128>)> {
    match expr {
        PureExpr::Int(c, _, _) => Some((Some(*c), Some(*c))),
        PureExpr::Byte(b, _) => Some((Some(*b as i128), Some(*b as i128))),
        PureExpr::Local(lid, ty, _) => {
            if let Some(&v) = vmap.local_var.get(lid) {
                Some(oct.bounds(v))
            } else if let Ty::Scalar(s) = ty {
                s.bounds().map(|(lo, hi)| (Some(lo), Some(hi)))
            } else {
                None
            }
        }
        PureExpr::ResultVal(ty, _) => {
            if let Some(v) = vmap.result_var {
                Some(oct.bounds(v))
            } else if let Ty::Scalar(s) = ty {
                s.bounds().map(|(lo, hi)| (Some(lo), Some(hi)))
            } else {
                None
            }
        }
        PureExpr::SliceLen { slice, .. } => vmap.len_var.get(slice).map(|&v| oct.bounds(v)),
        PureExpr::ContainerLen { container, .. } => {
            vmap.len_var.get(container).map(|&v| oct.bounds(v))
        }
        PureExpr::Cast { to, .. } => to.bounds().map(|(lo, hi)| (Some(lo), Some(hi))),
        PureExpr::Binary { op, lhs, rhs, .. } => {
            let (Some((alo, ahi)), Some((blo, bhi))) =
                (eval_interval(lhs, oct, vmap), eval_interval(rhs, oct, vmap))
            else {
                return None;
            };
            match op {
                BinOp::Add => Some((
                    alo.zip(blo).and_then(|(a, b)| a.checked_add(b)),
                    ahi.zip(bhi).and_then(|(a, b)| a.checked_add(b)),
                )),
                BinOp::Sub => Some((
                    alo.zip(bhi).and_then(|(a, b)| a.checked_sub(b)),
                    ahi.zip(blo).and_then(|(a, b)| a.checked_sub(b)),
                )),
                _ => None,
            }
        }
        _ => None,
    }
}

pub(crate) fn line_starts(src: &str) -> Vec<u32> {
    let mut starts = vec![0u32];
    for (i, b) in src.bytes().enumerate() {
        if b == b'\n' {
            starts.push((i + 1) as u32);
        }
    }
    starts
}

pub(crate) fn offset_to_line(starts: &[u32], off: u32) -> u32 {
    match starts.binary_search(&off) {
        Ok(i) => (i + 1) as u32,
        Err(i) => i.max(1) as u32,
    }
}
