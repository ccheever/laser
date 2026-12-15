//! @ref LLP 0041#counted-loop-expressions — both counted-loop lowering
//! and verification must see edits through calls and nested control flow.
use crate::{IrStmt, LocalId, PureExpr};
use laser_syntax::ParamMode;

/// Visit potentially changed integer values and container lengths. A
/// write to the contents of an existing slot does not change its length.
pub fn visit_loop_writes(stmts: &[IrStmt], write: &mut impl FnMut(LocalId)) {
    use IrStmt::*;
    for s in stmts {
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
                visit_loop_writes(then_body, write);
                visit_loop_writes(else_body, write);
            }
            ForCounted { iv, body, .. } => {
                write(*iv);
                visit_loop_writes(body, write);
            }
            While { body, .. } => visit_loop_writes(body, write),
            WithLock {
                init_call,
                out_dst,
                body,
                ..
            } => {
                if let Some(init) = init_call {
                    visit_loop_writes(std::slice::from_ref(init), write);
                }
                if let Some(id) = out_dst {
                    write(*id);
                }
                visit_loop_writes(body, write);
            }
            Match { arms, .. } => {
                for a in arms {
                    for id in &a.bindings {
                        write(*id);
                    }
                    visit_loop_writes(&a.body, write);
                }
            }
            SwitchInt { arms, default, .. } => {
                for a in arms {
                    visit_loop_writes(&a.body, write);
                }
                visit_loop_writes(default, write);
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
