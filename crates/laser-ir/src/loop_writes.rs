//! @ref LLP 0041#counted-loop-expressions — both counted-loop lowering
//! and verification must see edits through calls and nested control flow.
use crate::{IrStmt, LocalId, PureExpr};
use laser_syntax::ParamMode;

/// Visit potentially changed integer values and container lengths. A
/// write to the contents of an existing slot does not change its length.
pub fn visit_loop_writes(stmts: &[IrStmt], write: &mut impl FnMut(LocalId)) {
    visit(stmts, false, write);
}

// @ref LLP 0041#array-values-in-argument-order — a write through a
// view can change an earlier array value without changing its length.
// Include nested loans even when a conditional short-circuits.
pub fn visit_operand_writes(stmts: &[IrStmt], write: &mut impl FnMut(LocalId)) {
    visit(stmts, true, write);
}

fn visit(stmts: &[IrStmt], contents: bool, write: &mut impl FnMut(LocalId)) {
    use IrStmt::*;
    for s in stmts {
        if contents {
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
                    if matches!(mode, ParamMode::Out | ParamMode::InOut | ParamMode::Move) {
                        if let PureExpr::Local(id, ..) = arg {
                            write(*id);
                        }
                    }
                }
            }
            If {
                then_body,
                else_body,
                ..
            } => {
                visit(then_body, contents, write);
                visit(else_body, contents, write);
            }
            ForCounted { iv, body, .. } => {
                write(*iv);
                visit(body, contents, write);
            }
            While { body, .. } => visit(body, contents, write),
            WithLock {
                binding,
                init_call,
                out_dst,
                body,
                ..
            } => {
                write(*binding);
                if let Some(init) = init_call {
                    visit(std::slice::from_ref(init), contents, write);
                }
                if let Some(id) = out_dst {
                    write(*id);
                }
                visit(body, contents, write);
            }
            Match { arms, .. } => {
                for a in arms {
                    for id in &a.bindings {
                        write(*id);
                    }
                    visit(&a.body, contents, write);
                }
            }
            SwitchInt { arms, default, .. } => {
                for a in arms {
                    visit(&a.body, contents, write);
                }
                visit(default, contents, write);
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
