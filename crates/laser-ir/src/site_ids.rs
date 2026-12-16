//! Module-unique intrinsic `SiteId` assignment on `TypedIR` (`LLP 0019.000 §1.1 Stage 5.0a`).
//!
//! Assigns a unique, deterministic `u32` `site_id` once across an entire `IrModule` right after
//! `insert_explicit_drops` so `witness.rs` (serializer) and `lean_mask.rs` (fail-closed mask
//! applicator) NEVER rely on fragile parallel positional recounting AND callee/caller trap sites
//! are strictly disjoint (`Fable Pass 1 #3 & Pass 2 #1`).
//!
//! @ref LLP 0019.000#11-step-50--oracle-indexed-big-step-soundness-over-checkir--co-evolved-checkerproducer — intrinsic SiteIds

use laser_syntax::{BinOp, UnaryOp};

use crate::ir::*;
use crate::types::{ScalarTy, Ty};

/// Assign deterministic module-unique `site_id`s to every trap-capable `IrStmt` and `PureExpr`
/// across all functions in `module`. Returns the total number of assigned sites (`0..total`).
pub fn assign_site_ids(module: &mut IrModule) -> u32 {
    let mut next_site = 0u32;
    for f in &mut module.functions {
        assign_stmts(&mut f.body, &mut next_site);
    }
    next_site
}

/// Collect the exact sorted set of all intrinsic `site_id`s present in `module`.
pub fn collect_module_site_ids(module: &IrModule) -> Vec<u32> {
    let mut out = Vec::new();
    for f in &module.functions {
        collect_stmts(&f.body, &mut out);
    }
    out
}

/// Intrinsic sites attributed to one selected function, in IR order.
pub fn function_site_ids(f: &IrFunction) -> Vec<u32> {
    let mut out = Vec::new();
    collect_stmts(&f.body, &mut out);
    out
}

