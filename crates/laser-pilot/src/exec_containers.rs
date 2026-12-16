//! Tier-2 container (`Arena`/`Pool`) and portable SIMD (`V128`) execution for Pilot
//! (`LLP 0022.000 §1.2`). Split out of `lib.rs` to stay cleanly under 1,050 LOC.

use laser_ir::*;

use crate::{trace_sched, PilotState, PilotTrap, Val};

impl<'a> PilotState<'a> {
    pub(crate) fn exec_container_or_simd_stmt(
        &mut self,
        s: &IrStmt,
        f: &IrFunction,
        env: &mut [Val],
    ) -> Result<bool, PilotTrap> {
        match s {
            IrStmt::V128LoadU {
                dst,
                slice,
                index,
                width,
                site_id,
                ..
            } => {
                // @ref LLP 0030.000#summary — Step 15.1: trace index expression & record trap site
                // cleanly for both 16B (`v128_load_u`) and 32B (`v256_load_u`) loads!
                let idx = self.eval_int_traced(index, f, env)?;
                let w = *width as i128;
                let op_name = if *width == 32 { "v256_load_u" } else { "v128_load_u" };
                let out_val = match env[slice.0 as usize].bytes() {
                    Some(b) => {
                        let end = idx.checked_add(w).unwrap_or(i128::MAX);
                        if idx < 0 || end > b.len() as i128 {
                            self.last_trap_site = Some(*site_id);
                            return Err(PilotTrap::Bounds {
                                detail: format!("{op_name}({idx}) out of bounds (len={})", b.len()),
                            });
                        }
                        if *width == 32 {
                            let mut arr = [0u8; 32];
                            arr.copy_from_slice(&b[idx as usize..end as usize]);
                            Val::V256(arr)
                        } else {
                            let mut arr = [0u8; 16];
                            arr.copy_from_slice(&b[idx as usize..end as usize]);
                            Val::V128(arr)
                        }
                    }
                    other => {
                        return Err(PilotTrap::Unsupported(format!("{op_name} on {other:?}")));
                    }
                };
                env[dst.0 as usize] = out_val;
                Ok(true)
            }
            IrStmt::V128Or { dst, lhs, rhs, .. } => {
                let lv = self.eval_pure(lhs, f, env, None)?;
                let rv = self.eval_pure(rhs, f, env, None)?;
                match (lv, rv) {
                    (Val::V128(a), Val::V128(b)) => {
                        let mut out = [0u8; 16];
                        for i in 0..16 {
                            out[i] = a[i] | b[i];
                        }
                        env[dst.0 as usize] = Val::V128(out);
                    }
                    _ => return Err(PilotTrap::Unsupported("v128_or type mismatch".into())),
                }
                Ok(true)
            }
            IrStmt::V128AllAscii { dst, val, .. } => {
                let vv = self.eval_pure(val, f, env, None)?;
                match vv {
                    Val::V128(a) => {
                        let all = a.iter().all(|&b| b < 0x80);
                        env[dst.0 as usize] = Val::Bool(all);
                    }
                    _ => return Err(PilotTrap::Unsupported("v128_all_ascii type mismatch".into())),
                }
                Ok(true)
            }
            IrStmt::ArenaNew {
                dst,
                elem,
                budget_bytes,
                ..
            } => {
                let budget = self.eval_int(budget_bytes, f, env)?.max(0) as usize;
                let (sz, al) = ty_size_align(*elem, &self.module.records);
                let sz = (sz as usize).max(1);
                let al = (al as usize).max(1);
                let stride = (sz + al - 1) & !(al - 1);
                env[dst.0 as usize] = Val::Arena {
                    items: Vec::new(),
                    budget_bytes: budget,
                    elem_bytes: stride,
                };
                Ok(true)
            }
            IrStmt::ArenaPush {
                dst, arena, value, ..
            } => {
                let v = if self.trace.is_some() && trace_sched::expr_has_trap_site(value) {
                    self.eval_pure_traced(value, f, env)?
                } else {
                    self.eval_pure(value, f, env, None)?
                };
                let mut new_arena_len = None;
                let ok = match &mut env[arena.0 as usize] {
                    Val::Arena {
                        items,
                        budget_bytes,
                        elem_bytes,
                    } => {
                        let next_len = items.len() + 1;
                        let ok = next_len <= i32::MAX as usize
                            && next_len.checked_mul(*elem_bytes).is_some_and(|need| {
                                *budget_bytes == 0 || need <= *budget_bytes
                            })
                            && items.try_reserve(1).is_ok();
                        if ok {
                            items.push(v);
                        }
                        new_arena_len = Some(items.len() as i128);
                        ok
                    }
                    _ => false,
                };
                if self.is_tracked_len(f, *arena) {
                    if let Some(nl) = new_arena_len {
                        self.record_int(nl);
                    }
                }
                if let Some(d) = dst {
                    env[d.0 as usize] = Val::Bool(ok);
                }
                Ok(true)
            }
            IrStmt::ArenaPop { dst, arena, .. } => {
                let (ok, len) = match &mut env[arena.0 as usize] {
                    Val::Arena { items, .. } => (items.pop().is_some(), items.len()),
                    _ => return Ok(false),
                };
                if self.is_tracked_len(f, *arena) {
                    self.record_int(len as i128);
                }
                env[dst.0 as usize] = Val::Bool(ok);
                Ok(true)
            }
            IrStmt::ArenaClear { arena, .. } => {
                if let Val::Arena { items, .. } = &mut env[arena.0 as usize] {
                    items.clear();
                }
                // `ArenaClear` lowers to Lean `(flen lv 0)` which consumes zero oracle steps!
                Ok(true)
            }
            IrStmt::ArenaFill {
                dst,
                arena,
                count,
                value,
                ..
            } => {
                let n_i = if self.trace.is_some() && trace_sched::expr_has_trap_site(count) {
                    self.eval_int_traced(count, f, env)?
                } else {
                    self.eval_int(count, f, env)?
                };
                let v = if self.trace.is_some() && trace_sched::expr_has_trap_site(value) {
                    self.eval_pure_traced(value, f, env)?
                } else {
                    self.eval_pure(value, f, env, None)?
                };
                let mut new_arena_len = None;
                let ok = match &mut env[arena.0 as usize] {
                    Val::Arena {
                        items,
                        budget_bytes,
                        elem_bytes,
                    } => {
                        let ok = if n_i < 0 || n_i > (i32::MAX as i128) {
                            false
                        } else {
                            let n = n_i as usize;
                            match n.checked_mul(*elem_bytes) {
                                None => false,
                                Some(need_bytes)
                                    if *budget_bytes != 0 && need_bytes > *budget_bytes =>
                                {
                                    false
                                }
                                Some(_) => {
                                    let mut next = Vec::new();
                                    if next.try_reserve_exact(n).is_err() {
                                        false
                                    } else {
                                        next.resize(n, v);
                                        *items = next;
                                        true
                                    }
                                }
                            }
                        };
                        new_arena_len = Some(items.len() as i128);
                        ok
                    }
                    _ => false,
                };
                if self.is_tracked_len(f, *arena) {
                    if let Some(nl) = new_arena_len {
                        self.record_int(nl);
                    }
                }
                if let Some(d) = dst {
                    env[d.0 as usize] = Val::Bool(ok);
                }
                Ok(true)
            }
            IrStmt::ArenaGet {
                dst,
                arena,
                index,
                site_id,
                ..
            } => {
                let idx = self.eval_int_traced(index, f, env)?;
                let v = match &env[arena.0 as usize] {
                    Val::Arena { items, .. } => {
                        if idx < 0 || (idx as usize) >= items.len() {
                            self.last_trap_site = Some(*site_id);
                            return Err(PilotTrap::Bounds {
                                detail: format!("arena.get({idx}) out of bounds (len={})", items.len()),
                            });
                        }
                        items[idx as usize].clone()
                    }
                    _ => return Err(PilotTrap::Unsupported("arena.get on non-arena".into())),
                };
                if self.is_tracked_local(f, *dst) {
                    if let Val::Int(n) = &v {
                        self.record_int(*n);
                    }
                }
                env[dst.0 as usize] = v;
                Ok(true)
            }
            IrStmt::ArenaSet {
                arena,
                index,
                value,
                site_id,
                ..
            } => {
                let idx = self.eval_int_traced(index, f, env)?;
                match &env[arena.0 as usize] {
                    Val::Arena { items, .. } if idx < 0 || (idx as usize) >= items.len() => {
                        self.last_trap_site = Some(*site_id);
                        return Err(PilotTrap::Bounds {
                            detail: format!("arena.set({idx}) out of bounds (len={})", items.len()),
                        });
                    }
                    Val::Arena { .. } => {}
                    _ => return Err(PilotTrap::Unsupported("arena.set on non-arena".into())),
                }
                let v = if self.trace.is_some() && trace_sched::expr_has_trap_site(value) {
                    self.eval_pure_traced(value, f, env)?
                } else {
                    self.eval_pure(value, f, env, None)?
                };
                if let Val::Arena { items, .. } = &mut env[arena.0 as usize] {
                    items[idx as usize] = v;
                }
                Ok(true)
            }
            IrStmt::PoolNew { dst, cap, .. } => {
                let raw_c = self.eval_int(cap, f, env)?.max(0);
                let c = if raw_c > i32::MAX as i128 { 0usize } else { raw_c as usize };
                let mut free_stack = Vec::with_capacity(c);
                for i in 0..c {
                    free_stack.push((c - 1 - i) as u32);
                }
                env[dst.0 as usize] = Val::Pool {
                    slots: vec![None; c],
                    gens: vec![1u32; c],
                    free_stack,
                    len: 0,
                };
                Ok(true)
            }
            IrStmt::PoolInsert {
                dst, pool, value, ..
            } => {
                let v = self.eval_pure(value, f, env, None)?;
                let h = match &mut env[pool.0 as usize] {
                    Val::Pool {
                        slots,
                        gens,
                        free_stack,
                        len,
                    } => {
                        if let Some(idx) = free_stack.pop() {
                            slots[idx as usize] = Some(v);
                            *len += 1;
                            Val::Handle {
                                idx,
                                generation: gens[idx as usize],
                            }
                        } else {
                            Val::Handle { idx: u32::MAX, generation: 0 }
                        }
                    }
                    _ => return Err(PilotTrap::Unsupported("pool.insert on non-pool".into())),
                };
                env[dst.0 as usize] = h;
                Ok(true)
            }
            IrStmt::PoolGet {
                dst, pool, handle, ..
            } => {
                let hv = self.eval_pure(handle, f, env, None)?;
                let Val::Handle { idx, generation } = hv else {
                    return Err(PilotTrap::Bounds {
                        detail: "pool.get invalid handle".into(),
                    });
                };
                let v = match &env[pool.0 as usize] {
                    Val::Pool { slots, gens, .. } => {
                        if (idx as usize) >= slots.len() || gens[idx as usize] != generation {
                            return Err(PilotTrap::Bounds {
                                detail: format!("pool.get stale handle ({idx}, gen={generation})"),
                            });
                        }
                        match &slots[idx as usize] {
                            Some(val) => val.clone(),
                            None => {
                                return Err(PilotTrap::Bounds {
                                    detail: format!("pool.get freed slot ({idx})"),
                                });
                            }
                        }
                    }
                    _ => return Err(PilotTrap::Unsupported("pool.get on non-pool".into())),
                };
                if let Val::Int(n) = &v {
                    if f.locals[dst.0 as usize].ty.is_int() {
                        self.record_int(*n);
                    }
                }
                env[dst.0 as usize] = v;
                Ok(true)
            }
            IrStmt::PoolUpdate {
                pool,
                handle,
                value,
                ..
            } => {
                let hv = self.eval_pure(handle, f, env, None)?;
                let v = self.eval_pure(value, f, env, None)?;
                let Val::Handle { idx, generation } = hv else {
                    return Err(PilotTrap::Bounds {
                        detail: "pool.update invalid handle".into(),
                    });
                };
                match &mut env[pool.0 as usize] {
                    Val::Pool { slots, gens, .. } => {
                        if (idx as usize) >= slots.len()
                            || gens[idx as usize] != generation
                            || slots[idx as usize].is_none()
                        {
                            return Err(PilotTrap::Bounds {
                                detail: format!("pool.update stale handle ({idx}, gen={generation})"),
                            });
                        }
                        slots[idx as usize] = Some(v);
                    }
                    _ => return Err(PilotTrap::Unsupported("pool.update on non-pool".into())),
                }
                Ok(true)
            }
            IrStmt::PoolRemove {
                dst, pool, handle, ..
            } => {
                let hv = self.eval_pure(handle, f, env, None)?;
                let ok = match (hv, &mut env[pool.0 as usize]) {
                    (
                        Val::Handle { idx, generation },
                        Val::Pool {
                            slots,
                            gens,
                            free_stack,
                            len,
                        },
                    ) => {
                        if (idx as usize) < slots.len()
                            && gens[idx as usize] == generation
                            && slots[idx as usize].is_some()
                        {
                            slots[idx as usize] = None;
                            // Match laser_pool_remove. Recycling at MAX would revive a prior handle.
                            if let Some(next) = generation.checked_add(1) {
                                gens[idx as usize] = next;
                                free_stack.push(idx);
                            }
                            *len -= 1;
                            true
                        } else {
                            false
                        }
                    }
                    _ => false,
                };
                if let Some(d) = dst {
                    env[d.0 as usize] = Val::Bool(ok);
                }
                Ok(true)
            }
            IrStmt::PoolIsLive {
                dst, pool, handle, ..
            } => {
                let hv = self.eval_pure(handle, f, env, None)?;
                let live = match (hv, &env[pool.0 as usize]) {
                    (Val::Handle { idx, generation }, Val::Pool { slots, gens, .. }) => {
                        (idx as usize) < slots.len()
                            && gens[idx as usize] == generation
                            && slots[idx as usize].is_some()
                    }
                    _ => false,
                };
                env[dst.0 as usize] = Val::Bool(live);
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}
