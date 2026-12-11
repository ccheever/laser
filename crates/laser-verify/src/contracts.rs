//! Step 4.0 Contract Substitution, Exhaustive Post-Verify IR Trap Audit, and Clause Verdict Helpers
//! (`LLP 0018.000 §1.1`).
//!
//! Split out of `verify_t1.rs` to stay cleanly under the 1,500-LOC file cap.
//!
//! @ref LLP 0018.000#11-step-40--closing-both-verifier-bug-classes--compiler-seams-structurally — exhaustive trap audit & contracts

use laser_ir::*;
use laser_syntax::{BinOp, UnaryOp};

/// Explicit per-clause verification verdict (`LLP 0018.000 §1.1` — never silently mark unproved
/// or unsupported clauses as `PROVED`!).
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ClauseVerdict {
    Proved,
    Unproved,
    Unsupported,
}

/// Substitute callee parameter `LocalId`s (`callee_params[i]`) inside a contract expression `expr`
/// with the caller's actual argument expressions `actual_args[i]`. Returns `None` if an expression
/// form cannot be safely substituted (e.g. `SliceLen` on a non-local expression without a binding).
pub(crate) fn subst_contract_args(
    expr: &PureExpr,
    callee_params: &[LocalId],
    actual_args: &[(laser_syntax::ParamMode, PureExpr)],
) -> Option<PureExpr> {
    let find_param = |lid: LocalId| -> Option<&PureExpr> {
        callee_params
            .iter()
            .position(|&p| p == lid)
            .and_then(|idx| actual_args.get(idx))
            .map(|(_, a)| a)
    };
    match expr {
        PureExpr::Int(n, t, s) => Some(PureExpr::Int(*n, *t, *s)),
        PureExpr::Float(v, t, s) => Some(PureExpr::Float(*v, *t, *s)),
        PureExpr::Bool(b, s) => Some(PureExpr::Bool(*b, *s)),
        PureExpr::Byte(b, s) => Some(PureExpr::Byte(*b, *s)),
        PureExpr::ByteStr(bs, s) => Some(PureExpr::ByteStr(bs.clone(), *s)),
        PureExpr::RomRef {
            defining_mod,
            name,
            len,
            is_extern,
            span,
        } => Some(PureExpr::RomRef {
            defining_mod: defining_mod.clone(),
            name: name.clone(),
            len: *len,
            is_extern: *is_extern,
            span: *span,
        }),
        PureExpr::Local(lid, _, _) => find_param(*lid).cloned(),
        PureExpr::SliceLen { slice, span } => match find_param(*slice)? {
            PureExpr::Local(alid, _, _) => Some(PureExpr::SliceLen {
                slice: *alid,
                span: *span,
            }),
            PureExpr::ByteStr(bs, s) => Some(PureExpr::Int(
                bs.len() as i128,
                Ty::Scalar(ScalarTy::U32),
                *s,
            )),
            PureExpr::RomRef { len, span: s, .. } => Some(PureExpr::Int(
                *len as i128,
                Ty::Scalar(ScalarTy::U32),
                *s,
            )),
            _ => None,
        },
        PureExpr::ContainerLen { container, span } => match find_param(*container)? {
            PureExpr::Local(alid, _, _) => Some(PureExpr::ContainerLen {
                container: *alid,
                span: *span,
            }),
            _ => None,
        },
        PureExpr::FieldGet {
            base,
            record,
            field_idx,
            ty,
            span,
        } => Some(PureExpr::FieldGet {
            base: Box::new(subst_contract_args(base, callee_params, actual_args)?),
            record: *record,
            field_idx: *field_idx,
            ty: *ty,
            span: *span,
        }),
        PureExpr::Cast {
            expr: inner,
            to,
            sign_ext_bits,
            span,
        } => Some(PureExpr::Cast {
            expr: Box::new(subst_contract_args(inner, callee_params, actual_args)?),
            to: *to,
            sign_ext_bits: *sign_ext_bits,
            span: *span,
        }),
        PureExpr::Unary {
            op,
            expr: inner,
            ty,
            unchecked,
            span,
        } => Some(PureExpr::Unary {
            op: *op,
            expr: Box::new(subst_contract_args(inner, callee_params, actual_args)?),
            ty: *ty,
            unchecked: *unchecked,
            span: *span,
        }),
        PureExpr::Binary {
            op,
            lhs,
            rhs,
            ty,
            unchecked,
            span,
        } => Some(PureExpr::Binary {
            op: *op,
            lhs: Box::new(subst_contract_args(lhs, callee_params, actual_args)?),
            rhs: Box::new(subst_contract_args(rhs, callee_params, actual_args)?),
            ty: *ty,
            unchecked: *unchecked,
            span: *span,
        }),
        PureExpr::ResultVal(t, s) => Some(PureExpr::ResultVal(*t, *s)),
        PureExpr::RecordLit { .. }
        | PureExpr::SumLit { .. }
        | PureExpr::WhenIs { .. }
        | PureExpr::Forall { .. }
        | PureExpr::FixedZero { .. }
        | PureExpr::Hole { .. }
        | PureExpr::ErrorWrap { .. } => None,
    }
}

