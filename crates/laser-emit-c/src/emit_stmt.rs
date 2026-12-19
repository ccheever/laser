//! Statement-level ISO C11 lowering (`CEmitter::emit_stmts`, `LLP 0020.000 §1.1`).
//! Split out of `emit.rs` to keep every source file cleanly under 1,050 LOC.

use std::fmt::Write as _;

use laser_ir::*;

use crate::emit::CEmitter;
use crate::ffi::c_ty;
use crate::names::{c_field, c_payload};
use crate::param_passing::{c_param_passing, ParamPassing};

impl<'a> CEmitter<'a> {
    // @ref LLP 0044.008#commit-empty-descriptors — the slot and
    // ordinary local paths use exactly the same layout and budget.
    pub(crate) fn init_arena(&mut self, pad: &str, place: &str, elem: Ty, budget: &str) {
        let ety = c_ty(elem, self.module);
        let _ = writeln!(
            self.c,
            "{pad}laser_arena_init(&{place}, (LaserLayoutDesc){{ (uint32_t)sizeof({ety}), (uint32_t)_Alignof({ety}), NULL }}, (size_t)({budget}));"
        );
    }

    // @ref LLP 0035.001#borrowed-rows — a writable slice may be lent
    // read-only. C has distinct struct types even though the element
    // pointer can gain const. Use the already evaluated argument once.
    fn value_argument(&self, tid: u32, actual: Ty, formal: Option<Ty>) -> String {
        let value = format!("_ca_{tid}");
        if let Some(ty @ Ty::Slice { writable: false, .. }) = formal {
            if matches!(actual, Ty::Slice { writable: true, .. }) && ty.consistent_with(actual) {
                let ct = c_ty(ty, self.module);
                return format!("(({ct}){{ {value}.ptr, {value}.len }})");
            }
        }
        value
    }

