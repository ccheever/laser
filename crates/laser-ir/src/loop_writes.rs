//! @ref LLP 0041#counted-loop-expressions — both counted-loop lowering
//! and verification must see edits through calls and nested control flow.
use crate::{IrStmt, LocalId, PureExpr};
use laser_syntax::ParamMode;

/// Visit potentially changed integer values and container lengths. A
/// write to the contents of an existing slot does not change its length.
pub fn visit_loop_writes(stmts: &[IrStmt], write: &mut impl FnMut(LocalId)) {
    visit(stmts, Scope::Values, write);
}

// @ref LLP 0041#array-values-in-argument-order — a write through a
// view can change an earlier array value without changing its length.
// Include nested loans even when a conditional short-circuits.
pub fn visit_operand_writes(stmts: &[IrStmt], write: &mut impl FnMut(LocalId)) {
    visit(stmts, Scope::Contents, write);
}

// @ref LLP 0049.010.001#revision — count definitions of loan bindings,
// distinguishing them from calls that may modify their elements.
pub(crate) fn visit_bindings(stmts: &[IrStmt], write: &mut impl FnMut(LocalId)) {
    visit(stmts, Scope::Bindings, write);
}

#[derive(Clone, Copy, PartialEq)]
enum Scope {
    Values,
    Contents,
    Bindings,
}

fn visit(stmts: &[IrStmt], scope: Scope, write: &mut impl FnMut(LocalId)) {
    use IrStmt::*;
    for s in stmts {
        if scope == Scope::Contents {
            match s {
                FieldAssign { base, .. }
                | ArenaSet { arena: base, .. }
                | PoolUpdate { pool: base, .. }
                | CageStoreBarrier { cage: base, .. } => write(*base),
                SliceStore { slice, .. }
                | SliceTail {
                    slice,
                    writable: true,
                    ..
                }
                | SliceTake {
                    slice,
                    writable: true,
                    ..
                } => write(*slice),
                FixedAsSlice {
                    array,
                    writable: true,
                    ..
                } => write(*array),
                ArenaAsSlice {
                    arena,
                    writable: true,
                    ..
                } => write(*arena),
                _ => {}
            }
        }
        match s {
            Let { dst, .. }
            | Assign { dst, .. }
            | SliceLoad { dst, .. }
            | SliceEqAt { dst, .. }
            | SliceTail { dst, .. }
            | SliceTake { dst, .. }
            | FixedAsSlice { dst, .. }
            | ArenaAsSlice { dst, .. }
            | SliceReadLe { dst, .. }
            | V128LoadU { dst, .. }
            | V128Or { dst, .. }
            | V128AllAscii { dst, .. }
            | ArenaNew { dst, .. }
            | ArenaGet { dst, .. }
            | PoolNew { dst, .. }
            | PoolGet { dst, .. }
            | PoolIsLive { dst, .. }
            | CageLoad { dst, .. } => write(*dst),
            ArenaPush { arena, dst, .. }
            | ArenaFill { arena, dst, .. }
            | PoolRemove {
                pool: arena, dst, ..
            } => {
                write(*arena);
                if let Some(id) = dst {
                    write(*id);
                }
            }
            ArenaPop { arena, dst, .. }
            | PoolInsert {
                pool: arena, dst, ..
            } => {
                write(*arena);
                write(*dst);
            }
            ArenaClear { arena, .. } => write(*arena),
            Call { dst, args, .. } | BuiltinCall { dst, args, .. } => {
                if let Some(id) = dst {
                    write(*id);
                }
                for (mode, arg) in args {
                    let PureExpr::Local(id, ty, _) = arg else {
                        continue;
                    };
                    // A slice edit borrows its contents by value. An output
                    // or move can replace the binding. A scalar edit can
                    // invalidate the cut even if it has no explicit Assign.
                    let contents =
                        *mode == ParamMode::InOut && matches!(ty, crate::Ty::Slice { .. });
                    if *mode != ParamMode::In && !(scope == Scope::Bindings && contents) {
                        write(*id);
                    }
                }
            }
            If {
                then_body,
                else_body,
                ..
            } => {
                visit(then_body, scope, write);
                visit(else_body, scope, write);
            }
            ForCounted { iv, body, .. } => {
                write(*iv);
                visit(body, scope, write);
            }
            While { body, .. } => visit(body, scope, write),
            WithLock {
                binding,
                init_call,
                out_dst,
                body,
                ..
            } => {
                write(*binding);
                if let Some(init) = init_call {
                    visit(std::slice::from_ref(init), scope, write);
                }
                if let Some(id) = out_dst {
                    write(*id);
                }
                visit(body, scope, write);
            }
            Match { arms, .. } => {
                for a in arms {
                    for id in &a.bindings {
                        write(*id);
                    }
                    visit(&a.body, scope, write);
                }
            }
            SwitchInt { arms, default, .. } => {
                for a in arms {
                    visit(&a.body, scope, write);
                }
                visit(default, scope, write);
            }
            FieldAssign { .. }
            | SliceStore { .. }
            | ArenaSet { .. }
            | PoolUpdate { .. }
            | CageStoreBarrier { .. }
            | Return { .. }
            | Give { .. }
            | Fail { .. }
            | Tailcall { .. }
            | DropLocal { .. }
            | Break(_)
            | Continue(_) => {}
        }
    }
}