/// Return `true` iff `expr` is within the supported linear/octagonal contract fragment.
pub(crate) fn is_octagonal_contract_expr(expr: &PureExpr) -> bool {
    match expr {
        PureExpr::Bool(_, _)
        | PureExpr::Int(_, _, _)
        | PureExpr::Byte(_, _)
        | PureExpr::Local(_, _, _)
        | PureExpr::SliceLen { .. }
        | PureExpr::ContainerLen { .. }
        | PureExpr::ResultVal(_, _) => true,
        PureExpr::Unary {
            op: UnaryOp::Not,
            expr: inner,
            ..
        } => is_octagonal_contract_expr(inner),
        PureExpr::Binary { op, lhs, rhs, .. } => {
            matches!(
                op,
                BinOp::And
                    | BinOp::Or
                    | BinOp::Eq
                    | BinOp::Ne
                    | BinOp::Lt
                    | BinOp::Le
                    | BinOp::Gt
                    | BinOp::Ge
                    | BinOp::Add
                    | BinOp::Sub
                    | BinOp::WrapAdd
                    | BinOp::WrapSub
            ) && is_octagonal_contract_expr(lhs)
                && is_octagonal_contract_expr(rhs)
        }
        PureExpr::Float(_, _, _)
        | PureExpr::ByteStr(_, _)
        | PureExpr::RomRef { .. }
        | PureExpr::FieldGet { .. }
        | PureExpr::Cast { .. }
        | PureExpr::Unary { .. }
        | PureExpr::RecordLit { .. }
        | PureExpr::SumLit { .. }
        | PureExpr::WhenIs { .. }
        | PureExpr::Forall { .. }
        | PureExpr::FixedZero { .. }
        | PureExpr::Hole { .. }
        | PureExpr::ErrorWrap { .. } => false,
    }
}

/// Exhaustive post-verify IR scan computing exact local effects & remaining trap sites
/// (`LLP 0018.000 §1.1`: zero `_ => {}` wildcard arms so any new IR variant forces a decision!).
pub(crate) struct IrEffectSummary {
    pub local_calls: Vec<FnId>,
    pub imp_calls: Vec<String>,
    pub has_alloc: bool,
    pub has_unchecked_trap_site: bool,
}

pub(crate) fn scan_fn_effects_exhaustive(f: &IrFunction, module: &IrModule) -> IrEffectSummary {
    let mut sum = IrEffectSummary {
        local_calls: Vec::new(),
        imp_calls: Vec::new(),
        has_alloc: false,
        has_unchecked_trap_site: false,
    };
    scan_stmts_exhaustive(&f.body, module, &mut sum);
    sum
}

