//! Statement-level ISO C11 lowering (`CEmitter::emit_stmts`, `LLP 0020.000 §1.1`).
//! Split out of `emit.rs` to keep every source file cleanly under 1,050 LOC.

use std::fmt::Write as _;

use laser_ir::*;

use crate::emit::CEmitter;
use crate::ffi::c_ty;
use crate::param_passing::{c_param_passing, ParamPassing};

impl<'a> CEmitter<'a> {
    fn is_droppable_local(&self, local: LocalId, f: &IrFunction) -> bool {
        !self.is_ptr_param(local, f)
            && matches!(
                f.locals[local.0 as usize].ty,
                Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_)
            )
    }

    // @ref LLP 0027.000#summary — factor explicit failures, propagated call exits, and
    // call-site `requires:` exits into shared per-function `_laser_error_N:` blocks keyed by
    // their exact ordered droppable local sequence (filtered so empty blocks never emit).
    fn emit_error_return(
        &mut self,
        drops: &[LocalId],
        code: impl std::fmt::Display,
        f: &IrFunction,
        pad: &str,
    ) {
        let filtered: Vec<LocalId> = drops
            .iter()
            .copied()
            .filter(|&lid| self.is_droppable_local(lid, f))
            .collect();
        if filtered.is_empty() {
            let _ = writeln!(self.c, "{pad}return {code};");
            return;
        }
        let label = match self.error_cleanup_map.get(&filtered) {
            Some(&label) => label,
            None => {
                let label = self.error_cleanup_order.len();
                self.error_cleanup_order.push(filtered.clone());
                self.error_cleanup_map.insert(filtered, label);
                label
            }
        };
        let _ = writeln!(self.c, "{pad}_error_code = {code}; goto _laser_error_{label};");
    }

    fn emit_call_error(&mut self, st: u32, drops: &[LocalId], f: &IrFunction, pad: &str) {
        let _ = writeln!(self.c, "{pad}if (_st_{st} != LASER_OK) {{");
        self.emit_error_return(drops, format_args!("_st_{st}"), f, &format!("{pad}    "));
        let _ = writeln!(self.c, "{pad}}}");
    }

    /// Clear caller-owned `Arena`/`Pool` storage fields immediately before transferring ownership
    /// by value to a callee (`ParamMode::Move`) so a later `_laser_trap:` in the caller can NEVER
    /// double-free a spilled moved container (`LLP 0027.000` Step 12.0a).
    fn emit_clear_moved_containers(
        &mut self,
        args: &[(laser_syntax::ParamMode, PureExpr)],
        f: &IrFunction,
        pad: &str,
    ) {
        for (mode, a) in args {
            if *mode != laser_syntax::ParamMode::Move {
                continue;
            }
            if let PureExpr::Local(lid, _, _) = a {
                if self.is_ptr_param(*lid, f) {
                    continue;
                }
                match f.locals[lid.0 as usize].ty {
                    Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) => {
                        let _ = writeln!(
                            self.c,
                            "{pad}l_{}.data = NULL; l_{}.len = 0u; l_{}.cap = 0u; l_{}.desc.drop_fn = NULL;",
                            lid.0, lid.0, lid.0, lid.0
                        );
                    }
                    Ty::Pool(_) => {
                        let _ = writeln!(
                            self.c,
                            "{pad}l_{}.heap_block = NULL; l_{}.len = 0u; l_{}.cap = 0u; l_{}.bump_next = 0u; l_{}.free_top = 0u; l_{}.desc.drop_fn = NULL;",
                            lid.0, lid.0, lid.0, lid.0, lid.0, lid.0
                        );
                    }
                    _ => {}
                }
            }
        }
    }

    pub(crate) fn emit_stmts(&mut self, stmts: &[IrStmt], f: &IrFunction, indent: usize) {
        let pad = "    ".repeat(indent);
        let mut drops = Vec::new();
        let mut stmts = stmts.iter().peekable();
        while let Some(s) = stmts.next() {
            match s {
                IrStmt::Let { dst, value, .. } | IrStmt::Assign { dst, value, .. } => {
                    self.emit_assign_pure(*dst, value, f, indent);
                }
                IrStmt::FieldAssign {
                    base,
                    record,
                    field_idx,
                    value,
                    ..
                } => {
                    let fname = &self.module.record(*record).fields[*field_idx as usize].name;
                    let tmp = self.emit_checked_expr(value, f, indent);
                    if self.is_ptr_param(*base, f) {
                        let _ = writeln!(self.c, "{pad}l_{}->{fname} = {tmp};", base.0);
                    } else {
                        let _ = writeln!(self.c, "{pad}l_{}.{fname} = {tmp};", base.0);
                    }
                }
                IrStmt::SliceLoad {
                    dst,
                    slice,
                    index,
                    unchecked,
                    ..
                } => {
                    let idx_s = self.emit_checked_expr(index, f, indent);
                    if let Ty::FixedArray { len, .. } = f.locals[slice.0 as usize].ty {
                        if let Some(trap) = self.check_trap_code(*unchecked, "LASER_TRAP_BOUNDS") {
                            if !*unchecked || self.opts.force_all_checks {
                                self.checks_emitted += 1;
                            } else {
                                self.checks_elided += 1;
                            }
                            let fail = self.bounds_fail_cond(index, &idx_s, 1, &format!("{len}u"), false);
                            let tr = self.emit_trap_return(trap, f);
                        let _ = writeln!(self.c, "{pad}if ({fail}) {{ {tr} }}");
                        } else {
                            self.checks_elided += 1;
                        }
                        if self.is_ptr_param(*slice, f) {
                            let _ = writeln!(self.c, "{pad}l_{} = l_{}->data[(size_t)({idx_s})];", dst.0, slice.0);
                        } else {
                            let _ = writeln!(self.c, "{pad}l_{} = l_{}.data[(size_t)({idx_s})];", dst.0, slice.0);
                        }
                    } else {
                        if let Some(trap) = self.check_trap_code(*unchecked, "LASER_TRAP_BOUNDS") {
                            if !*unchecked || self.opts.force_all_checks {
                                self.checks_emitted += 1;
                            } else {
                                self.checks_elided += 1;
                            }
                            let fail = self.bounds_fail_cond(index, &idx_s, 1, &format!("l_{}.len", slice.0), false);
                            let tr = self.emit_trap_return(trap, f);
                        let _ = writeln!(self.c, "{pad}if ({fail}) {{ {tr} }}");
                        } else {
                            self.checks_elided += 1;
                        }
                        let _ = writeln!(self.c, "{pad}l_{} = l_{}.ptr[(size_t)({idx_s})];", dst.0, slice.0);
                    }
                }
                IrStmt::SliceStore {
                    slice,
                    index,
                    value,
                    unchecked,
                    ..
                } => {
                    let idx_s = self.emit_checked_expr(index, f, indent);
                    let val_s = self.emit_checked_expr(value, f, indent);
                    if let Ty::FixedArray { len, .. } = f.locals[slice.0 as usize].ty {
                        if let Some(trap) = self.check_trap_code(*unchecked, "LASER_TRAP_BOUNDS") {
                            if !*unchecked || self.opts.force_all_checks {
                                self.checks_emitted += 1;
                            } else {
                                self.checks_elided += 1;
                            }
                            let fail = self.bounds_fail_cond(index, &idx_s, 1, &format!("{len}u"), false);
                            let tr = self.emit_trap_return(trap, f);
                        let _ = writeln!(self.c, "{pad}if ({fail}) {{ {tr} }}");
                        } else {
                            self.checks_elided += 1;
                        }
                        if self.is_ptr_param(*slice, f) {
                            let _ = writeln!(self.c, "{pad}l_{}->data[(size_t)({idx_s})] = {val_s};", slice.0);
                        } else {
                            let _ = writeln!(self.c, "{pad}l_{}.data[(size_t)({idx_s})] = {val_s};", slice.0);
                        }
                    } else {
                        if let Some(trap) = self.check_trap_code(*unchecked, "LASER_TRAP_BOUNDS") {
                            if !*unchecked || self.opts.force_all_checks {
                                self.checks_emitted += 1;
                            } else {
                                self.checks_elided += 1;
                            }
                            let fail = self.bounds_fail_cond(index, &idx_s, 1, &format!("l_{}.len", slice.0), false);
                            let tr = self.emit_trap_return(trap, f);
                        let _ = writeln!(self.c, "{pad}if ({fail}) {{ {tr} }}");
                        } else {
                            self.checks_elided += 1;
                        }
                        let _ = writeln!(self.c, "{pad}l_{}.ptr[(size_t)({idx_s})] = {val_s};", slice.0);
                    }
                }
                IrStmt::SliceTail {
                    dst,
                    slice,
                    off,
                    unchecked,
                    ..
                } => {
                    let off_s = self.emit_checked_expr(off, f, indent);
                    if let Some(trap) = self.check_trap_code(*unchecked, "LASER_TRAP_BOUNDS") {
                        if !*unchecked || self.opts.force_all_checks {
                            self.checks_emitted += 1;
                        } else {
                            self.checks_elided += 1;
                        }
                        let fail = self.bounds_fail_cond(off, &off_s, 0, &format!("l_{}.len", slice.0), true);
                        let tr = self.emit_trap_return(trap, f);
                        let _ = writeln!(self.c, "{pad}if ({fail}) {{ {tr} }}");
                    } else {
                        self.checks_elided += 1;
                    }
                    let dty = c_ty(f.locals[dst.0 as usize].ty, self.module);
                    let _ = writeln!(
                        self.c,
                        "{pad}l_{} = ({dty}){{ (uint32_t)({off_s}) == 0u ? l_{}.ptr : l_{}.ptr + (uint32_t)({off_s}), l_{}.len - (uint32_t)({off_s}) }};",
                        dst.0, slice.0, slice.0, slice.0
                    );
                }
                IrStmt::SliceTake {
                    dst,
                    slice,
                    len,
                    unchecked,
                    ..
                } => {
                    let len_s = self.emit_checked_expr(len, f, indent);
                    if let Some(trap) = self.check_trap_code(*unchecked, "LASER_TRAP_BOUNDS") {
                        if !*unchecked || self.opts.force_all_checks {
                            self.checks_emitted += 1;
                        } else {
                            self.checks_elided += 1;
                        }
                        let fail = self.bounds_fail_cond(len, &len_s, 0, &format!("l_{}.len", slice.0), true);
                        let tr = self.emit_trap_return(trap, f);
                        let _ = writeln!(self.c, "{pad}if ({fail}) {{ {tr} }}");
                    } else {
                        self.checks_elided += 1;
                    }
                    let dty = c_ty(f.locals[dst.0 as usize].ty, self.module);
                    let _ = writeln!(
                        self.c,
                        "{pad}l_{} = ({dty}){{ l_{}.ptr, (uint32_t)({len_s}) }};",
                        dst.0, slice.0
                    );
                }
                IrStmt::FixedAsSlice { dst, array, .. } => {
                    let dty = c_ty(f.locals[dst.0 as usize].ty, self.module);
                    let len = match f.locals[array.0 as usize].ty {
                        Ty::FixedArray { len, .. } => len,
                        _ => 0,
                    };
                    let ptr_expr = if self.is_ptr_param(*array, f) {
                        format!("l_{}->data", array.0)
                    } else {
                        format!("l_{}.data", array.0)
                    };
                    let _ = writeln!(self.c, "{pad}l_{} = ({dty}){{ {ptr_expr}, {len}u }};", dst.0);
                }
                IrStmt::SliceEqAt {
                    dst,
                    slice,
                    index,
                    needle,
                    unchecked,
                    ..
                } => {
                    let idx_s = self.emit_checked_expr(index, f, indent);
                    let nlen = needle.len() as u32;
                    let (len_expr, ptr_expr) = match f.locals[slice.0 as usize].ty {
                        Ty::FixedArray { len, .. } => {
                            let p = if self.is_ptr_param(*slice, f) {
                                format!("l_{}->data", slice.0)
                            } else {
                                format!("l_{}.data", slice.0)
                            };
                            (format!("{len}u"), p)
                        }
                        _ => (format!("l_{}.len", slice.0), format!("l_{}.ptr", slice.0)),
                    };
                    if let Some(trap) = self.check_trap_code(*unchecked, "LASER_TRAP_BOUNDS") {
                        if !*unchecked || self.opts.force_all_checks {
                            self.checks_emitted += 1;
                        } else {
                            self.checks_elided += 1;
                        }
                        let fail = self.bounds_fail_cond(index, &idx_s, nlen, &len_expr, false);
                        let tr = self.emit_trap_return(trap, f);
                        let _ = writeln!(self.c, "{pad}if ({fail}) {{ {tr} }}");
                    } else {
                        self.checks_elided += 1;
                    }
                    let arr_id = self.next_tmp();
                    let bytes_lit: Vec<String> = needle.iter().map(|b| format!("{b}u")).collect();
                    let _ = writeln!(
                        self.c,
                        "{pad}static const uint8_t _ndl_{arr_id}[{nlen}] = {{{}}};",
                        bytes_lit.join(", ")
                    );
                    let _ = writeln!(
                        self.c,
                        "{pad}l_{} = laser_bytes_eq_at({ptr_expr}, (uint32_t)({idx_s}), _ndl_{arr_id}, {nlen}u);",
                        dst.0
                    );
                }
                IrStmt::SliceReadLe {
                    dst,
                    slice,
                    index,
                    width,
                    signed,
                    unchecked,
                    ..
                } => {
                    let idx_s = self.emit_checked_expr(index, f, indent);
                    let (len_expr, ptr_expr) = match f.locals[slice.0 as usize].ty {
                        Ty::FixedArray { len, .. } => {
                            let p = if self.is_ptr_param(*slice, f) {
                                format!("l_{}->data", slice.0)
                            } else {
                                format!("l_{}.data", slice.0)
                            };
                            (format!("{len}u"), p)
                        }
                        _ => (format!("l_{}.len", slice.0), format!("l_{}.ptr", slice.0)),
                    };
                    if let Some(trap) = self.check_trap_code(*unchecked, "LASER_TRAP_BOUNDS") {
                        if !*unchecked || self.opts.force_all_checks {
                            self.checks_emitted += 1;
                        } else {
                            self.checks_elided += 1;
                        }
                        let fail = self.bounds_fail_cond(index, &idx_s, *width as u32, &len_expr, false);
                        let tr = self.emit_trap_return(trap, f);
                        let _ = writeln!(self.c, "{pad}if ({fail}) {{ {tr} }}");
                    } else {
                        self.checks_elided += 1;
                    }
                    let helper = match (*width, *signed) {
                        (2, false) => "laser_read_u16_le",
                        (2, true) => "laser_read_i16_le",
                        (4, false) => "laser_read_u32_le",
                        (4, true) => "laser_read_i32_le",
                        _ => "laser_read_u64_le",
                    };
                    let _ = writeln!(
                        self.c,
                        "{pad}l_{} = {helper}({ptr_expr}, (uint32_t)({idx_s}));",
                        dst.0
                    );
                }
                IrStmt::V128LoadU {
                    dst,
                    slice,
                    index,
                    unchecked,
                    ..
                } => {
                    let idx_s = self.emit_checked_expr(index, f, indent);
                    if let Some(trap) = self.check_trap_code(*unchecked, "LASER_TRAP_BOUNDS") {
                        if !*unchecked || self.opts.force_all_checks {
                            self.checks_emitted += 1;
                        } else {
                            self.checks_elided += 1;
                        }
                        let fail = self.bounds_fail_cond(index, &idx_s, 16, &format!("l_{}.len", slice.0), false);
                        let tr = self.emit_trap_return(trap, f);
                        let _ = writeln!(self.c, "{pad}if ({fail}) {{ {tr} }}");
                    } else {
                        self.checks_elided += 1;
                    }
                    let _ = writeln!(
                        self.c,
                        "{pad}l_{} = laser_v128_load_u(l_{}.ptr, (uint32_t)({idx_s}));",
                        dst.0, slice.0
                    );
                }
                IrStmt::V128Or { dst, lhs, rhs, .. } => {
                    let ls = self.emit_checked_expr(lhs, f, indent);
                    let rs = self.emit_checked_expr(rhs, f, indent);
                    let _ = writeln!(self.c, "{pad}l_{} = laser_v128_or({ls}, {rs});", dst.0);
                }
                IrStmt::V128AllAscii { dst, val, .. } => {
                    let vs = self.emit_checked_expr(val, f, indent);
                    let _ = writeln!(self.c, "{pad}l_{} = laser_v128_all_ascii({vs});", dst.0);
                }
                IrStmt::ArenaNew {
                    dst,
                    elem,
                    budget_bytes,
                    ..
                } => {
                    let b_s = self.emit_checked_expr(budget_bytes, f, indent);
                    let ety = c_ty(*elem, self.module);
                    let _ = writeln!(
                        self.c,
                        "{pad}laser_arena_init(&l_{}, (LaserLayoutDesc){{ (uint32_t)sizeof({ety}), (uint32_t)_Alignof({ety}), NULL }}, (size_t)({b_s}));",
                        dst.0
                    );
                }
                IrStmt::ArenaPush {
                    dst, arena, value, ..
                } => {
                    let vs = self.emit_checked_expr(value, f, indent);
                    let aptr = self.addr_of_local(*arena, f);
                    let ety_ir = value.ty();
                    if ety_ir == Ty::Scalar(ScalarTy::U8) {
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_arena_push_u8({aptr}, (uint8_t)({vs}));", d.0);
                        } else {
                            let _ = writeln!(self.c, "{pad}(void)laser_arena_push_u8({aptr}, (uint8_t)({vs}));");
                        }
                    } else if ety_ir == Ty::Scalar(ScalarTy::U32) {
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_arena_push_u32({aptr}, (uint32_t)({vs}));", d.0);
                        } else {
                            let _ = writeln!(self.c, "{pad}(void)laser_arena_push_u32({aptr}, (uint32_t)({vs}));");
                        }
                    } else {
                        let ety = c_ty(ety_ir, self.module);
                        let tid = self.next_tmp();
                        let _ = writeln!(self.c, "{pad}{ety} _ap_{tid} = {vs};");
                        let _ = writeln!(
                            self.c,
                            "{pad}bool _apo_{tid} = laser_arena_push_sized({aptr}, &_ap_{tid}, (uint32_t)sizeof({ety}));"
                        );
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = _apo_{tid};", d.0);
                        }
                    }
                }
                IrStmt::ArenaClear { arena, .. } => {
                    let aptr = self.addr_of_local(*arena, f);
                    let _ = writeln!(self.c, "{pad}laser_arena_clear({aptr});");
                }
                IrStmt::ArenaFill {
                    dst,
                    arena,
                    count,
                    value,
                    ..
                } => {
                    let cs = self.emit_checked_expr(count, f, indent);
                    let vs = self.emit_checked_expr(value, f, indent);
                    let aptr = self.addr_of_local(*arena, f);
                    let ety_ir = value.ty();
                    if ety_ir == Ty::Scalar(ScalarTy::U8) {
                        if let Some(d) = dst {
                            let _ = writeln!(
                                self.c,
                                "{pad}l_{} = laser_arena_fill_u8({aptr}, (uint32_t)({cs}), (uint8_t)({vs}));",
                                d.0
                            );
                        } else {
                            let _ = writeln!(
                                self.c,
                                "{pad}(void)laser_arena_fill_u8({aptr}, (uint32_t)({cs}), (uint8_t)({vs}));"
                            );
                        }
                    } else if ety_ir == Ty::Scalar(ScalarTy::U32) {
                        if let Some(d) = dst {
                            let _ = writeln!(
                                self.c,
                                "{pad}l_{} = laser_arena_fill_u32({aptr}, (uint32_t)({cs}), (uint32_t)({vs}));",
                                d.0
                            );
                        } else {
                            let _ = writeln!(
                                self.c,
                                "{pad}(void)laser_arena_fill_u32({aptr}, (uint32_t)({cs}), (uint32_t)({vs}));"
                            );
                        }
                    } else {
                        let ety = c_ty(ety_ir, self.module);
                        let tid = self.next_tmp();
                        let _ = writeln!(self.c, "{pad}{ety} _af_{tid} = {vs};");
                        let _ = writeln!(
                            self.c,
                            "{pad}bool _afo_{tid} = laser_arena_fill_sized({aptr}, (uint32_t)({cs}), &_af_{tid}, (uint32_t)sizeof({ety}));"
                        );
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = _afo_{tid};", d.0);
                        }
                    }
                }
                IrStmt::ArenaGet {
                    dst,
                    arena,
                    index,
                    unchecked,
                    ..
                } => {
                    let idx_s = self.emit_checked_expr(index, f, indent);
                    let arena_ptr = if self.is_ptr_param(*arena, f) {
                        format!("l_{}", arena.0)
                    } else {
                        format!("&l_{}", arena.0)
                    };
                    let arena_len = if self.is_ptr_param(*arena, f) {
                        format!("l_{}->len", arena.0)
                    } else {
                        format!("l_{}.len", arena.0)
                    };
                    if let Some(trap) = self.check_trap_code(*unchecked, "LASER_TRAP_BOUNDS") {
                        if !*unchecked || self.opts.force_all_checks {
                            self.checks_emitted += 1;
                        } else {
                            self.checks_elided += 1;
                        }
                        let fail = self.bounds_fail_cond(index, &idx_s, 1, &arena_len, false);
                        let tr = self.emit_trap_return(trap, f);
                        let _ = writeln!(self.c, "{pad}if ({fail}) {{ {tr} }}");
                    } else {
                        self.checks_elided += 1;
                    }
                    let dty = f.locals[dst.0 as usize].ty;
                    if dty == Ty::Scalar(ScalarTy::U8) {
                        let _ = writeln!(
                            self.c,
                            "{pad}l_{} = laser_arena_get_u8({arena_ptr}, (uint32_t)({idx_s}));",
                            dst.0
                        );
                    } else if dty == Ty::Scalar(ScalarTy::U32) {
                        let _ = writeln!(
                            self.c,
                            "{pad}l_{} = laser_arena_get_u32({arena_ptr}, (uint32_t)({idx_s}));",
                            dst.0
                        );
                    } else {
                        // Static-stride direct slot read (`LLP 0027.000` Step 12.0b): bounds are
                        // already checked above (or Lean-proved!) and `sizeof({ety})` is an exact
                        // multiple of `_Alignof({ety})`, avoiding dynamic stride + redundant check.
                        let ety = c_ty(dty, self.module);
                        let _ = writeln!(
                            self.c,
                            "{pad}memcpy(&l_{}, laser_arena_buf_const({arena_ptr}) + (size_t)((uint32_t)({idx_s})) * sizeof({ety}), sizeof({ety}));",
                            dst.0
                        );
                    }
                }
                IrStmt::ArenaSet {
                    arena,
                    index,
                    value,
                    unchecked,
                    ..
                } => {
                    let idx_s = self.emit_checked_expr(index, f, indent);
                    let vs = self.emit_checked_expr(value, f, indent);
                    let aptr = self.addr_of_local(*arena, f);
                    let alen = if self.is_ptr_param(*arena, f) {
                        format!("l_{}->len", arena.0)
                    } else {
                        format!("l_{}.len", arena.0)
                    };
                    if let Some(trap) = self.check_trap_code(*unchecked, "LASER_TRAP_BOUNDS") {
                        if !*unchecked || self.opts.force_all_checks {
                            self.checks_emitted += 1;
                        } else {
                            self.checks_elided += 1;
                        }
                        let fail = self.bounds_fail_cond(index, &idx_s, 1, &alen, false);
                        let tr = self.emit_trap_return(trap, f);
                        let _ = writeln!(self.c, "{pad}if ({fail}) {{ {tr} }}");
                    } else {
                        self.checks_elided += 1;
                    }
                    let ety_ir = value.ty();
                    if ety_ir == Ty::Scalar(ScalarTy::U8) {
                        let _ = writeln!(
                            self.c,
                            "{pad}laser_arena_buf({aptr})[(uint32_t)({idx_s})] = (uint8_t)({vs});"
                        );
                    } else if ety_ir == Ty::Scalar(ScalarTy::U32) {
                        let tid = self.next_tmp();
                        let _ = writeln!(self.c, "{pad}uint32_t _asv_{tid} = (uint32_t)({vs});");
                        let _ = writeln!(
                            self.c,
                            "{pad}memcpy(laser_arena_buf({aptr}) + (size_t)((uint32_t)({idx_s})) * 4u, &_asv_{tid}, 4u);"
                        );
                    } else {
                        // Static-stride direct slot write (`LLP 0027.000` Step 12.0b).
                        let ety = c_ty(ety_ir, self.module);
                        let tid = self.next_tmp();
                        let _ = writeln!(self.c, "{pad}{ety} _asv_{tid} = {vs};");
                        let _ = writeln!(
                            self.c,
                            "{pad}memcpy(laser_arena_buf({aptr}) + (size_t)((uint32_t)({idx_s})) * sizeof({ety}), &_asv_{tid}, sizeof({ety}));"
                        );
                    }
                }
                IrStmt::PoolNew { dst, elem, cap, .. } => {
                    let cap_s = self.emit_checked_expr(cap, f, indent);
                    let ety = self.module.record(*elem).name.clone();
                    let _ = writeln!(
                        self.c,
                        "{pad}(void)laser_pool_init(&l_{}, (LaserLayoutDesc){{ (uint32_t)sizeof({ety}), (uint32_t)_Alignof({ety}), NULL }}, (uint32_t)({cap_s}));",
                        dst.0
                    );
                }
                IrStmt::PoolInsert {
                    dst, pool, value, ..
                } => {
                    let vs = self.emit_checked_expr(value, f, indent);
                    let pptr = self.addr_of_local(*pool, f);
                    let ety = c_ty(value.ty(), self.module);
                    let tid = self.next_tmp();
                    let _ = writeln!(self.c, "{pad}{ety} _piv_{tid} = {vs};");
                    let _ = writeln!(
                        self.c,
                        "{pad}if (!laser_pool_insert({pptr}, &_piv_{tid}, &l_{})) {{ l_{}.idx = UINT32_MAX; l_{}.gen = 0u; }}",
                        dst.0, dst.0, dst.0
                    );
                }
                IrStmt::PoolGet {
                    dst, pool, handle, ..
                } => {
                    let hs = self.emit_checked_expr(handle, f, indent);
                    let pptr = self.addr_of_local(*pool, f);
                    let ety = c_ty(f.locals[dst.0 as usize].ty, self.module);
                    let tid = self.next_tmp();
                    self.checks_emitted += 1;
                    let _ = writeln!(
                        self.c,
                        "{pad}void *_pg_{tid} = laser_pool_get_mut({pptr}, {hs});"
                    );
                    let tr = self.emit_trap_return("LASER_TRAP_BOUNDS", f);
                    let _ = writeln!(self.c, "{pad}if (_pg_{tid} == NULL) {{ {tr} }}");
                    let _ = writeln!(self.c, "{pad}memcpy(&l_{}, _pg_{tid}, sizeof({ety}));", dst.0);
                }
                IrStmt::PoolUpdate {
                    pool,
                    handle,
                    value,
                    ..
                } => {
                    let hs = self.emit_checked_expr(handle, f, indent);
                    let vs = self.emit_checked_expr(value, f, indent);
                    let pptr = self.addr_of_local(*pool, f);
                    let ety = c_ty(value.ty(), self.module);
                    let tid = self.next_tmp();
                    self.checks_emitted += 1;
                    let _ = writeln!(
                        self.c,
                        "{pad}void *_pu_{tid} = laser_pool_get_mut({pptr}, {hs});"
                    );
                    let tr = self.emit_trap_return("LASER_TRAP_BOUNDS", f);
                    let _ = writeln!(self.c, "{pad}if (_pu_{tid} == NULL) {{ {tr} }}");
                    let _ = writeln!(self.c, "{pad}{ety} _puv_{tid} = {vs};");
                    let _ = writeln!(self.c, "{pad}memcpy(_pu_{tid}, &_puv_{tid}, sizeof({ety}));");
                }
                IrStmt::PoolRemove {
                    dst, pool, handle, ..
                } => {
                    let hs = self.emit_checked_expr(handle, f, indent);
                    let pptr = self.addr_of_local(*pool, f);
                    if let Some(d) = dst {
                        let _ = writeln!(
                            self.c,
                            "{pad}l_{} = laser_pool_remove({pptr}, {hs});",
                            d.0
                        );
                    } else {
                        let _ = writeln!(self.c, "{pad}(void)laser_pool_remove({pptr}, {hs});");
                    }
                }
                IrStmt::PoolIsLive {
                    dst, pool, handle, ..
                } => {
                    let hs = self.emit_checked_expr(handle, f, indent);
                    let pptr = self.addr_of_local(*pool, f);
                    let _ = writeln!(
                        self.c,
                        "{pad}l_{} = (laser_pool_get_mut({pptr}, {hs}) != NULL);",
                        dst.0
                    );
                }
                IrStmt::If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } => {
                    let cond_s = self.emit_checked_expr(cond, f, indent);
                    let cond_trim = cond_s.strip_prefix('(').and_then(|s| s.strip_suffix(')')).unwrap_or(&cond_s);
                    let _ = writeln!(self.c, "{pad}if ({cond_trim}) {{");
                    self.emit_stmts(then_body, f, indent + 1);
                    if !else_body.is_empty() {
                        let _ = writeln!(self.c, "{pad}}} else {{");
                        self.emit_stmts(else_body, f, indent + 1);
                    }
                    let _ = writeln!(self.c, "{pad}}}");
                }
                IrStmt::ForCounted {
                    iv,
                    start,
                    end,
                    body,
                    ..
                } => {
                    let s_s = self.emit_checked_expr(start, f, indent);
                    let e_s = self.emit_checked_expr(end, f, indent);
                    let iv_cty = c_ty(f.locals[iv.0 as usize].ty, self.module);
                    let end_tmp = self.next_tmp();
                    let _ = writeln!(self.c, "{pad}{iv_cty} _end_{end_tmp} = ({iv_cty})({e_s});");
                    let _ = writeln!(
                        self.c,
                        "{pad}for (l_{} = ({iv_cty})({s_s}); l_{} < _end_{end_tmp}; l_{}++) {{",
                        iv.0, iv.0, iv.0
                    );
                    self.emit_stmts(body, f, indent + 1);
                    let _ = writeln!(self.c, "{pad}}}");
                }
                IrStmt::While { cond, body, .. } => {
                    // Evaluate `cond` inside the loop so checked-arith / short-circuit temps
                    // re-execute cleanly on EVERY iteration (`LLP 0018.000 §1.1`).
                    let _ = writeln!(self.c, "{pad}while (1) {{");
                    let cond_s = self.emit_checked_expr(cond, f, indent + 1);
                    let _ = writeln!(self.c, "{pad}    if (!({cond_s})) break;");
                    self.emit_stmts(body, f, indent + 1);
                    let _ = writeln!(self.c, "{pad}}}");
                }
                IrStmt::WithLock { body, .. } => {
                    let _ = writeln!(self.c, "{pad}{{");
                    self.emit_stmts(body, f, indent + 1);
                    let _ = writeln!(self.c, "{pad}}}");
                }
                IrStmt::Match {
                    scrutinee,
                    sum,
                    arms,
                    ..
                } => {
                    let sc = self.emit_checked_expr(scrutinee, f, indent);
                    let stmp = self.next_tmp();
                    let sdef = self.module.sum(*sum);
                    let _ = writeln!(self.c, "{pad}{} _ms_{stmp} = {sc};", sdef.name);
                    let _ = writeln!(self.c, "{pad}switch (_ms_{stmp}.tag) {{");
                    for arm in arms {
                        if let Some(tag) = arm.variant {
                            let _ = writeln!(self.c, "{pad}case {tag}u: {{");
                            let vdef = &sdef.variants[tag as usize];
                            for (bi, &bid) in arm.bindings.iter().enumerate() {
                                if let Some((fname, _)) = vdef.fields.get(bi) {
                                    let _ = writeln!(
                                        self.c,
                                        "{pad}    l_{} = _ms_{stmp}.u.v_{tag}.{fname};",
                                        bid.0
                                    );
                                }
                            }
                        } else {
                            let _ = writeln!(self.c, "{pad}default: {{");
                        }
                        self.emit_stmts(&arm.body, f, indent + 1);
                        let _ = writeln!(self.c, "{pad}    break;");
                        let _ = writeln!(self.c, "{pad}}}");
                    }
                    let _ = writeln!(self.c, "{pad}}}");
                }
                IrStmt::SwitchInt {
                    scrutinee,
                    arms,
                    default,
                    ..
                } => {
                    let sc = self.emit_checked_expr(scrutinee, f, indent);
                    let _ = writeln!(self.c, "{pad}switch ({sc}) {{");
                    for arm in arms {
                        for &v in &arm.values {
                            match scrutinee.ty() {
                                Ty::Scalar(ScalarTy::U64 | ScalarTy::Usize) => {
                                    let _ = writeln!(self.c, "{pad}case UINT64_C({v}):");
                                }
                                Ty::Scalar(ScalarTy::I64) => {
                                    let _ = writeln!(self.c, "{pad}case INT64_C({v}):");
                                }
                                Ty::Scalar(ScalarTy::U32 | ScalarTy::U8) => {
                                    let _ = writeln!(self.c, "{pad}case {v}u:");
                                }
                                _ => {
                                    let _ = writeln!(self.c, "{pad}case {v}:");
                                }
                            }
                        }
                        let _ = writeln!(self.c, "{pad}{{");
                        self.emit_stmts(&arm.body, f, indent + 1);
                        let _ = writeln!(self.c, "{pad}    break;");
                        let _ = writeln!(self.c, "{pad}}}");
                    }
                    let _ = writeln!(self.c, "{pad}default: {{");
                    self.emit_stmts(default, f, indent + 1);
                    let _ = writeln!(self.c, "{pad}    break;");
                    let _ = writeln!(self.c, "{pad}}}");
                    let _ = writeln!(self.c, "{pad}}}");
                }
                IrStmt::Call {
                    dst,
                    callee,
                    args,
                    on_err_drops,
                    requires_unchecked,
                    ..
                } => {
                    let cf = self.module.func(*callee);
                    let mut cargs = Vec::new();
                    let mut cvals_by_val = Vec::new();
                    let mut clens = Vec::new();
                    for (idx, (_, a)) in args.iter().enumerate() {
                        let passing = cf
                            .params
                            .get(idx)
                            .map(|pid| {
                                let pl = &cf.locals[pid.0 as usize];
                                c_param_passing(pl.ty, pl.mode, &self.module.records)
                            })
                            .unwrap_or(ParamPassing::ByVal);
                        // Evaluate each call arg ONCE so call-site `requires:` guards never double-eval!
                        let carg = self.emit_call_arg(a, passing, f, indent);
                        let (val_expr, len_expr) = match passing {
                            ParamPassing::ByVal => {
                                let tid = self.next_tmp();
                                let cty = c_ty(a.ty(), self.module);
                                let _ = writeln!(self.c, "{pad}{cty} _ca_{tid} = {carg};");
                                let le = match a.ty() {
                                    Ty::Slice { .. } | Ty::SlabView(_) => Some(format!("_ca_{tid}.len")),
                                    Ty::FixedArray { len, .. } => Some(format!("{len}u")),
                                    _ => None,
                                };
                                cargs.push(format!("_ca_{tid}"));
                                (format!("_ca_{tid}"), le)
                            }
                            ParamPassing::ConstPtr | ParamPassing::MutPtr => {
                                let le = match a.ty() {
                                    Ty::FixedArray { len, .. } => Some(format!("{len}u")),
                                    Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_) => {
                                        Some(format!("({carg})->len"))
                                    }
                                    _ => None,
                                };
                                cargs.push(carg.clone());
                                (format!("(*({carg}))"), le)
                            }
                        };
                        cvals_by_val.push(val_expr);
                        clens.push(len_expr);
                    }
                    // Modular call-site `requires:` guard (`LLP 0019.000 §1.2`) — ISO C11 UB-free,
                    // runs BEFORE callee and cleans up `on_err_drops` on failure!
                    if !cf.requires.is_empty() {
                        if let Some(trap) = self.check_trap_code(*requires_unchecked, "LASER_TRAP_CONTRACT") {
                            for req in &cf.requires {
                                let ok_id = self.next_tmp();
                                let ok_var = format!("_cok_{ok_id}");
                                let _ = writeln!(self.c, "{pad}bool {ok_var} = true;");
                                let cond = self.emit_contract_expr_checked(
                                    req,
                                    f,
                                    Some((&cf.params, &cvals_by_val, &clens)),
                                    &ok_var,
                                    indent,
                                );
                                let _ = writeln!(self.c, "{pad}if (!{ok_var} || !({cond})) {{");
                                self.emit_error_return(on_err_drops, trap, f, &format!("{pad}    "));
                                let _ = writeln!(self.c, "{pad}}}");
                            }
                        }
                    }
                    self.emit_clear_moved_containers(args, f, &pad);
                    if let Some(d) = dst {
                        cargs.push(format!("&l_{}", d.0));
                    }
                    let st = self.next_tmp();
                    let pfx = &self.opts.symbol_prefix;
                    let _ = writeln!(
                        self.c,
                        "{pad}uint32_t _st_{st} = {pfx}{}({});",
                        cf.name,
                        cargs.join(", ")
                    );
                    self.emit_call_error(st, on_err_drops, f, &pad);
                }
                IrStmt::BuiltinCall {
                    dst,
                    name,
                    args,
                    on_err_drops,
                    requires_unchecked,
                    ..
                } => {
                    if let Some(target_fn) = name.strip_prefix("__modcall_") {
                        let imp_opt = self.module.imported_fns.iter().find(|im| im.name == target_fn);
                        let mut cargs = Vec::new();
                        let mut cvals_by_val = Vec::new();
                        let mut clens = Vec::new();
                        for (idx, (_, a)) in args.iter().enumerate() {
                            let passing = imp_opt
                                .and_then(|im| im.params.get(idx))
                                .map(|(_, m, t, _)| c_param_passing(*t, *m, &self.module.records))
                                .unwrap_or(ParamPassing::ByVal);
                            let carg = self.emit_call_arg(a, passing, f, indent);
                            let (val_expr, len_expr) = match passing {
                                ParamPassing::ByVal => {
                                    let tid = self.next_tmp();
                                    let cty = c_ty(a.ty(), self.module);
                                    let _ = writeln!(self.c, "{pad}{cty} _ca_{tid} = {carg};");
                                    let le = match a.ty() {
                                        Ty::Slice { .. } | Ty::SlabView(_) => Some(format!("_ca_{tid}.len")),
                                        Ty::FixedArray { len, .. } => Some(format!("{len}u")),
                                        _ => None,
                                    };
                                    cargs.push(format!("_ca_{tid}"));
                                    (format!("_ca_{tid}"), le)
                                }
                                ParamPassing::ConstPtr | ParamPassing::MutPtr => {
                                    let le = match a.ty() {
                                        Ty::FixedArray { len, .. } => Some(format!("{len}u")),
                                        Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_) => {
                                            Some(format!("({carg})->len"))
                                        }
                                        _ => None,
                                    };
                                    cargs.push(carg.clone());
                                    (format!("(*({carg}))"), le)
                                }
                            };
                            cvals_by_val.push(val_expr);
                            clens.push(len_expr);
                        }
                        if let Some(im) = imp_opt {
                            if !im.requires.is_empty() {
                                if let Some(trap) = self.check_trap_code(*requires_unchecked, "LASER_TRAP_CONTRACT") {
                                    let pids: Vec<LocalId> = (0..im.params.len() as u32).map(LocalId).collect();
                                    for req in &im.requires {
                                        let ok_id = self.next_tmp();
                                        let ok_var = format!("_cok_{ok_id}");
                                        let _ = writeln!(self.c, "{pad}bool {ok_var} = true;");
                                        let cond = self.emit_contract_expr_checked(
                                            req,
                                            f,
                                            Some((&pids, &cvals_by_val, &clens)),
                                            &ok_var,
                                            indent,
                                        );
                                        let _ = writeln!(self.c, "{pad}if (!{ok_var} || !({cond})) {{");
                                        self.emit_error_return(on_err_drops, trap, f, &format!("{pad}    "));
                                        let _ = writeln!(self.c, "{pad}}}");
                                    }
                                }
                            }
                        }
                        self.emit_clear_moved_containers(args, f, &pad);
                        if let Some(d) = dst {
                            cargs.push(format!("&l_{}", d.0));
                        }
                        let st = self.next_tmp();
                        let pfx = &self.opts.symbol_prefix;
                        let _ = writeln!(
                            self.c,
                            "{pad}uint32_t _st_{st} = {pfx}{target_fn}({});",
                            cargs.join(", ")
                        );
                        self.emit_call_error(st, on_err_drops, f, &pad);
                    } else if name == "ctz32" && args.len() == 1 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_ctz32((uint32_t)({a}));", d.0);
                        }
                    } else if name == "ctz64" && args.len() == 1 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_ctz64((uint64_t)({a}));", d.0);
                        }
                    } else if name == "v128_splat_u8" && args.len() == 1 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_v128_splat_u8((uint8_t)({a}));", d.0);
                        }
                    } else if name == "v128_splat_u16_le" && args.len() == 1 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_v128_splat_u16_le((uint16_t)({a}));", d.0);
                        }
                    } else if name == "v128_and" && args.len() == 2 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        let b = self.emit_checked_expr(&args[1].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_v128_and({a}, {b});", d.0);
                        }
                    } else if name == "v128_cmpeq_u8" && args.len() == 2 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        let b = self.emit_checked_expr(&args[1].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_v128_cmpeq_u8({a}, {b});", d.0);
                        }
                    } else if name == "v128_cmpeq_u16_le" && args.len() == 2 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        let b = self.emit_checked_expr(&args[1].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_v128_cmpeq_u16_le({a}, {b});", d.0);
                        }
                    } else if name == "v128_le_u8" && args.len() == 2 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        let b = self.emit_checked_expr(&args[1].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_v128_le_u8({a}, {b});", d.0);
                        }
                    } else if name == "v128_zext_lo_u8_u16" && args.len() == 1 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_v128_zext_lo_u8_u16({a});", d.0);
                        }
                    } else if name == "v128_zext_hi_u8_u16" && args.len() == 1 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_v128_zext_hi_u8_u16({a});", d.0);
                        }
                    } else if name == "v128_all_highbit" && args.len() == 1 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_v128_all_highbit({a});", d.0);
                        }
                    } else if name == "v128_first_msb_u8" && args.len() == 1 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_v128_first_msb_u8({a});", d.0);
                        }
                    } else if name == "f64_to_bits" && args.len() == 1 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_f64_to_bits({a});", d.0);
                        }
                    } else if name == "f64_from_bits" && args.len() == 1 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_f64_from_bits({a});", d.0);
                        }
                    } else if name == "f64_to_js_i32" && args.len() == 1 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_f64_to_js_i32({a});", d.0);
                        }
                    } else if name == "i32_to_f64" && args.len() == 1 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = (double)({a});", d.0);
                        }
                    } else if name == "u32_to_f64" && args.len() == 1 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = (double)({a});", d.0);
                        }
                    } else if name == "f64_fmod" && args.len() == 2 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        let b = self.emit_checked_expr(&args[1].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_f64_fmod({a}, {b});", d.0);
                        }
                    }
                }
                IrStmt::DropLocal { local, .. } => {
                    // Only defer a contiguous DropLocal run immediately preceding Fail.
                    // Returns, breaks, continues, scope exits, and moves flush inline in order.
                    drops.push(*local);
                    if !matches!(stmts.peek(), Some(IrStmt::DropLocal { .. } | IrStmt::Fail { .. })) {
                        self.emit_explicit_drops(&drops, f, indent);
                        drops.clear();
                    }
                }
                IrStmt::Return { value, .. } => {
                    if let Some(v) = value {
                        let vs = self.emit_checked_expr(v, f, indent);
                        let _ = writeln!(self.c, "{pad}*out_ret = {vs};");
                    }
                    let _ = writeln!(self.c, "{pad}return LASER_OK;");
                }
                IrStmt::Fail { value, .. } => {
                    if let PureExpr::SumLit { variant, .. } = value {
                        self.emit_error_return(&drops, format_args!("LASER_FAIL + {variant}u"), f, &pad);
                    } else {
                        self.emit_error_return(&drops, "LASER_FAIL", f, &pad);
                    }
                    drops.clear();
                }
                IrStmt::Break(_) => {
                    let _ = writeln!(self.c, "{pad}break;");
                }
                IrStmt::Continue(_) => {
                    let _ = writeln!(self.c, "{pad}continue;");
                }
                _ => {}
            }
        }
    }
}
