//! Resolved reads for generated code and proof slot selection.
use crate::{IrFunction, IrStmt, LocalId, PureExpr};
use std::collections::BTreeSet;

impl PureExpr {
    /// @ref LLP 0043.012.002#path-rule — a constructor may depend on a
    /// mutable local even if that local has no numeric proof slot.
    pub fn read_locals(&self) -> BTreeSet<LocalId> {
        let mut out = BTreeSet::new();
        collect_read_locals_expr(self, &mut out);
        out
    }
}

impl IrFunction {
    /// Locals used by emitted statements or entry checks.
    pub fn runtime_reads(&self) -> BTreeSet<LocalId> {
        self.reads(false)
    }

    /// @ref LLP 0043.002#revision — verification also reads loop clauses
    /// and postconditions. A copy counts as a read of its source.
    pub fn proof_reads(&self) -> BTreeSet<LocalId> {
        self.reads(true)
    }

    fn reads(&self, proofs: bool) -> BTreeSet<LocalId> {
        let mut out = BTreeSet::new();
        collect_read_locals_stmts(&self.body, &mut out, proofs);
        for e in &self.requires {
            collect_read_locals_expr(e, &mut out);
        }
        if proofs {
            for e in &self.ensures {
                collect_read_locals_expr(e, &mut out);
            }
        }
        out
    }
}

fn collect_read_locals_expr(e: &PureExpr, out: &mut BTreeSet<LocalId>) {
    match e {
        PureExpr::Local(lid, _, _) => {
            out.insert(*lid);
        }
        PureExpr::SliceLen { slice, .. } => {
            out.insert(*slice);
        }
        PureExpr::ContainerLen { container, .. } => {
            out.insert(*container);
        }
        PureExpr::FieldGet { base, .. } => collect_read_locals_expr(base, out),
        PureExpr::Cast { expr, .. } | PureExpr::Unary { expr, .. } => {
            collect_read_locals_expr(expr, out);
        }
        PureExpr::Binary { lhs, rhs, .. } => {
            collect_read_locals_expr(lhs, out);
            collect_read_locals_expr(rhs, out);
        }
        PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
            for fe in fields {
                collect_read_locals_expr(fe, out);
            }
        }
        PureExpr::WhenIs {
            scrutinee, body, ..
        } => {
            collect_read_locals_expr(scrutinee, out);
            collect_read_locals_expr(body, out);
        }
        PureExpr::Forall { guard, body, .. } => {
            collect_read_locals_expr(guard, out);
            collect_read_locals_expr(body, out);
        }
        PureExpr::ErrorWrap { inner, .. } => collect_read_locals_expr(inner, out),
        PureExpr::Int(_, _, _)
        | PureExpr::Float(_, _, _)
        | PureExpr::Bool(_, _)
        | PureExpr::Byte(_, _)
        | PureExpr::ByteStr(_, _)
        | PureExpr::RomRef { .. }
        | PureExpr::ResultVal(_, _)
        | PureExpr::FixedZero { .. }
        | PureExpr::Hole { .. } => {}
    }
}