fn assign_expr(e: &mut PureExpr, next_site: &mut u32) {
    match e {
        PureExpr::Cast { expr, .. } => assign_expr(expr, next_site),
        PureExpr::Unary {
            op,
            expr,
            ty,
            site_id,
            ..
        } => {
            assign_expr(expr, next_site);
            if *op == UnaryOp::Neg && matches!(ty, Ty::Scalar(ScalarTy::I32 | ScalarTy::I64)) {
                *site_id = *next_site;
                *next_site += 1;
            }
        }
        PureExpr::Binary {
            op,
            lhs,
            rhs,
            ty,
            site_id,
            ..
        } => {
            assign_expr(lhs, next_site);
            assign_expr(rhs, next_site);
            if matches!(
                op,
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem
            ) && ty.is_int()
            {
                *site_id = *next_site;
                *next_site += 1;
            }
        }
        PureExpr::FieldGet { base, .. } => assign_expr(base, next_site),
        PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
            for fe in fields {
                assign_expr(fe, next_site);
            }
        }
        PureExpr::WhenIs {
            scrutinee, body, ..
        } => {
            assign_expr(scrutinee, next_site);
            assign_expr(body, next_site);
        }
        PureExpr::Forall { guard, body, .. } => {
            assign_expr(guard, next_site);
            assign_expr(body, next_site);
        }
        PureExpr::ErrorWrap { inner, .. } => assign_expr(inner, next_site),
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

fn assign_stmts(stmts: &mut [IrStmt], next_site: &mut u32) {
    for s in stmts {
        match s {
            IrStmt::Let { value, .. }
            | IrStmt::Assign { value, .. }
            | IrStmt::FieldAssign { value, .. }
            | IrStmt::Give { value, .. }
            | IrStmt::Fail { value, .. }
            | IrStmt::ArenaPush { value, .. }
            | IrStmt::PoolInsert { value, .. } => assign_expr(value, next_site),
            IrStmt::ArenaPop { .. } | IrStmt::ArenaClear { .. } => {}
            IrStmt::ArenaFill { count, value, .. } => {
                assign_expr(count, next_site);
                assign_expr(value, next_site);
            }
            IrStmt::Return { value, .. } => {
                if let Some(v) = value {
                    assign_expr(v, next_site);
                }
            }
            IrStmt::SliceLoad { index, site_id, .. }
            | IrStmt::SliceEqAt { index, site_id, .. }
            | IrStmt::SliceReadLe { index, site_id, .. }
            | IrStmt::V128LoadU { index, site_id, .. }
            | IrStmt::ArenaGet { index, site_id, .. } => {
                *site_id = *next_site;
                *next_site += 1;
                assign_expr(index, next_site);
            }
            IrStmt::SliceStore {
                index,
                value,
                site_id,
                ..
            }
            | IrStmt::ArenaSet {
                index,
                value,
                site_id,
                ..
            } => {
                *site_id = *next_site;
                *next_site += 1;
                assign_expr(index, next_site);
                assign_expr(value, next_site);
            }
            IrStmt::SliceTail { off, site_id, .. } => {
                *site_id = *next_site;
                *next_site += 1;
                assign_expr(off, next_site);
            }
            IrStmt::SliceTake { len, site_id, .. } => {
                *site_id = *next_site;
                *next_site += 1;
                assign_expr(len, next_site);
            }
            IrStmt::CageLoad { offset, site_id, .. } => {
                *site_id = *next_site;
                *next_site += 1;
                assign_expr(offset, next_site);
            }
            IrStmt::CageStoreBarrier {
                offset,
                value,
                site_id,
                ..
            } => {
                *site_id = *next_site;
                *next_site += 1;
                assign_expr(offset, next_site);
                assign_expr(value, next_site);
            }
            IrStmt::Call { args, site_id, .. } => {
                *site_id = *next_site;
                *next_site += 1;
                for (_, a) in args {
                    assign_expr(a, next_site);
                }
            }
            IrStmt::BuiltinCall { args, site_id, .. } => {
                // Only assign a site_id if `BuiltinCall` has nested expr traps; imported callees
                // with `requires:` are conservatively left `requires_unchecked = false` in `lean_mask.rs`
                // and do not add phantom sites to the primary site denominator!
                *site_id = u32::MAX;
                for (_, a) in args {
                    assign_expr(a, next_site);
                }
            }
            IrStmt::Tailcall { args, .. } => {
                for (_, a) in args {
                    assign_expr(a, next_site);
                }
            }
            IrStmt::V128Or { lhs, rhs, .. } => {
                assign_expr(lhs, next_site);
                assign_expr(rhs, next_site);
            }
            IrStmt::V128AllAscii { val, .. } => assign_expr(val, next_site),
            IrStmt::ArenaNew { budget_bytes, .. } => assign_expr(budget_bytes, next_site),
            IrStmt::PoolNew { cap, .. } => assign_expr(cap, next_site),
            IrStmt::PoolGet { handle, .. }
            | IrStmt::PoolRemove { handle, .. }
            | IrStmt::PoolIsLive { handle, .. } => assign_expr(handle, next_site),
            IrStmt::PoolUpdate { handle, value, .. } => {
                assign_expr(handle, next_site);
                assign_expr(value, next_site);
            }
            IrStmt::If {
                cond,
                then_body,
                else_body,
                ..
            } => {
                assign_expr(cond, next_site);
                assign_stmts(then_body, next_site);
                assign_stmts(else_body, next_site);
            }
            IrStmt::ForCounted {
                start, end, body, ..
            } => {
                assign_expr(start, next_site);
                assign_expr(end, next_site);
                assign_stmts(body, next_site);
            }
            IrStmt::While { cond, body, .. } => {
                assign_expr(cond, next_site);
                assign_stmts(body, next_site);
            }
            IrStmt::WithLock {
                init_call, body, ..
            } => {
                if let Some(ic) = init_call {
                    assign_stmts(std::slice::from_mut(ic.as_mut()), next_site);
                }
                assign_stmts(body, next_site);
            }
            IrStmt::Match {
                scrutinee, arms, ..
            } => {
                assign_expr(scrutinee, next_site);
                for arm in arms {
                    assign_stmts(&mut arm.body, next_site);
                }
            }
            IrStmt::SwitchInt {
                scrutinee,
                arms,
                default,
                ..
            } => {
                assign_expr(scrutinee, next_site);
                for arm in arms {
                    assign_stmts(&mut arm.body, next_site);
                }
                assign_stmts(default, next_site);
            }
            IrStmt::ArenaAsSlice { .. }
            | IrStmt::FixedAsSlice { .. }
            | IrStmt::DropLocal { .. }
            | IrStmt::Break(_)
            | IrStmt::Continue(_) => {}
        }
    }
}

fn collect_expr(e: &PureExpr, out: &mut Vec<u32>) {
    match e {
        PureExpr::Cast { expr, .. } => collect_expr(expr, out),
        PureExpr::Unary {
            op,
            expr,
            ty,
            site_id,
            ..
        } => {
            collect_expr(expr, out);
            if *op == UnaryOp::Neg && matches!(ty, Ty::Scalar(ScalarTy::I32 | ScalarTy::I64)) {
                out.push(*site_id);
            }
        }
        PureExpr::Binary {
            op,
            lhs,
            rhs,
            ty,
            site_id,
            ..
        } => {
            collect_expr(lhs, out);
            collect_expr(rhs, out);
            if matches!(
                op,
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem
            ) && ty.is_int()
            {
                out.push(*site_id);
            }
        }
        PureExpr::FieldGet { base, .. } => collect_expr(base, out),
        PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
            for fe in fields {
                collect_expr(fe, out);
            }
        }
        PureExpr::WhenIs {
            scrutinee, body, ..
        } => {
            collect_expr(scrutinee, out);
            collect_expr(body, out);
        }
        PureExpr::Forall { guard, body, .. } => {
            collect_expr(guard, out);
            collect_expr(body, out);
        }
        PureExpr::ErrorWrap { inner, .. } => collect_expr(inner, out),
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

fn collect_stmts(stmts: &[IrStmt], out: &mut Vec<u32>) {
    for s in stmts {
        match s {
            IrStmt::Let { value, .. }
            | IrStmt::Assign { value, .. }
            | IrStmt::FieldAssign { value, .. }
            | IrStmt::Give { value, .. }
            | IrStmt::Fail { value, .. }
            | IrStmt::ArenaPush { value, .. }
            | IrStmt::PoolInsert { value, .. } => collect_expr(value, out),
            IrStmt::ArenaPop { .. } | IrStmt::ArenaClear { .. } => {}
            IrStmt::ArenaFill { count, value, .. } => {
                collect_expr(count, out);
                collect_expr(value, out);
            }
            IrStmt::Return { value, .. } => {
                if let Some(v) = value {
                    collect_expr(v, out);
                }
            }
            IrStmt::SliceLoad { index, site_id, .. }
            | IrStmt::SliceEqAt { index, site_id, .. }
            | IrStmt::SliceReadLe { index, site_id, .. }
            | IrStmt::V128LoadU { index, site_id, .. }
            | IrStmt::ArenaGet { index, site_id, .. } => {
                out.push(*site_id);
                collect_expr(index, out);
            }
            IrStmt::SliceStore {
                index,
                value,
                site_id,
                ..
            }
            | IrStmt::ArenaSet {
                index,
                value,
                site_id,
                ..
            } => {
                out.push(*site_id);
                collect_expr(index, out);
                collect_expr(value, out);
            }
            IrStmt::SliceTail { off, site_id, .. } => {
                out.push(*site_id);
                collect_expr(off, out);
            }
            IrStmt::SliceTake { len, site_id, .. } => {
                out.push(*site_id);
                collect_expr(len, out);
            }
            IrStmt::CageLoad { offset, site_id, .. } => {
                out.push(*site_id);
                collect_expr(offset, out);
            }
            IrStmt::CageStoreBarrier {
                offset,
                value,
                site_id,
                ..
            } => {
                out.push(*site_id);
                collect_expr(offset, out);
                collect_expr(value, out);
            }
            IrStmt::Call { args, site_id, .. } => {
                out.push(*site_id);
                for (_, a) in args {
                    collect_expr(a, out);
                }
            }
            IrStmt::BuiltinCall { args, .. } => {
                for (_, a) in args {
                    collect_expr(a, out);
                }
            }
            IrStmt::Tailcall { args, .. } => {
                for (_, a) in args {
                    collect_expr(a, out);
                }
            }
            IrStmt::V128Or { lhs, rhs, .. } => {
                collect_expr(lhs, out);
                collect_expr(rhs, out);
            }
            IrStmt::V128AllAscii { val, .. } => collect_expr(val, out),
            IrStmt::ArenaNew { budget_bytes, .. } => collect_expr(budget_bytes, out),
            IrStmt::PoolNew { cap, .. } => collect_expr(cap, out),
            IrStmt::PoolGet { handle, .. }
            | IrStmt::PoolRemove { handle, .. }
            | IrStmt::PoolIsLive { handle, .. } => collect_expr(handle, out),
            IrStmt::PoolUpdate { handle, value, .. } => {
                collect_expr(handle, out);
                collect_expr(value, out);
            }
            IrStmt::If {
                cond,
                then_body,
                else_body,
                ..
            } => {
                collect_expr(cond, out);
                collect_stmts(then_body, out);
                collect_stmts(else_body, out);
            }
            IrStmt::ForCounted {
                start, end, body, ..
            } => {
                collect_expr(start, out);
                collect_expr(end, out);
                collect_stmts(body, out);
            }
            IrStmt::While { cond, body, .. } => {
                collect_expr(cond, out);
                collect_stmts(body, out);
            }
            IrStmt::WithLock {
                init_call, body, ..
            } => {
                if let Some(ic) = init_call {
                    collect_stmts(std::slice::from_ref(ic.as_ref()), out);
                }
                collect_stmts(body, out);
            }
            IrStmt::Match {
                scrutinee, arms, ..
            } => {
                collect_expr(scrutinee, out);
                for arm in arms {
                    collect_stmts(&arm.body, out);
                }
            }
            IrStmt::SwitchInt {
                scrutinee,
                arms,
                default,
                ..
            } => {
                collect_expr(scrutinee, out);
                for arm in arms {
                    collect_stmts(&arm.body, out);
                }
                collect_stmts(default, out);
            }
            IrStmt::ArenaAsSlice { .. }
            | IrStmt::FixedAsSlice { .. }
            | IrStmt::DropLocal { .. }
            | IrStmt::Break(_)
            | IrStmt::Continue(_) => {}
        }
    }
}