    fn is_droppable_local(&self, local: LocalId, f: &IrFunction) -> bool {
        !self.is_ptr_param(local, f)
            && self
                .module
                .type_defs()
                .has_droppable_storage(f.locals[local.0 as usize].ty)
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

    // @ref LLP 0049.016.005#revision — attach the directive to the call
    // alone. Neither an extern declaration nor a module-wide hint selects
    // this particular edge through the grouped bitcode round trip.
    fn status_call(
        &mut self,
        caller: &IrFunction,
        target: Option<(&str, &str)>,
        symbol: &str,
        args: &[String],
        st: u32,
        pad: &str,
    ) {
        let mut attribute = "uint32_t ";
        if !self.opts.inline_edges.is_empty() && let Some((module, name)) = target {
            let edge = [format!("{}.{}", self.module.name, caller.name), format!("{module}.{name}")];
            if self.opts.inline_edges.contains(&edge) {
                *self.inline_sites.entry(edge).or_default() += 1;
                let _ = writeln!(self.c, "{pad}uint32_t _st_{st};");
                attribute = "[[clang::always_inline]] ";
            }
        }
        let _ = writeln!(self.c, "{pad}{attribute}_st_{st} = {symbol}({});", args.join(", "));
    }

    fn emit_call_error(&mut self, st: u32, drops: &[LocalId], f: &IrFunction, pad: &str) {
        let _ = writeln!(self.c, "{pad}if (_st_{st} != LASER_OK) {{");
        self.emit_error_return(drops, format_args!("_st_{st}"), f, &format!("{pad}    "));
        let _ = writeln!(self.c, "{pad}}}");
    }

    /// Clear caller-owned `AffineRaii` storage slots (bare `Arena`/`Pool` OR nested `Record`/`Sum`)
    /// immediately before transferring ownership by value to a callee (`ParamMode::Move`) so a
    /// later `_laser_trap:` in the caller can NEVER double-free transferred heap pointers
    /// (`LLP 0027.000` Step 12.0a, `LLP 0031.000` Step 16.2).
    fn emit_clear_moved_containers(
        &mut self,
        args: &[(laser_syntax::ParamMode, PureExpr)],
        f: &IrFunction,
        pad: &str,
    ) {
        for (mode, a) in args {
            if *mode == laser_syntax::ParamMode::Move {
                self.clear_transferred(a, f, pad);
            }
        }
    }

    // @ref LLP 0043#break-in-a-match-arm — a switch intercepts C break.
    // A source loop owns one exit, even when its body has two guarded copies.
    fn emit_loop(&mut self, pad: &str, emit: impl FnOnce(&mut Self)) {
        let outer_switch = std::mem::take(&mut self.inside_switch);
        let outer_exit = self.loop_exit.take();
        emit(self);
        if let Some(label) = self.loop_exit {
            let _ = writeln!(self.c, "{pad}_loop_exit_{label}: ;");
        }
        self.loop_exit = outer_exit;
        self.inside_switch = outer_switch;
    }

    pub(crate) fn emit_stmts(&mut self, stmts: &[IrStmt], f: &IrFunction, indent: usize) {
        let pad = "    ".repeat(indent);
        let mut drops = Vec::new();
        let mut stmts = stmts.iter().peekable();
        while let Some(s) = stmts.next() {
            match s {
                IrStmt::Let { dst, value, .. } | IrStmt::Assign { dst, value, .. } => {
                    if self.walk_for(f).is_some_and(|w| w.advances(f, s)) {
                        self.observe_row(f, &pad);
                    }
                    self.emit_assign_pure(*dst, value, f, indent);
                    self.clear_transferred(value, f, &pad);
                }
                IrStmt::FieldAssign {
                    base,
                    record,
                    nested,
                    field_idx,
                    value,
                    ..
                } => {
                    let mut fname =
                        c_field(self.module.record(*record), *field_idx as usize).into_owned();
                    for &(parent, i) in nested {
                        fname.push('.');
                        fname.push_str(&c_field(self.module.record(parent), i as usize));
                    }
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
                    site_id,
                    unchecked,
                    ..
                } => {
                    let (idx_s, trap_code) =
                        self.access_index(index, *site_id, *unchecked, f, indent);
                    if let Ty::FixedArray { len, .. } | Ty::FixedRows { len, .. } =
                        f.locals[slice.0 as usize].ty
                    {
                        if let Some(trap) = trap_code {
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
                        if let Some(trap) = trap_code {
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
                    site_id,
                    unchecked,
                    ..
                } => {
                    let (idx_s, trap_code) = self.access_index(index, *site_id, *unchecked, f, indent);
                    let val_s = self.emit_checked_expr(value, f, indent);
                    // @ref LLP 0036.003#revised-boundary — check the full index
                    // and the independent cursor even on a Lean-approved store.
                    if self.output_slot(f) == Some(*slice) {
                        self.checks_emitted += 1;
                        let _ = writeln!(self.c, "{pad}{{");
                        let _ = writeln!(self.c, "{pad}    uint64_t index = (uint64_t)({idx_s});");
                        let _ = writeln!(self.c, "{pad}    uint64_t value = (uint64_t)({val_s});");
                        let _ = writeln!(self.c, "{pad}    if (index >= laser_output.len) return LASER_TRAP_BOUNDS;");
                        let _ = writeln!(self.c, "{pad}    if (index != laser_written) return LASER_TRAP_CONTRACT;");
                        let _ = writeln!(self.c, "{pad}    laser_output.ptr[laser_written] = value;");
                        let _ = writeln!(self.c, "{pad}    ++laser_written;");
                        let _ = writeln!(self.c, "{pad}}}");
                        continue;
                    }
                    if let Ty::FixedArray { len, .. } | Ty::FixedRows { len, .. } =
                        f.locals[slice.0 as usize].ty
                    {
                        if let Some(trap) = trap_code {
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
                        if let Some(trap) = trap_code {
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
                IrStmt::ArenaAsSlice {
                    dst,
                    arena,
                    writable,
                    ..
                } => {
                    let dty = c_ty(f.locals[dst.0 as usize].ty, self.module);
                    let base = if *writable {
                        "laser_arena_buf"
                    } else {
                        "laser_arena_buf_const"
                    };
                    let _ = writeln!(
                        self.c,
                        "{pad}l_{} = ({dty}){{ {base}(&l_{}), l_{}.len }};",
                        dst.0, arena.0, arena.0
                    );
                }
                IrStmt::FixedAsSlice {
                    dst, array, field, ..
                } => {
                    let Some(len) = s.fixed_view_len(&f.locals, &self.module.records) else {
                        self.unbound = Some("invalid fixed storage projection".into());
                        continue;
                    };
                    let dty = c_ty(f.locals[dst.0 as usize].ty, self.module);
                    let op = if self.is_ptr_param(*array, f) {
                        "->"
                    } else {
                        "."
                    };
                    let mut ptr_expr = format!("l_{}{op}", array.0);
                    if let (Some(i), Ty::Record(id)) = (field, f.locals[array.0 as usize].ty) {
                        ptr_expr.push_str(&c_field(self.module.record(id), *i as usize));
                        ptr_expr.push('.');
                    }
                    ptr_expr.push_str("data");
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
                        let fail = self.bounds_fail_cond(index, &idx_s, nlen, &len_expr, nlen == 0);
                        let tr = self.emit_trap_return(trap, f);
                        let _ = writeln!(self.c, "{pad}if ({fail}) {{ {tr} }}");
                    } else {
                        self.checks_elided += 1;
                    }
                    // @ref LLP 0041.005#checked-windows — even a null empty slice
                    // must not form a pointer or declare a zero-sized C array.
                    if needle.is_empty() {
                        let _ = writeln!(self.c, "{pad}l_{} = true;", dst.0);
                        continue;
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
                    width,
                    unchecked,
                    ..
                } => {
                    let idx_s = self.emit_checked_expr(index, f, indent);
                    let w = *width as u32;
                    let helper = if *width == 32 { "laser_v256_load_u" } else { "laser_v128_load_u" };
                    if let Some(trap) = self.check_trap_code(*unchecked, "LASER_TRAP_BOUNDS") {
                        if !*unchecked || self.opts.force_all_checks {
                            self.checks_emitted += 1;
                        } else {
                            self.checks_elided += 1;
                        }
                        let fail = self.bounds_fail_cond(index, &idx_s, w, &format!("l_{}.len", slice.0), false);
                        let tr = self.emit_trap_return(trap, f);
                        let _ = writeln!(self.c, "{pad}if ({fail}) {{ {tr} }}");
                    } else {
                        self.checks_elided += 1;
                    }
                    let _ = writeln!(
                        self.c,
                        "{pad}l_{} = {helper}(l_{}.ptr, (uint32_t)({idx_s}));",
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
                    self.init_arena(&pad, &format!("l_{}", dst.0), *elem, &b_s);
                }
                IrStmt::ArenaPush {
                    dst, arena, value, ..
                } => {
                    let vs = self.emit_checked_expr(value, f, indent);
                    let aptr = self.addr_of_local(*arena, f);
                    let ety_ir = value.ty();
                    if self.page_constructor.is_some() {
                        let ety = c_ty(ety_ir, self.module);
                        let tid = self.next_tmp();
                        let _ = writeln!(self.c, "{pad}{ety} _ap_{tid} = {vs};");
                        let assign = dst.map_or_else(|| "(void)".into(), |d| format!("l_{} = ", d.0));
                        let _ = writeln!(self.c, "{pad}{assign}laser_page_push({aptr}, &_ap_{tid}, sizeof({ety}));");
                    } else if ety_ir == Ty::Scalar(ScalarTy::U8) {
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
                IrStmt::ArenaPop { dst, arena, .. } => {
                    let aptr = self.addr_of_local(*arena, f);
                    if self.page_constructor.is_some() {
                        let _ = writeln!(self.c, "{pad}l_{} = laser_page_pop({aptr});", dst.0);
                    } else {
                        // Construction only admits Copy elements. A normal arena retains capacity.
                        let _ = writeln!(self.c, "{pad}l_{} = ({aptr})->len != 0;", dst.0);
                        let _ = writeln!(self.c, "{pad}if (l_{}) --({aptr})->len;", dst.0);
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
                    site_id,
                    unchecked,
                    ..
                } => {
                    let (idx_s, trap_code) = self.access_index(index, *site_id, *unchecked, f, indent);
                    let arena_ptr = if self.is_ptr_param(*arena, f) {
                        format!("l_{}", arena.0)
                    } else {
                        format!("&l_{}", arena.0)
                    };
                    let arena_len = self.arena_access_len(*arena, f);
                    if let Some(trap) = trap_code {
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
                    if self.paged {
                        let ety = c_ty(dty, self.module);
                        let _ = writeln!(self.c,
                            "{pad}memcpy(&l_{}, laser_page_slot({arena_ptr}, (uint32_t)({idx_s}), sizeof({ety})), sizeof({ety}));",
                            dst.0);
                    } else if let Some(binding) = self.loop_arenas.get(arena) {
                        let tid = binding.tid;
                        let ety = c_ty(dty, self.module);
                        let _ = writeln!(self.c,
                            "{pad}memcpy(&l_{}, _arena_base_{tid} + (size_t)((uint32_t)({idx_s})) * sizeof({ety}), sizeof({ety}));",
                            dst.0);
                    } else if dty == Ty::Scalar(ScalarTy::U8) {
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
                    site_id,
                    unchecked,
                    ..
                } => {
                    let (idx_s, trap_code) = self.access_index(index, *site_id, *unchecked, f, indent);
                    let vs = self.emit_checked_expr(value, f, indent);
                    let aptr = self.addr_of_local(*arena, f);
                    let alen = self.arena_access_len(*arena, f);
                    if let Some(trap) = trap_code {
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
                    let base = self.loop_arenas.get(arena)
                        .map(|binding| format!("_arena_base_{}", binding.tid))
                        .unwrap_or_else(|| format!("laser_arena_buf({aptr})"));
                    let ety_ir = value.ty();
                    if self.paged {
                        let ety = c_ty(ety_ir, self.module);
                        let tid = self.next_tmp();
                        let _ = writeln!(self.c, "{pad}{ety} _asv_{tid} = {vs};");
                        let _ = writeln!(self.c,
                            "{pad}memcpy(laser_page_slot({aptr}, (uint32_t)({idx_s}), sizeof({ety})), &_asv_{tid}, sizeof({ety}));");
                    } else if let Some(field) = self.loop_arenas.get(arena)
                        .and_then(|binding| binding.fields.get(site_id)) {
                        let Ty::Record(record) = ety_ir else { unreachable!() };
                        let row = self.module.record(record);
                        let ety = &row.name;
                        let name = c_field(row, *field as usize);
                        let _ = writeln!(
                            self.c,
                            "{pad}memcpy({base} + (size_t)((uint32_t)({idx_s})) * sizeof({ety}) + offsetof({ety}, {name}), &{vs}.{name}, sizeof({vs}.{name}));"
                        );
                    } else if ety_ir == Ty::Scalar(ScalarTy::U8) {
                        let _ = writeln!(
                            self.c,
                            "{pad}{base}[(uint32_t)({idx_s})] = (uint8_t)({vs});"
                        );
                    } else if ety_ir == Ty::Scalar(ScalarTy::U32) {
                        let tid = self.next_tmp();
                        let _ = writeln!(self.c, "{pad}uint32_t _asv_{tid} = (uint32_t)({vs});");
                        let _ = writeln!(
                            self.c,
                            "{pad}memcpy({base} + (size_t)((uint32_t)({idx_s})) * 4u, &_asv_{tid}, 4u);"
                        );
                    } else {
                        // Static-stride direct slot write (`LLP 0027.000` Step 12.0b).
                        let ety = c_ty(ety_ir, self.module);
                        let tid = self.next_tmp();
                        let _ = writeln!(self.c, "{pad}{ety} _asv_{tid} = {vs};");
                        let _ = writeln!(
                            self.c,
                            "{pad}memcpy({base} + (size_t)((uint32_t)({idx_s})) * sizeof({ety}), &_asv_{tid}, sizeof({ety}));"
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
                    self.emit_loop(&pad, |e| e.counted_loop(*iv, start, end, body, f, indent));
                }
                IrStmt::While { cond, body, .. } => {
                    // Evaluate `cond` inside the loop so checked-arith / short-circuit temps
                    // re-execute cleanly on EVERY iteration (`LLP 0018.000 §1.1`).
                    self.emit_loop(&pad, |e| {
                        if let Some(plan) = e.schedule.take() {
                            e.scheduled(plan, cond, body, f, indent);
                            return;
                        }
                        let _ = writeln!(e.c, "{pad}while (1) {{");
                        let cond_s = e.emit_checked_expr(cond, f, indent + 1);
                        let _ = writeln!(e.c, "{pad}    if (!({cond_s})) break;");
                        e.emit_stmts(body, f, indent + 1);
                        let _ = writeln!(e.c, "{pad}}}");
                    });
                }
                IrStmt::WithLock { binding, init_call, body, .. } => {
                    let _ = writeln!(self.c, "{pad}{{");
                    // @ref LLP 0043.043.000#explicit-root — execute the
                    // same projected call that proof replay sees.
                    if let Some(init) = init_call.as_deref()
                        && matches!(f.locals[binding.0 as usize].ty, Ty::Slice { .. })
                    {
                        self.emit_stmts(std::slice::from_ref(init), f, indent + 1);
                    }
                    self.emit_stmts(body, f, indent + 1);
                    let _ = writeln!(self.c, "{pad}}}");
                }
                IrStmt::Match {
                    scrutinee,
                    sum,
                    arms,
                    ..
                } => {
                    let outer_switch = std::mem::replace(&mut self.inside_switch, true);
                    let sc = self.emit_checked_expr(scrutinee, f, indent);
                    let stmp = self.next_tmp();
                    let sdef = self.module.sum(*sum);
                    let _ = writeln!(self.c, "{pad}{} _ms_{stmp} = {sc};", sdef.name);
                    self.clear_transferred(scrutinee, f, &pad);
                    let _ = writeln!(self.c, "{pad}switch (_ms_{stmp}.tag) {{");
                    let mut has_default = false;
                    for arm in arms {
                        if let Some(tag) = arm.variant {
                            let _ = writeln!(self.c, "{pad}case {tag}u: {{");
                            let vdef = &sdef.variants[tag as usize];
                            for (bi, &bid) in arm.bindings.iter().enumerate() {
                                if bi < vdef.fields.len() {
                                    let fname = c_payload(vdef, bi);
                                    let _ = writeln!(
                                        self.c,
                                        "{pad}    l_{} = _ms_{stmp}.u.v_{tag}.{fname};",
                                        bid.0
                                    );
                                }
                            }
                        } else {
                            has_default = true;
                            let _ = writeln!(self.c, "{pad}default: {{");
                        }
                        self.emit_stmts(&arm.body, f, indent + 1);
                        let _ = writeln!(self.c, "{pad}    break;");
                        let _ = writeln!(self.c, "{pad}}}");
                    }
                    if !has_default {
                        // Foreign/corrupt tags must never fall through an
                        // exhaustive match, even when all payloads are Copy.
                        let tr = self.emit_trap_return("LASER_TRAP_CONTRACT", f);
                        let _ = writeln!(self.c, "{pad}default: {{ {tr} }}");
                    }
                    let _ = writeln!(self.c, "{pad}}}");
                    self.inside_switch = outer_switch;
                }
                IrStmt::SwitchInt {
                    scrutinee,
                    arms,
                    default,
                    ..
                } => {
                    let outer_switch = std::mem::replace(&mut self.inside_switch, true);
                    let sc = self.emit_checked_expr(scrutinee, f, indent);
                    let _ = writeln!(self.c, "{pad}switch ({sc}) {{");
                    for arm in arms {
                        for &v in &arm.values {
                            match scrutinee.ty().representation() {
                                Ty::Scalar(ScalarTy::U64) => {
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
                    self.inside_switch = outer_switch;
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
                    if self.script_context {
                        cargs.push("laser_ctx".to_owned());
                    }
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
                                    Ty::Slice { .. } | Ty::SlabView(_) | Ty::RowEdit(_) => Some(format!("_ca_{tid}.len")),
                                    Ty::FixedArray { len, .. } => Some(format!("{len}u")),
                                    _ => None,
                                };
                                let formal = cf.params.get(idx).map(|p| cf.locals[p.0 as usize].ty);
                                cargs.push(self.value_argument(tid, a.ty(), formal));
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
                                // @ref LLP 0031.000#4-panel-review-dispositions — D7 (`requires:` trap
                                // runs BEFORE `emit_clear_moved_containers`, so route through
                                // `emit_trap_return` (`_laser_trap:`) to drop BOTH non-moved locals
                                // AND still-live `move`-passed spilled `Arena`/`Pool` arguments!).
                                let tr = self.emit_trap_return(trap, f);
                                let _ = writeln!(self.c, "{pad}    {tr}");
                                let _ = writeln!(self.c, "{pad}}}");
                            }
                        }
                    }
                    self.emit_clear_moved_containers(args, f, &pad);
                    if let Some(st) = self.value_call(f, *dst, (&self.module.name, &cf.name, cf.ret_ty), &cargs, &pad)
                    {
                        self.emit_call_error(st, on_err_drops, f, &pad);
                        continue;
                    }
                    if let Some(d) = dst {
                        self.note_call_address(*d);
                        cargs.push(format!("&l_{}", d.0));
                    }
                    let st = self.next_tmp();
                    let symbol = format!("{}{}", self.opts.symbol_prefix, cf.name);
                    self.status_call(f, Some((&self.module.name, &cf.name)), &symbol, &cargs, st, &pad);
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
                        let Some(abi) = self.import_abi(target_fn) else {
                            self.unbound = Some(format!("unbound imported call {target_fn}"));
                            return;
                        };
                        let symbol = format!("{}{target_fn}", abi.prefix());
                        if abi.context() {
                            cargs.push("laser_ctx".to_owned());
                        }
                        let mut cvals_by_val = Vec::new();
                        let mut clens = Vec::new();
                        for (idx, (_, a)) in args.iter().enumerate() {
                            let Some((_, mode, formal, _)) =
                                imp_opt.and_then(|im| im.params.get(idx))
                            else {
                                self.unbound =
                                    Some(format!("missing parameter {} of {target_fn}", idx + 1));
                                return;
                            };
                            // @ref LLP 0043.019#revised-writeback — a temporary
                            // address would discard edits to a non-place.
                            if self.module.closed_calls && *mode == laser_syntax::ParamMode::InOut
                                && !matches!(a, PureExpr::Local(..))
                            {
                                self.unbound = Some(format!("missing edit place for {target_fn}"));
                                return;
                            }
                            let passing = c_param_passing(*formal, *mode, &self.module.records);
                            let carg = self.emit_call_arg(a, passing, f, indent);
                            let (val_expr, len_expr) = match passing {
                                ParamPassing::ByVal => {
                                    let tid = self.next_tmp();
                                    let cty = c_ty(a.ty(), self.module);
                                    let _ = writeln!(self.c, "{pad}{cty} _ca_{tid} = {carg};");
                                    let le = match a.ty() {
                                        Ty::Slice { .. } | Ty::SlabView(_) | Ty::RowEdit(_) => Some(format!("_ca_{tid}.len")),
                                        Ty::FixedArray { len, .. } => Some(format!("{len}u")),
                                        _ => None,
                                    };
                                    cargs.push(self.value_argument(tid, a.ty(), Some(*formal)));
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
                                        // @ref LLP 0031.000#4-panel-review-dispositions — D7 (drop still-live moved args on `requires:` trap).
                                        let tr = self.emit_trap_return(trap, f);
                                        let _ = writeln!(self.c, "{pad}    {tr}");
                                        let _ = writeln!(self.c, "{pad}}}");
                                    }
                                }
                            }
                        }
                        self.emit_clear_moved_containers(args, f, &pad);
                        if let Some(im) = imp_opt
                            && let Some(st) = self.value_call(f, *dst, (&im.module, &im.name, im.ret_ty), &cargs, &pad)
                        {
                            self.emit_call_error(st, on_err_drops, f, &pad);
                            continue;
                        }
                        if let Some(d) = dst {
                            self.note_call_address(*d);
                            cargs.push(format!("&l_{}", d.0));
                        }
                        let st = self.next_tmp();
                        let target = imp_opt.map(|im| (im.module.as_str(), im.name.as_str()));
                        self.status_call(f, target, &symbol, &cargs, st, &pad);
                        self.emit_call_error(st, on_err_drops, f, &pad);
                    } else if name == "$equal_bytes" && args.len() == 2 && dst.is_some() {
                        // @ref LLP 0041.005#checked-windows — both operands are
                        // locals. Null pointers are valid for an empty view.
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        let b = self.emit_checked_expr(&args[1].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c,
                                "{pad}l_{} = ({a}).len == ({b}).len && (({a}).len == 0u || memcmp(({a}).ptr, ({b}).ptr, ({a}).len) == 0);",
                                d.0);
                        }
                    } else if matches!(name.as_str(), "ctz32" | "ctz64" | "clz32" | "clz64") && args.len() == 1 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let ty = if name.ends_with("32") { "uint32_t" } else { "uint64_t" };
                            let _ = writeln!(self.c, "{pad}l_{} = laser_{name}(({ty})({a}));", d.0);
                        }
                    } else if matches!(
                        name.as_str(),
                        "v128_splat_u8" | "v256_splat_u8"
                    ) && args.len() == 1
                    {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_{name}((uint8_t)({a}));", d.0);
                        }
                    } else if matches!(
                        name.as_str(),
                        "v128_splat_u16_le" | "v256_splat_u16_le"
                    ) && args.len() == 1
                    {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_{name}((uint16_t)({a}));", d.0);
                        }
                    } else if matches!(
                        name.as_str(),
                        "v128_and"
                            | "v128_cmpeq_u8"
                            | "v128_cmpeq_u16_le"
                            | "v128_le_u8"
                            | "v256_or"
                            | "v256_and"
                            | "v256_cmpeq_u8"
                            | "v256_cmpeq_u16_le"
                            | "v256_le_u8"
                    ) && args.len() == 2
                    {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        let b = self.emit_checked_expr(&args[1].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_{name}({a}, {b});", d.0);
                        }
                    } else if matches!(
                        name.as_str(),
                        "v128_zext_lo_u8_u16"
                            | "v128_zext_hi_u8_u16"
                            | "v128_all_highbit"
                            | "v128_first_msb_u8"
                            | "v128_movemask_msb"
                            | "v256_all_ascii"
                            | "v256_all_highbit"
                            | "v256_zext_u8_u16"
                            | "v256_first_msb_u8"
                            | "v256_movemask_msb"
                    ) && args.len() == 1
                    {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_{name}({a});", d.0);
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
                    } else if name == "f64_to_f32" && args.len() == 1 {
                        // @ref LLP 0038.004#narrowing — never cast a finite C double
                        // beyond FLT_MAX. Halfway to 2^128 rounds to infinity.
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, r#"{pad}{{
{pad}    const double input = {a};
{pad}    if (input > 0x1.fffffep127 || input < -0x1.fffffep127) {{
{pad}        uint32_t bits = (input >= 0x1.ffffffp127 || input <= -0x1.ffffffp127) ? 0x7f800000u : 0x7f7fffffu;
{pad}        if (input < 0) bits |= 0x80000000u;
{pad}        memcpy(&l_{id}, &bits, sizeof(bits));
{pad}    }} else {{
{pad}        l_{id} = (float)input;
{pad}    }}
{pad}}}"#, id = d.0);
                        }
                    } else if name == "f32_to_f64" && args.len() == 1 {
                        // @ref LLP 0038.002#widening — C literals start at double precision.
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = (double)(float)({a});", d.0);
                        }
                    } else if matches!(name.as_str(), "i64_to_f64" | "i32_to_f64" | "u32_to_f64") && args.len() == 1 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = (double)({a});", d.0);
                        }
                    } else if matches!(name.as_str(), "f64_to_i32_sat" | "f64_to_i64_sat" | "f64_round" | "f32_from_bits" | "f32_to_bits") && args.len() == 1 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            self.uses_numeric = true;
                            let _ = writeln!(self.c, "{pad}l_{} = laser_{name}({a});", d.0);
                        }
                    } else if matches!(name.as_str(), "f32_sqrt" | "f64_sqrt") && args.len() == 1 {
                        // @ref LLP 0038.010#square-root — plain __builtin_sqrt may
                        // introduce an errno path and a libm symbol on Linux.
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            self.uses_sqrt = true;
                            let ty = if name == "f32_sqrt" { "float" } else { "double" };
                            let _ = writeln!(
                                self.c,
                                "{pad}l_{} = __builtin_elementwise_sqrt(({ty})({a}));",
                                d.0
                            );
                        }
                    } else if matches!(
                        name.as_str(),
                        "f64_floor"
                            | "f64_trunc"
                            | "popcnt32"
                            | "popcnt64"
                            | "u8x8_popcnt"
                            | "u8x8_sum"
                            | "u8x8_pair_sum"
                            | "u16x4_pair_sum"
                            | "u16x4_sum"
                            | "u32x2_sum"
                    ) && args.len() == 1
                    {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        if let Some(d) = dst {
                            self.uses_portable_scalar = true;
                            let call = match name.as_str() {
                                "f64_floor" => format!("integral({a}, true)"),
                                "f64_trunc" => format!("integral({a}, false)"),
                                _ => format!("{name}({a})"),
                            };
                            let _ = writeln!(self.c, "{pad}l_{} = lk_scalar_{call};", d.0);
                        }
                    } else if matches!(
                        name.as_str(),
                        "u8x8_add_wrap" | "u16x4_add_wrap" | "u32x2_add_wrap"
                    ) && args.len() == 2
                    {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        let b = self.emit_checked_expr(&args[1].1, f, indent);
                        if let Some(d) = dst {
                            self.uses_portable_scalar = true;
                            let _ =
                                writeln!(self.c, "{pad}l_{} = lk_scalar_{name}({a}, {b});", d.0);
                        }
                    } else if name == "f64_fmod" && args.len() == 2 {
                        let a = self.emit_checked_expr(&args[0].1, f, indent);
                        let b = self.emit_checked_expr(&args[1].1, f, indent);
                        if let Some(d) = dst {
                            self.uses_remainder = true;
                            let _ = writeln!(self.c, "{pad}l_{} = laser_f64_fmod({a}, {b});", d.0);
                        }
                    } else if self.module.closed_calls || name == "$equal_bytes" {
                        // @ref LLP 0041.005#closed-calls — a missing emitter must
                        // never turn a result into its zero initializer.
                        self.unbound = Some(format!("no implementation for K operation {name}"));
                        self.c.push_str("#error unsupported Laser K operation\n");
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
                        if self.output_slot(f).is_some() {
                            let _ = writeln!(self.c, "{pad}laser_result = {vs};");
                            let _ = writeln!(self.c, "{pad}goto laser_publish;");
                            continue;
                        }
                        let _ = writeln!(self.c, "{pad}*out_ret = {vs};");
                        if let Some(walk) = self.walk_for(f) {
                            let slot = walk.slot.0;
                            let _ = writeln!(self.c, "{pad}if (*out_ret && laser_covered != l_{slot}.len) return LASER_TRAP_CONTRACT;");
                        }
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
                IrStmt::Break(_) if self.inside_switch => {
                    let label = self.loop_exit.unwrap_or_else(|| self.next_tmp());
                    self.loop_exit = Some(label);
                    let _ = writeln!(self.c, "{pad}goto _loop_exit_{label};");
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
