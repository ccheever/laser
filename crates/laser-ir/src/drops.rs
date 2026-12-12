//! Explicit `TypedIR` `IrStmt::DropLocal` insertion pass (`LLP 0014 §1.1`).
//!
//! Runs right after Tier-0 law checks inside `laser-ir` elaboration — NEVER ad-hoc in
//! `laser-emit-c` — so Pilot, ASan/UBSan, Sunfish normalized IR hashes, and future
//! lift-back / proof checkers observe the EXACT same RAII drop sites!
//!
//! Rules enforced (`LLP 0014 §1.1`):
//! 1. Inserts `IrStmt::DropLocal { local, span }` in reverse lexical declaration order
//!    at lexical block exit, before `return`/`fail`, and after `with` lock scopes exit.
//! 2. **Uniform-move rule (zero hidden drop flags):** if an `AffineRaii` local is moved on
//!    one branch of an `if`/`match` and left live on a sibling non-terminating branch, an
//!    explicit `DropLocal` is inserted at the end of the non-moving branch so both paths
//!    leave the local dead at the join point without any runtime boolean drop flag!
//! 3. **Strict compositional linearity:** `DropLocal` is ONLY inserted for `AffineRaii`
//!    types (resolved via `ty.ownership_in(&module.records)`). Containers holding
//!    `LinearProtocol` elements are `LinearProtocol` themselves and are NEVER auto-dropped!
//!
//! @ref LLP 0014#11-explicit-typedir-droplocal-compositional-linearity--self-contained-cancellation-consumers — DropLocal pass

use std::collections::BTreeSet;

use laser_syntax::{ParamMode, Span};

use crate::ir::*;
use crate::types::*;

/// Insert explicit `IrStmt::DropLocal` statements across all functions in `module`.
pub fn insert_explicit_drops(module: &mut IrModule) {
    let records = module.records.clone();
    for f in &mut module.functions {
        insert_drops_in_fn(f, &records);
    }
}

fn insert_drops_in_fn(f: &mut IrFunction, records: &[RecordDef]) {
    let mut live_affine: Vec<LocalId> = Vec::new();
    for &pid in &f.params {
        let l = &f.locals[pid.0 as usize];
        if l.mode == ParamMode::Move && l.ty.ownership_in(records) == OwnershipKind::AffineRaii {
            live_affine.push(pid);
        }
    }
    let fn_end = Span::new(f.span.end, f.span.end);
    let body = std::mem::take(&mut f.body);
    let mut out = rewrite_block(body, &mut f.locals, records, &mut live_affine, &[]);
    if !block_terminates(&out) {
        for lid in live_affine.into_iter().rev() {
            out.push(IrStmt::DropLocal {
                local: lid,
                span: fn_end,
            });
        }
    }
    f.body = out;
}