fn scan_pure_traps_exhaustive(expr: &PureExpr, sum: &mut IrEffectSummary) {
    match expr {
        PureExpr::Int(_, _, _)
        | PureExpr::Float(_, _, _)
        | PureExpr::Bool(_, _)
        | PureExpr::Byte(_, _)
        | PureExpr::ByteStr(_, _)
        | PureExpr::RomRef { .. }
        | PureExpr::Local(_, _, _)
        | PureExpr::SliceLen { .. }
        | PureExpr::ContainerLen { .. }
        | PureExpr::FixedZero { .. }
        | PureExpr::ResultVal(_, _) => {}
        PureExpr::FieldGet { base, .. } => scan_pure_traps_exhaustive(base, sum),
        PureExpr::Cast { expr: inner, .. } => scan_pure_traps_exhaustive(inner, sum),
        PureExpr::Unary {
            op,
            expr: inner,
            ty,
            unchecked,
            ..
        } => {
            scan_pure_traps_exhaustive(inner, sum);
            if *op == UnaryOp::Neg
                && matches!(ty, Ty::Scalar(ScalarTy::I32 | ScalarTy::I64))
                && !*unchecked
            {
                sum.has_unchecked_trap_site = true;
            }
        }
        PureExpr::Binary {
            op,
            lhs,
            rhs,
            ty,
            unchecked,
            ..
        } => {
            scan_pure_traps_exhaustive(lhs, sum);
            scan_pure_traps_exhaustive(rhs, sum);
            if matches!(
                op,
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem
            ) && ty.is_int()
                && !*unchecked
            {
                sum.has_unchecked_trap_site = true;
            }
        }
        PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
            for fe in fields {
                scan_pure_traps_exhaustive(fe, sum);
            }
        }
        PureExpr::WhenIs {
            scrutinee, body, ..
        } => {
            scan_pure_traps_exhaustive(scrutinee, sum);
            scan_pure_traps_exhaustive(body, sum);
        }
        PureExpr::Forall { guard, body, .. } => {
            scan_pure_traps_exhaustive(guard, sum);
            scan_pure_traps_exhaustive(body, sum);
        }
        PureExpr::Hole { .. } | PureExpr::ErrorWrap { .. } => {
            sum.has_unchecked_trap_site = true;
        }
    }
}

