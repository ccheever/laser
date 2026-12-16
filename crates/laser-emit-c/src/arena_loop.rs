//! Snapshot the base of a stable arena outside a counted loop. This avoids
//! reloading and selecting between heap and inline storage after each store
//! when C is compiled with -fno-strict-aliasing.
//! @ref LLP 0027.000#summary — retain static strides, memcpy and the normal bounds policy.
use crate::emit::CEmitter;
use laser_ir::*;
use std::{collections::BTreeMap, fmt::Write as _};

#[derive(Default)]
pub(crate) struct LoopArena {
    pub(crate) tid: u32,
    write: bool,
    // Intrinsic ArenaSet site -> the only field changed since ArenaGet.
    pub(crate) fields: BTreeMap<u32, u32>,
}

impl CEmitter<'_> {
    // @ref LLP 0034.010.001#stable-arena-loops — keep both checked
    // accesses. Only narrow the final memcpy of an adjacent read/edit/set.
    fn field_store(&self, window: &[IrStmt], f: &IrFunction) -> Option<(LocalId, u32, u32)> {
        if self.opts.force_all_checks || self.opts.audit_deleted_checks {
            return None;
        }
        let [
            IrStmt::ArenaGet {
                dst: read,
                arena,
                index: PureExpr::Local(i, ..),
                ..
            },
            IrStmt::Let {
                dst,
                value: PureExpr::Local(src, ..),
                ..
            },
            IrStmt::FieldAssign {
                base,
                record,
                nested,
                field_idx,
                value,
                ..
            },
            IrStmt::ArenaSet {
                arena: target,
                index: PureExpr::Local(j, ..),
                value: PureExpr::Local(stored, ..),
                site_id,
                ..
            },
            ..,
        ] = window
        else {
            return None;
        };
        let local = |id: &LocalId| &f.locals[id.0 as usize];
        let private = |id: &LocalId| !local(id).is_param && !local(id).is_project;
        let row = self.module.record(*record);
        let field = row.fields.get(*field_idx as usize)?;
        // The two local copies remain observable after the store. Neither
        // can alias the container, its scalar index or any external storage.
        (nested.is_empty()
            && arena == target
            && i == j
            && read == src
            && dst == base
            && base == stored
            && read != dst
            && private(read)
            && private(dst)
            && local(read).ty == Ty::Record(*record)
            && local(dst).ty == Ty::Record(*record)
            && row.ownership == OwnershipKind::Copy
            && field.ty.is_int()
            && field.ty == value.ty()
            && local(arena).ty == Ty::Arena(*record)
            && f.params.contains(arena)
            && local(arena).mode == laser_syntax::ParamMode::InOut)
            .then_some((*arena, *site_id, *field_idx))
    }

    pub(crate) fn arena_access_len(&self, id: LocalId, f: &IrFunction) -> String {
        if let Some(binding) = self.loop_arenas.get(&id).filter(|b| !b.fields.is_empty()) {
            format!("_arena_len_{}", binding.tid)
        } else if self.is_ptr_param(id, f) {
            format!("l_{}->len", id.0)
        } else {
            format!("l_{}.len", id.0)
        }
    }

    // Positive list. No calls, reallocations, arena assignments, ownership
    // transfers, cleanup or opaque subregions. An inner loop gets its own pass.
    fn stable(
        &self,
        body: &[IrStmt],
        f: &IrFunction,
        accessed: &mut BTreeMap<LocalId, LoopArena>,
    ) -> bool {
        body.iter().enumerate().all(|(pos, stmt)| match stmt {
            IrStmt::ArenaGet { arena, .. } => {
                accessed.entry(*arena).or_default();
                true
            }
            IrStmt::ArenaSet { arena, .. } => {
                accessed.entry(*arena).or_default().write = true;
                true
            }
            IrStmt::FieldAssign { .. } => {
                let Some((arena, site, field)) = pos
                    .checked_sub(2)
                    .and_then(|start| self.field_store(&body[start..], f))
                else {
                    return false;
                };
                accessed
                    .entry(arena)
                    .or_default()
                    .fields
                    .insert(site, field)
                    .is_none()
            }
            IrStmt::Let { dst, .. } | IrStmt::Assign { dst, .. } => matches!(
                f.locals[dst.0 as usize].ty,
                Ty::Scalar(_) | Ty::Record(_) | Ty::Handle(_)
            ),
            IrStmt::SliceLoad { .. }
            | IrStmt::SliceStore { .. }
            | IrStmt::Break(_)
            | IrStmt::Continue(_) => true,
            IrStmt::If {
                then_body,
                else_body,
                ..
            } => self.stable(then_body, f, accessed) && self.stable(else_body, f, accessed),
            _ => false,
        })
    }
}

// Keep the unrolling hint local to short scalar scans with proven accesses.
// Leave calls, residual bounds tests, records and nested loops to clang.
fn small_scan(body: &[IrStmt], left: &mut usize) -> bool {
    if body.len() > *left {
        return false;
    }
    *left -= body.len();
    body.iter().all(|s| match s {
        IrStmt::ArenaGet { unchecked, .. }
        | IrStmt::ArenaSet { unchecked, .. }
        | IrStmt::SliceLoad { unchecked, .. }
        | IrStmt::SliceStore { unchecked, .. } => *unchecked,
        IrStmt::If {
            then_body,
            else_body,
            ..
        } => small_scan(then_body, left) && small_scan(else_body, left),
        IrStmt::Let { .. } | IrStmt::Assign { .. } => true,
        _ => false,
    })
}

impl CEmitter<'_> {
    pub(crate) fn bind_loop_arenas(&mut self, body: &[IrStmt], f: &IrFunction, pad: &str) {
        debug_assert!(self.loop_arenas.is_empty());
        if self.paged {
            return;
        }
        let mut accessed = BTreeMap::new();
        if !self.stable(body, f, &mut accessed) {
            return;
        }
        let hint = !self.opts.force_all_checks
            && !self.opts.audit_deleted_checks
            && accessed.values().any(|a| a.write)
            && accessed
                .keys()
                .all(|id| matches!(f.locals[id.0 as usize].ty, Ty::ArenaScalar(_)))
            && small_scan(body, &mut 24);
        for (id, mut binding) in accessed {
            // Borrowed arena parameters are live at entry, even if the loop
            // takes zero iterations. Never read a conditionally created local.
            if !f.params.contains(&id) || !self.is_ptr_param(id, f) {
                continue;
            }
            let tid = self.next_tmp();
            let (qual, suffix) = if binding.write {
                ("", "")
            } else {
                ("const ", "_const")
            };
            writeln!(
                self.c,
                "{pad}{qual}uint8_t *const _arena_base_{tid} = laser_arena_buf{suffix}(l_{});",
                id.0
            )
            .unwrap();
            if !binding.fields.is_empty() {
                writeln!(
                    self.c,
                    "{pad}const uint32_t _arena_len_{tid} = l_{}->len;",
                    id.0
                )
                .unwrap();
                // All the corresponding checks may already be proved.
                writeln!(self.c, "{pad}(void)_arena_len_{tid};").unwrap();
            }
            binding.tid = tid;
            self.loop_arenas.insert(id, binding);
        }
        if hint && !self.loop_arenas.is_empty() {
            self.c.push_str("#if defined(__clang__) && defined(__OPTIMIZE__)\n#pragma clang loop unroll_count(8)\n#endif\n");
        }
    }
}