/// Rewrite a lexical block, tracking affine RAII locals introduced in this block (`local_scope`)
/// alongside outer live affine locals (`live`). On `return`/`fail`, emit `DropLocal` for ALL
/// currently live affine locals (excluding a local being returned by value!). On `break`/`continue`,
/// emit `DropLocal` for all affine locals declared inside the enclosing loop scope.
fn rewrite_block(
    stmts: Vec<IrStmt>,
    locals: &mut Vec<LocalDecl>,
    records: &[RecordDef],
    live: &mut Vec<LocalId>,
    loop_scope_depth: &[usize],
) -> Vec<IrStmt> {
    let entry_len = live.len();
    let mut out = Vec::with_capacity(stmts.len() + 4);

    for stmt in stmts {
        match stmt {
            IrStmt::ArenaNew {
                dst,
                elem,
                budget_bytes,
                span,
            } => {
                let is_aff = locals[dst.0 as usize].ty.ownership_in(records) == OwnershipKind::AffineRaii;
                out.push(IrStmt::ArenaNew {
                    dst,
                    elem,
                    budget_bytes,
                    span,
                });
                if is_aff && !live.contains(&dst) {
                    live.push(dst);
                }
            }
            IrStmt::PoolNew {
                dst,
                elem,
                cap,
                span,
            } => {
                let is_aff = locals[dst.0 as usize].ty.ownership_in(records) == OwnershipKind::AffineRaii;
                out.push(IrStmt::PoolNew {
                    dst,
                    elem,
                    cap,
                    span,
                });
                if is_aff && !live.contains(&dst) {
                    live.push(dst);
                }
            }
            IrStmt::Let { dst, value, span } => {
                let is_aff = locals[dst.0 as usize].ty.ownership_in(records) == OwnershipKind::AffineRaii;
                out.push(IrStmt::Let { dst, value, span });
                if is_aff && !live.contains(&dst) {
                    live.push(dst);
                }
            }
            IrStmt::Call {
                dst,
                callee,
                args,
                is_try,
                requires_unchecked,
                span,
                ..
            } => {
                consume_moved_args(&args, live);
                // Populate explicit `on_err_drops` in reverse lexical order for ALL currently-live
                // AffineRaii locals so propagating errors/traps drop strictly initialized locals
                // in BOTH Pilot and C11 (zero ad-hoc C-emitter cleanup!).
                let on_err_drops: Vec<LocalId> = live.iter().rev().copied().collect();
                out.push(IrStmt::Call {
                    dst,
                    callee,
                    args,
                    is_try,
                    on_err_drops,
                    requires_unchecked,
                    site_id: 0,
                    span,
                });
                if let Some(d) = dst {
                    if locals[d.0 as usize].ty.ownership_in(records) == OwnershipKind::AffineRaii
                        && !live.contains(&d)
                    {
                        live.push(d);
                    }
                }
            }
            IrStmt::BuiltinCall {
                dst,
                name,
                args,
                requires_unchecked,
                span,
                ..
            } => {
                consume_moved_args(&args, live);
                let on_err_drops: Vec<LocalId> = live.iter().rev().copied().collect();
                out.push(IrStmt::BuiltinCall {
                    dst,
                    name,
                    args,
                    on_err_drops,
                    requires_unchecked,
                    site_id: 0,
                    span,
                });
                if let Some(d) = dst {
                    if locals[d.0 as usize].ty.ownership_in(records) == OwnershipKind::AffineRaii
                        && !live.contains(&d)
                    {
                        live.push(d);
                    }
                }
            }
            IrStmt::If {
                cond,
                then_body,
                else_body,
                span,
            } => {
                let mut live_then = live.clone();
                let mut live_else = live.clone();
                let mut new_then =
                    rewrite_block(then_body, locals, records, &mut live_then, loop_scope_depth);
                let mut new_else =
                    rewrite_block(else_body, locals, records, &mut live_else, loop_scope_depth);

                let then_term = block_terminates(&new_then);
                let else_term = block_terminates(&new_else);
                match (then_term, else_term) {
                    (true, true) => {
                        live.clear();
                    }
                    (true, false) => {
                        *live = live_else;
                    }
                    (false, true) => {
                        *live = live_then;
                    }
                    (false, false) => {
                        // Uniform-move rule (zero drop flags!): any outer affine local moved on
                        // one branch must be explicitly dropped at the end of the sibling branch!
                        let set_then: BTreeSet<LocalId> = live_then.iter().copied().collect();
                        let set_else: BTreeSet<LocalId> = live_else.iter().copied().collect();
                        for &lid in live_then.iter().rev() {
                            if !set_else.contains(&lid) {
                                new_then.push(IrStmt::DropLocal { local: lid, span });
                            }
                        }
                        for &lid in live_else.iter().rev() {
                            if !set_then.contains(&lid) {
                                new_else.push(IrStmt::DropLocal { local: lid, span });
                            }
                        }
                        live.retain(|id| set_then.contains(id) && set_else.contains(id));
                    }
                }
                out.push(IrStmt::If {
                    cond,
                    then_body: new_then,
                    else_body: new_else,
                    span,
                });
            }
            IrStmt::Match {
                scrutinee,
                sum,
                arms,
                span,
            } => {
                let mut new_arms = Vec::with_capacity(arms.len());
                let mut arm_lives: Vec<(usize, Vec<LocalId>)> = Vec::new();
                for arm in arms {
                    let mut al = live.clone();
                    for &bid in &arm.bindings {
                        if locals[bid.0 as usize].ty.ownership_in(records) == OwnershipKind::AffineRaii {
                            al.push(bid);
                        }
                    }
                    let nb = rewrite_block(arm.body, locals, records, &mut al, loop_scope_depth);
                    let idx = new_arms.len();
                    if !block_terminates(&nb) {
                        arm_lives.push((idx, al));
                    }
                    new_arms.push(IrMatchArm {
                        variant: arm.variant,
                        bindings: arm.bindings,
                        body: nb,
                        span: arm.span,
                    });
                }
                if arm_lives.is_empty() {
                    live.clear();
                } else {
                    let mut common: BTreeSet<LocalId> =
                        arm_lives[0].1.iter().copied().collect();
                    for (_, al) in &arm_lives[1..] {
                        let s: BTreeSet<LocalId> = al.iter().copied().collect();
                        common = common.intersection(&s).copied().collect();
                    }
                    for (arm_idx, al) in &arm_lives {
                        for &lid in al.iter().rev() {
                            if !common.contains(&lid) {
                                new_arms[*arm_idx].body.push(IrStmt::DropLocal {
                                    local: lid,
                                    span,
                                });
                            }
                        }
                    }
                    live.retain(|id| common.contains(id));
                }
                out.push(IrStmt::Match {
                    scrutinee,
                    sum,
                    arms: new_arms,
                    span,
                });
            }
            IrStmt::SwitchInt {
                scrutinee,
                arms,
                default,
                span,
            } => {
                let mut new_arms = Vec::with_capacity(arms.len());
                let mut branch_lives: Vec<(Option<usize>, Vec<LocalId>)> = Vec::new();
                for arm in arms {
                    let mut al = live.clone();
                    let nb = rewrite_block(arm.body, locals, records, &mut al, loop_scope_depth);
                    let idx = new_arms.len();
                    if !block_terminates(&nb) {
                        branch_lives.push((Some(idx), al));
                    }
                    new_arms.push(IrIntArm {
                        values: arm.values,
                        body: nb,
                        span: arm.span,
                    });
                }
                let mut dl = live.clone();
                let mut new_def = rewrite_block(default, locals, records, &mut dl, loop_scope_depth);
                if !block_terminates(&new_def) {
                    branch_lives.push((None, dl));
                }
                if branch_lives.is_empty() {
                    live.clear();
                } else {
                    let mut common: BTreeSet<LocalId> =
                        branch_lives[0].1.iter().copied().collect();
                    for (_, bl) in &branch_lives[1..] {
                        let s: BTreeSet<LocalId> = bl.iter().copied().collect();
                        common = common.intersection(&s).copied().collect();
                    }
                    for (opt_idx, bl) in &branch_lives {
                        for &lid in bl.iter().rev() {
                            if !common.contains(&lid) {
                                if let Some(idx) = opt_idx {
                                    new_arms[*idx].body.push(IrStmt::DropLocal {
                                        local: lid,
                                        span,
                                    });
                                } else {
                                    new_def.push(IrStmt::DropLocal { local: lid, span });
                                }
                            }
                        }
                    }
                    live.retain(|id| common.contains(id));
                }
                out.push(IrStmt::SwitchInt {
                    scrutinee,
                    arms: new_arms,
                    default: new_def,
                    span,
                });
            }
            IrStmt::ForCounted {
                iv,
                start,
                end,
                invariants,
                body,
                span,
            } => {
                let mut depths = loop_scope_depth.to_vec();
                depths.push(live.len());
                let mut body_live = live.clone();
                let new_body = rewrite_block(body, locals, records, &mut body_live, &depths);
                out.push(IrStmt::ForCounted {
                    iv,
                    start,
                    end,
                    invariants,
                    body: new_body,
                    span,
                });
            }
            IrStmt::While {
                cond,
                invariants,
                decreases,
                body,
                span,
            } => {
                let mut depths = loop_scope_depth.to_vec();
                depths.push(live.len());
                let mut body_live = live.clone();
                let new_body = rewrite_block(body, locals, records, &mut body_live, &depths);
                out.push(IrStmt::While {
                    cond,
                    invariants,
                    decreases,
                    body: new_body,
                    span,
                });
            }
            IrStmt::WithLock {
                root,
                mutable,
                binding,
                init_call,
                out_dst,
                body,
                span,
            } => {
                // `WithLock` drops inner affine locals at block exit; outer affine locals live
                // until AFTER the `WithLock` exits (Law 1 lock release precedes outer drops!).
                let new_body = rewrite_block(body, locals, records, live, loop_scope_depth);
                out.push(IrStmt::WithLock {
                    root,
                    mutable,
                    binding,
                    init_call,
                    out_dst,
                    body: new_body,
                    span,
                });
            }
            IrStmt::Return { value, span } => {
                // Evaluate return expression BEFORE dropping affine locals whenever it references
                // a live container (e.g. `return insts.len | (needs_types << 31)` -> `let __ret = ...;
                // DropLocal(insts); return __ret;`)!
                let returned_local = match &value {
                    Some(PureExpr::Local(lid, _, _)) => Some(*lid),
                    _ => None,
                };
                let final_value = match value {
                    Some(val_expr)
                        if returned_local.is_none()
                            && !live.is_empty()
                            && expr_mentions_any(&val_expr, live) =>
                    {
                        let rty = val_expr.ty();
                        let tmp_id = LocalId(locals.len() as u32);
                        locals.push(LocalDecl {
                            id: tmp_id,
                            name: format!("__ret{}", tmp_id.0),
                            ty: rty,
                            is_mut: false,
                            is_param: false,
                            is_project: false,
                            mode: ParamMode::In,
                            span,
                        });
                        out.push(IrStmt::Let {
                            dst: tmp_id,
                            value: val_expr,
                            span,
                        });
                        Some(PureExpr::Local(tmp_id, rty, span))
                    }
                    other => other,
                };
                for lid in live.drain(..).rev() {
                    if Some(lid) != returned_local {
                        out.push(IrStmt::DropLocal { local: lid, span });
                    }
                }
                out.push(IrStmt::Return {
                    value: final_value,
                    span,
                });
                break;
            }
            IrStmt::Fail { value, span } => {
                for lid in live.drain(..).rev() {
                    out.push(IrStmt::DropLocal { local: lid, span });
                }
                out.push(IrStmt::Fail { value, span });
                break;
            }
            IrStmt::Tailcall {
                callee_name,
                callee_id,
                args,
                span,
            } => {
                consume_moved_args(&args, live);
                live.clear();
                out.push(IrStmt::Tailcall {
                    callee_name,
                    callee_id,
                    args,
                    span,
                });
                break;
            }
            IrStmt::Break(span) => {
                if let Some(&depth) = loop_scope_depth.last() {
                    while live.len() > depth {
                        if let Some(lid) = live.pop() {
                            out.push(IrStmt::DropLocal { local: lid, span });
                        }
                    }
                }
                out.push(IrStmt::Break(span));
                break;
            }
            IrStmt::Continue(span) => {
                if let Some(&depth) = loop_scope_depth.last() {
                    while live.len() > depth {
                        if let Some(lid) = live.pop() {
                            out.push(IrStmt::DropLocal { local: lid, span });
                        }
                    }
                }
                out.push(IrStmt::Continue(span));
                break;
            }
            other => out.push(other),
        }
    }

    // Drop any affine locals introduced inside this lexical block (if control falls through).
    if !block_terminates(&out) {
        let drop_span = out.last().map(stmt_span).unwrap_or(Span::new(0, 0));
        while live.len() > entry_len {
            if let Some(lid) = live.pop() {
                out.push(IrStmt::DropLocal {
                    local: lid,
                    span: drop_span,
                });
            }
        }
    }
    out
}