fn scan_stmts_exhaustive(stmts: &[IrStmt], module: &IrModule, sum: &mut IrEffectSummary) {
    for s in stmts {
        match s {
            IrStmt::Let { value, .. }
            | IrStmt::Assign { value, .. }
            | IrStmt::FieldAssign { value, .. }
            | IrStmt::Give { value, .. }
            | IrStmt::Fail { value, .. } => scan_pure_traps_exhaustive(value, sum),
            IrStmt::Return { value, .. } => {
                if let Some(v) = value {
                    scan_pure_traps_exhaustive(v, sum);
                }
            }
            IrStmt::SliceLoad {
                index, unchecked, ..
            }
            | IrStmt::SliceEqAt {
                index, unchecked, ..
            }
            | IrStmt::SliceReadLe {
                index, unchecked, ..
            }
            | IrStmt::V128LoadU {
                index, unchecked, ..
            }
            | IrStmt::ArenaGet {
                index, unchecked, ..
            } => {
                scan_pure_traps_exhaustive(index, sum);
                if !*unchecked {
                    sum.has_unchecked_trap_site = true;
                }
            }
            IrStmt::SliceStore {
                index,
                value,
                unchecked,
                ..
            }
            | IrStmt::ArenaSet {
                index,
                value,
                unchecked,
                ..
            } => {
                scan_pure_traps_exhaustive(index, sum);
                scan_pure_traps_exhaustive(value, sum);
                if !*unchecked {
                    sum.has_unchecked_trap_site = true;
                }
            }
            IrStmt::SliceTail { off, unchecked, .. } => {
                scan_pure_traps_exhaustive(off, sum);
                if !*unchecked {
                    sum.has_unchecked_trap_site = true;
                }
            }
            IrStmt::SliceTake { len, unchecked, .. } => {
                scan_pure_traps_exhaustive(len, sum);
                if !*unchecked {
                    sum.has_unchecked_trap_site = true;
                }
            }
            IrStmt::FixedAsSlice { .. }
            | IrStmt::DropLocal { .. }
            | IrStmt::Break(_)
            | IrStmt::Continue(_) => {}
            IrStmt::V128Or { lhs, rhs, .. } => {
                scan_pure_traps_exhaustive(lhs, sum);
                scan_pure_traps_exhaustive(rhs, sum);
            }
            IrStmt::V128AllAscii { val, .. } => scan_pure_traps_exhaustive(val, sum),
            IrStmt::ArenaNew { budget_bytes, .. } => {
                sum.has_alloc = true;
                scan_pure_traps_exhaustive(budget_bytes, sum);
            }
            IrStmt::ArenaPush { value, .. } => scan_pure_traps_exhaustive(value, sum),
            IrStmt::PoolNew { cap, .. } => {
                sum.has_alloc = true;
                scan_pure_traps_exhaustive(cap, sum);
            }
            IrStmt::PoolInsert { value, .. } => scan_pure_traps_exhaustive(value, sum),
            IrStmt::PoolGet { handle, .. } => {
                scan_pure_traps_exhaustive(handle, sum);
                sum.has_unchecked_trap_site = true;
            }
            IrStmt::PoolUpdate { handle, value, .. } => {
                scan_pure_traps_exhaustive(handle, sum);
                scan_pure_traps_exhaustive(value, sum);
                sum.has_unchecked_trap_site = true;
            }
            IrStmt::PoolRemove { handle, .. } | IrStmt::PoolIsLive { handle, .. } => {
                scan_pure_traps_exhaustive(handle, sum);
            }
            IrStmt::CageLoad {
                offset, unchecked, ..
            } => {
                scan_pure_traps_exhaustive(offset, sum);
                if !*unchecked {
                    sum.has_unchecked_trap_site = true;
                }
            }
            IrStmt::CageStoreBarrier {
                offset,
                value,
                unchecked,
                ..
            } => {
                scan_pure_traps_exhaustive(offset, sum);
                scan_pure_traps_exhaustive(value, sum);
                if !*unchecked {
                    sum.has_unchecked_trap_site = true;
                }
            }
            IrStmt::Call {
                callee,
                args,
                requires_unchecked,
                ..
            } => {
                for (_, a) in args {
                    scan_pure_traps_exhaustive(a, sum);
                }
                if !sum.local_calls.contains(callee) {
                    sum.local_calls.push(*callee);
                }
                let cf = module.func(*callee);
                if !cf.requires.is_empty() && !*requires_unchecked {
                    sum.has_unchecked_trap_site = true;
                }
            }
            IrStmt::BuiltinCall {
                name,
                args,
                requires_unchecked,
                ..
            } => {
                for (_, a) in args {
                    scan_pure_traps_exhaustive(a, sum);
                }
                if let Some(target) = name.strip_prefix("__modcall_") {
                    sum.imp_calls.push(target.to_string());
                    if let Some(im) = module.imported_fns.iter().find(|im| im.name == target) {
                        if !im.requires.is_empty() && !*requires_unchecked {
                            sum.has_unchecked_trap_site = true;
                        }
                    }
                }
            }
            IrStmt::Tailcall { args, .. } => {
                for (_, a) in args {
                    scan_pure_traps_exhaustive(a, sum);
                }
            }
            IrStmt::If {
                cond,
                then_body,
                else_body,
                ..
            } => {
                scan_pure_traps_exhaustive(cond, sum);
                scan_stmts_exhaustive(then_body, module, sum);
                scan_stmts_exhaustive(else_body, module, sum);
            }
            IrStmt::ForCounted {
                start, end, body, ..
            } => {
                scan_pure_traps_exhaustive(start, sum);
                scan_pure_traps_exhaustive(end, sum);
                scan_stmts_exhaustive(body, module, sum);
            }
            IrStmt::While { cond, body, .. } => {
                scan_pure_traps_exhaustive(cond, sum);
                scan_stmts_exhaustive(body, module, sum);
            }
            IrStmt::WithLock {
                init_call, body, ..
            } => {
                if let Some(ic) = init_call {
                    scan_stmts_exhaustive(std::slice::from_ref(ic.as_ref()), module, sum);
                }
                scan_stmts_exhaustive(body, module, sum);
            }
            IrStmt::Match {
                scrutinee, arms, ..
            } => {
                scan_pure_traps_exhaustive(scrutinee, sum);
                for a in arms {
                    scan_stmts_exhaustive(&a.body, module, sum);
                }
            }
            IrStmt::SwitchInt {
                scrutinee,
                arms,
                default,
                ..
            } => {
                scan_pure_traps_exhaustive(scrutinee, sum);
                for a in arms {
                    scan_stmts_exhaustive(&a.body, module, sum);
                }
                scan_stmts_exhaustive(default, module, sum);
            }
        }
    }
}
