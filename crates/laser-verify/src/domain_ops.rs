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
    pub(crate) omitted_store_indices: BTreeSet<LocalId>,
    pub(crate) record_exits: usize,
    pub(crate) record_result: Option<RecordId>,
    pub(crate) record_calls: Vec<LocalId>,
    pub(crate) records: BTreeMap<LocalId, RecordProjection>,
    pub(crate) names: Vec<String>,
}

pub(crate) const MAX_PACK: usize = 32;

impl VarMap {
    pub(crate) fn build(f: &IrFunction) -> Self {
        Self::pack(f, |_, _| false)
    }

    pub(crate) fn pack(
        f: &IrFunction,
        has_result: impl Fn(FnId, &[(ParamMode, PureExpr)]) -> bool,
    ) -> Self {
        let mut local_var = BTreeMap::new();
        let mut len_var = BTreeMap::new();
        let mut names = Vec::new();
        let mut hot_ints = BTreeSet::new();
        let mut returns = Vec::new();
        let mut spare = SpareSlots::default();
        collect_bounds_indexed_locals(&f.body, &mut hot_ints, &mut spare, &mut |dst, callee, args| {
            // @ref LLP 0043.029.000#dependency-order — the serializer
            // decides availability for both trace packing and proof replay.
            if has_result(callee, args) {
                returns.push(dst);
            }
        });
        // @ref LLP 0043.002#revision — never spend a length slot on
        // an unread alias. Keep the descriptor and its lexical loan in IR.
        if !spare.aliases.is_empty() {
            let reads = f.proof_reads();
            spare.aliases.retain(|id| {
                let l = &f.locals[id.0 as usize];
                !l.is_mut
                    && !l.is_param
                    && !l.is_temp
                    && !reads.contains(id)
                    && matches!(
                        l.ty,
                        Ty::Slice {
                            writable: false,
                            ..
                        }
                    )
            });
        }
        // Lengths first, then operands of checks, then other named integers.
        for l in &f.locals {
            if names.len() >= MAX_PACK {
                break;
            }
            if spare.aliases.contains(&l.id) {
                continue;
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
                    | Ty::FixedRows { .. }
            ) {
                let idx = names.len();
                len_var.insert(l.id, idx);
                names.push(format!("{}.len", l.name));
            }
        }
        for l in &f.locals {
            if names.len() >= MAX_PACK {
                break;
            }
            if !l.field_snapshot && l.ty.is_int() && !l.is_temp && hot_ints.contains(&l.id) {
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
            if !l.field_snapshot && l.ty.is_int() && !l.is_temp && !local_var.contains_key(&l.id) {
                let idx = names.len();
                local_var.insert(l.id, idx);
                names.push(l.name.clone());
            }
        }
        let mut result_var = None;
        if (f.ret_ty.is_int() || f.returns_window()) && !f.ensures.is_empty() && names.len() < MAX_PACK {
            let idx = names.len();
            result_var = Some(idx);
            names.push(if f.returns_window() { "result.len" } else { "result" }.into());
        }
        // Use spare slots only. A helper must never evict a user local,
        // a length, or the function's own result from the bounded pack.
        // @ref LLP 0034.007#guarded-record-reads — field snapshots must
        // also leave the original call-result allocation undisturbed.
        let fields = f.locals.iter().filter(|l| l.field_snapshot).map(|l| l.id);
        // @ref LLP 0041#counted-loop-expressions — an implicit end local,
        // including the result of an ordinary call, gets only spare slots.
        // @ref LLP 0041#operand-order — a saved index must carry the
        // proof of its checked calculation across the following load.
        // Add compiler bindings last so user and result slots stay stable.
        let record_calls = returns.iter().copied().filter(|id|
            matches!(f.locals[id.0 as usize].ty, Ty::Record(_))).collect();
        for dst in returns.into_iter().chain(fields).chain(spare.ends) {
            if names.len() == MAX_PACK {
                break;
            }
            if !local_var.contains_key(&dst) && f.locals[dst.0 as usize].ty.is_int() {
                local_var.insert(dst, names.len());
                names.push(f.locals[dst.0 as usize].name.clone());
            }
        }
        // @ref LLP 0043.002#store-priority — within spare Let slots only,
        // prefer a saved destination over an unrelated intermediate.
        // Choose owners before any facts are assigned to these slots.
        let mut omitted_store_indices = BTreeSet::new();
        let mut replaceable = Vec::new();
        let mut promoted = Vec::new();
        for dst in spare.bindings {
            if names.len() == MAX_PACK && spare.stores.is_empty() {
                break;
            }
            let l = &f.locals[dst.0 as usize];
            if !l.is_temp || !l.ty.is_int() || local_var.contains_key(&dst) {
                continue;
            }
            if names.len() < MAX_PACK {
                if !spare.stores.is_empty() && !hot_ints.contains(&dst) {
                    replaceable.push(dst);
                }
                local_var.insert(dst, names.len());
                names.push(l.name.clone());
            } else if spare.stores.contains(&dst) && !promoted.contains(&dst) {
                if promoted.len() < replaceable.len() {
                    promoted.push(dst);
                } else {
                    omitted_store_indices.insert(dst);
                }
            }
        }
        // Use the last eligible slots in ascending order. A displaced
        // binding never re-enters selection, even on repeated definitions.
        let first = replaceable.len() - promoted.len();
        for (cold, dst) in replaceable[first..].iter().zip(promoted) {
            let slot = local_var.remove(cold).unwrap();
            names[slot] = f.locals[dst.0 as usize].name.clone();
            local_var.insert(dst, slot);
        }
        // @ref LLP 0043.012#fresh-facts — a shadowed arm and an outer
        // local can have different bounds at the same point in a loop.
        for (&id, &slot) in &local_var {
            let name = &f.locals[id.0 as usize].name;
            if local_var
                .keys()
                .any(|&other| other != id && f.locals[other.0 as usize].name == *name)
            {
                names[slot] = format!("{name}#{}", id.0);
            }
        }
        Self {
            local_var,
            len_var,
            result_var,
            index_vars,
            omitted_store_indices,
            record_calls,
            record_exits: 0,
            record_result: None,
            records: BTreeMap::new(),
            names,
        }
    }

    pub(crate) fn display_name<'a>(&'a self, local: &'a LocalDecl) -> &'a str {
        self.local_var
            .get(&local.id)
            .map_or(&local.name, |&v| self.names[v].as_str())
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

#[derive(Default)]
struct SpareSlots {
    aliases: BTreeSet<LocalId>,
    ends: Vec<LocalId>,
    bindings: Vec<LocalId>,
    stores: BTreeSet<LocalId>,
}

fn collect_bounds_indexed_locals(
    stmts: &[IrStmt],
    out: &mut BTreeSet<LocalId>,
    spare: &mut SpareSlots,
    call: &mut impl FnMut(LocalId, FnId, &[(ParamMode, PureExpr)]),
) {
    for s in stmts {
        match s {
            IrStmt::Let { dst, value, .. } => {
                spare.bindings.push(*dst);
                if matches!(
                    value,
                    PureExpr::Local(
                        _,
                        Ty::Slice {
                            writable: false,
                            ..
                        },
                        _
                    )
                ) {
                    spare.aliases.insert(*dst);
                }
            }
            IrStmt::Call { dst: Some(dst), callee, args, .. } => call(*dst, *callee, args),
            IrStmt::SliceStore { index, .. } => {
                if let PureExpr::Local(id, ..) = index {
                    spare.stores.insert(*id);
                }
                collect_expr_locals(index, out);
            }
            IrStmt::SliceLoad { index, .. }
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
                collect_bounds_indexed_locals(then_body, out, spare, call);
                collect_bounds_indexed_locals(else_body, out, spare, call);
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
                if let PureExpr::Local(id, _, _) = end {
                    spare.ends.push(*id);
                }
                collect_bounds_indexed_locals(body, out, spare, call);
            }
            IrStmt::While { cond, body, .. } => {
                if expr_mentions_len(cond) {
                    collect_expr_locals(cond, out);
                }
                collect_bounds_indexed_locals(body, out, spare, call);
            }
            IrStmt::WithLock { body, .. } => collect_bounds_indexed_locals(body, out, spare, call),
            IrStmt::Match { arms, .. } => {
                for a in arms {
                    collect_bounds_indexed_locals(&a.body, out, spare, call);
                }
            }
            IrStmt::SwitchInt { arms, default, .. } => {
                for a in arms {
                    collect_bounds_indexed_locals(&a.body, out, spare, call);
                }
                collect_bounds_indexed_locals(default, out, spare, call);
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
    visit_loop_writes(stmts, &mut |id| {
        if let Some(&v) = vmap.call_var(id).or_else(|| vmap.len_var.get(&id)) {
            if !out.contains(&v) {
                out.push(v);
            }
        }
    });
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
                Ty::FixedArray { len, .. } | Ty::FixedRows { len, .. } => {
                    oct.add_range(v, len as i128, len as i128)
                }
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
        PureExpr::ResultVal(Ty::Scalar(_), _) => vmap.result_var,
        PureExpr::FieldGet { .. } => vmap.field_slot(expr),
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
        PureExpr::ResultVal(Ty::Scalar(s), _) => {
            if let Some(v) = vmap.result_var {
                Some(oct.bounds(v))
            } else {
                s.bounds().map(|(lo, hi)| (Some(lo), Some(hi)))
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