fn expr_mentions_any(expr: &PureExpr, live: &[LocalId]) -> bool {
    match expr {
        PureExpr::Local(lid, _, _)
        | PureExpr::SliceLen { slice: lid, .. }
        | PureExpr::ContainerLen { container: lid, .. } => live.contains(lid),
        PureExpr::FieldGet { base, .. } => expr_mentions_any(base, live),
        PureExpr::Unary { expr, .. } | PureExpr::Cast { expr, .. } => expr_mentions_any(expr, live),
        PureExpr::Binary { lhs, rhs, .. } => {
            expr_mentions_any(lhs, live) || expr_mentions_any(rhs, live)
        }
        PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
            fields.iter().any(|f| expr_mentions_any(f, live))
        }
        PureExpr::ErrorWrap { inner, .. } => expr_mentions_any(inner, live),
        _ => false,
    }
}

fn consume_moved_args(args: &[(ParamMode, PureExpr)], live: &mut Vec<LocalId>) {
    for (mode, expr) in args {
        if *mode == ParamMode::Move {
            if let PureExpr::Local(lid, _, _) = expr {
                live.retain(|id| id != lid);
            }
        }
    }
}

fn block_terminates(stmts: &[IrStmt]) -> bool {
    stmts.last().is_some_and(|s| {
        matches!(
            s,
            IrStmt::Return { .. }
                | IrStmt::Fail { .. }
                | IrStmt::Tailcall { .. }
                | IrStmt::Break(_)
                | IrStmt::Continue(_)
        )
    })
}