pub(crate) fn collect_read_locals_stmts(stmts: &[IrStmt], out: &mut BTreeSet<LocalId>, proofs: bool) {
    for s in stmts {
        if proofs {
            match s {
                IrStmt::ForCounted { invariants, .. } => {
                    for e in invariants {
                        collect_read_locals_expr(e, out);
                    }
                }
                IrStmt::While {
                    invariants,
                    decreases,
                    ..
                } => {
                    for e in invariants.iter().chain(decreases) {
                        collect_read_locals_expr(e, out);
                    }
                }
                _ => {}
            }
        }
        match s {
            IrStmt::Let { value, .. }
            | IrStmt::Assign { value, .. }
            | IrStmt::Give { value, .. }
            | IrStmt::Fail { value, .. } => collect_read_locals_expr(value, out),
            IrStmt::FieldAssign { base, value, .. } => {
                out.insert(*base);
                collect_read_locals_expr(value, out);
            }
            IrStmt::SliceLoad { slice, index, .. }
            | IrStmt::SliceEqAt { slice, index, .. }
            | IrStmt::SliceReadLe { slice, index, .. }
            | IrStmt::V128LoadU { slice, index, .. } => {
                out.insert(*slice);
                collect_read_locals_expr(index, out);
            }
            IrStmt::SliceStore {
                slice,
                index,
                value,
                ..
            } => {
                out.insert(*slice);
                collect_read_locals_expr(index, out);
                collect_read_locals_expr(value, out);
            }
            IrStmt::SliceTail { slice, off, .. } => {
                out.insert(*slice);
                collect_read_locals_expr(off, out);
            }
            IrStmt::SliceTake { slice, len, .. } => {
                out.insert(*slice);
                collect_read_locals_expr(len, out);
            }
            IrStmt::ArenaAsSlice { arena: array, .. } | IrStmt::FixedAsSlice { array, .. } => {
                out.insert(*array);
            }
            IrStmt::V128Or { lhs, rhs, .. } => {
                collect_read_locals_expr(lhs, out);
                collect_read_locals_expr(rhs, out);
            }
            IrStmt::V128AllAscii { val, .. } => collect_read_locals_expr(val, out),
            IrStmt::ArenaNew { budget_bytes, .. } => collect_read_locals_expr(budget_bytes, out),
            IrStmt::ArenaPush { arena, value, .. } => {
                out.insert(*arena);
                collect_read_locals_expr(value, out);
            }
            IrStmt::ArenaPop { arena, .. } | IrStmt::ArenaClear { arena, .. } => {
                out.insert(*arena);
            }
            IrStmt::ArenaFill {
                arena,
                count,
                value,
                ..
            } => {
                out.insert(*arena);
                collect_read_locals_expr(count, out);
                collect_read_locals_expr(value, out);
            }
            IrStmt::ArenaGet { arena, index, .. } => {
                out.insert(*arena);
                collect_read_locals_expr(index, out);
            }
            IrStmt::ArenaSet {
                arena,
                index,
                value,
                ..
            } => {
                out.insert(*arena);
                collect_read_locals_expr(index, out);
                collect_read_locals_expr(value, out);
            }
            IrStmt::PoolNew { cap, .. } => collect_read_locals_expr(cap, out),
            IrStmt::PoolInsert { pool, value, .. } => {
                out.insert(*pool);
                collect_read_locals_expr(value, out);
            }
            IrStmt::PoolGet { pool, handle, .. }
            | IrStmt::PoolRemove { pool, handle, .. }
            | IrStmt::PoolIsLive { pool, handle, .. } => {
                out.insert(*pool);
                collect_read_locals_expr(handle, out);
            }
            IrStmt::PoolUpdate {
                pool,
                handle,
                value,
                ..
            } => {
                out.insert(*pool);
                collect_read_locals_expr(handle, out);
                collect_read_locals_expr(value, out);
            }
            IrStmt::CageLoad { cage, offset, .. } => {
                out.insert(*cage);
                collect_read_locals_expr(offset, out);
            }
            IrStmt::CageStoreBarrier {
                cage,
                offset,
                value,
                ..
            } => {
                out.insert(*cage);
                collect_read_locals_expr(offset, out);
                collect_read_locals_expr(value, out);
            }
            IrStmt::Call {
                args, on_err_drops, ..
            }
            | IrStmt::BuiltinCall {
                args, on_err_drops, ..
            } => {
                for (_, a) in args {
                    collect_read_locals_expr(a, out);
                }
                for d in on_err_drops {
                    out.insert(*d);
                }
            }
            IrStmt::Tailcall { args, .. } => {
                for (_, a) in args {
                    collect_read_locals_expr(a, out);
                }
            }
            IrStmt::If {
                cond,
                then_body,
                else_body,
                ..
            } => {
                collect_read_locals_expr(cond, out);
                collect_read_locals_stmts(then_body, out, proofs);
                collect_read_locals_stmts(else_body, out, proofs);
            }
            IrStmt::ForCounted {
                start, end, body, ..
            } => {
                collect_read_locals_expr(start, out);
                collect_read_locals_expr(end, out);
                collect_read_locals_stmts(body, out, proofs);
            }
            IrStmt::While { cond, body, .. } => {
                collect_read_locals_expr(cond, out);
                collect_read_locals_stmts(body, out, proofs);
            }
            IrStmt::WithLock {
                root,
                init_call,
                body,
                ..
            } => {
                out.insert(*root);
                if let Some(ic) = init_call {
                    collect_read_locals_stmts(std::slice::from_ref(ic.as_ref()), out, proofs);
                }
                collect_read_locals_stmts(body, out, proofs);
            }
            IrStmt::Match {
                scrutinee, arms, ..
            } => {
                collect_read_locals_expr(scrutinee, out);
                for a in arms {
                    collect_read_locals_stmts(&a.body, out, proofs);
                }
            }
            IrStmt::SwitchInt {
                scrutinee,
                arms,
                default,
                ..
            } => {
                collect_read_locals_expr(scrutinee, out);
                for a in arms {
                    collect_read_locals_stmts(&a.body, out, proofs);
                }
                collect_read_locals_stmts(default, out, proofs);
            }
            IrStmt::Return { value, .. } => {
                if let Some(v) = value {
                    collect_read_locals_expr(v, out);
                }
            }
            IrStmt::DropLocal { local, .. } => {
                out.insert(*local);
            }
            IrStmt::Break(_) | IrStmt::Continue(_) => {}
        }
    }
}