fn stmt_span(s: &IrStmt) -> Span {
    match s {
        IrStmt::Let { span, .. }
        | IrStmt::Assign { span, .. }
        | IrStmt::FieldAssign { span, .. }
        | IrStmt::SliceLoad { span, .. }
        | IrStmt::SliceStore { span, .. }
        | IrStmt::SliceEqAt { span, .. }
        | IrStmt::SliceTail { span, .. }
        | IrStmt::SliceTake { span, .. }
        | IrStmt::FixedAsSlice { span, .. }
        | IrStmt::SliceReadLe { span, .. }
        | IrStmt::V128LoadU { span, .. }
        | IrStmt::V128Or { span, .. }
        | IrStmt::V128AllAscii { span, .. }
        | IrStmt::ArenaNew { span, .. }
        | IrStmt::ArenaPush { span, .. }
        | IrStmt::ArenaClear { span, .. }
        | IrStmt::ArenaFill { span, .. }
        | IrStmt::ArenaGet { span, .. }
        | IrStmt::ArenaSet { span, .. }
        | IrStmt::PoolNew { span, .. }
        | IrStmt::PoolInsert { span, .. }
        | IrStmt::PoolGet { span, .. }
        | IrStmt::PoolUpdate { span, .. }
        | IrStmt::PoolRemove { span, .. }
        | IrStmt::PoolIsLive { span, .. }
        | IrStmt::CageLoad { span, .. }
        | IrStmt::CageStoreBarrier { span, .. }
        | IrStmt::Call { span, .. }
        | IrStmt::BuiltinCall { span, .. }
        | IrStmt::If { span, .. }
        | IrStmt::ForCounted { span, .. }
        | IrStmt::While { span, .. }
        | IrStmt::WithLock { span, .. }
        | IrStmt::Match { span, .. }
        | IrStmt::SwitchInt { span, .. }
        | IrStmt::Return { span, .. }
        | IrStmt::Give { span, .. }
        | IrStmt::Fail { span, .. }
        | IrStmt::Tailcall { span, .. }
        | IrStmt::DropLocal { span, .. }
        | IrStmt::Break(span)
        | IrStmt::Continue(span) => *span,
    }
}
