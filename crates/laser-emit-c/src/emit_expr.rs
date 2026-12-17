//! Checked expression, call-argument, and explicit-drop C11 lowering for `CEmitter`.
//!
//! Split out of `emit.rs` (Step 0a, `LLP 0017.000 §2`) to stay well under the 1,500-line cap.

use std::fmt::Write as _;

use laser_ir::*;
use laser_syntax::{BinOp, UnaryOp};

use crate::emit::CEmitter;
use crate::ffi::c_ty;
use crate::names::{c_field, c_payload};
use crate::param_passing::{c_param_passing, ParamPassing};

impl<'a> CEmitter<'a> {
    pub(crate) fn param_passing(&self, lid: LocalId, f: &IrFunction) -> ParamPassing {
        let l = &f.locals[lid.0 as usize];
        if !l.is_param {
            return ParamPassing::ByVal;
        }
        c_param_passing(l.ty, l.mode, &self.module.records)
    }

    pub(crate) fn is_ptr_param(&self, lid: LocalId, f: &IrFunction) -> bool {
        self.param_passing(lid, f).is_ptr()
    }

    pub(crate) fn addr_of_local(&self, lid: LocalId, f: &IrFunction) -> String {
        if self.is_ptr_param(lid, f) {
            format!("l_{}", lid.0)
        } else {
            format!("&l_{}", lid.0)
        }
    }

    pub(crate) fn emit_call_arg(
        &mut self,
        arg: &PureExpr,
        passing: ParamPassing,
        f: &IrFunction,
        indent: usize,
    ) -> String {
        if !passing.is_ptr() {
            return self.emit_checked_expr(arg, f, indent);
        }
        if let PureExpr::Local(lid, _, _) = arg {
            self.note_call_address(*lid);
            return self.addr_of_local(*lid, f);
        }
        let pad = "    ".repeat(indent);
        let vs = self.emit_checked_expr(arg, f, indent);
        let ty = c_ty(arg.ty(), self.module);
        let tid = self.next_tmp();
        let _ = writeln!(self.c, "{pad}{ty} _arg_{tid} = {vs};");
        format!("&_arg_{tid}")
    }

    /// Emit ONLY the explicit `TypedIR` drops recorded by `laser-ir/src/drops.rs` (`LLP 0015.001 §2`,
    /// generalized recursively to `Record` / `Sum` aggregates in `LLP 0031.000` Step 16.2).
    pub(crate) fn emit_explicit_drops(&mut self, drops: &[LocalId], f: &IrFunction, indent: usize) {
        let pad = "    ".repeat(indent);
        for &local in drops {
            // Never drop caller-owned `inout` / `in` pointer parameters!
            if self.is_ptr_param(local, f) {
                continue;
            }
            self.drop_value(f.locals[local.0 as usize].ty, &format!("l_{}", local.0), &pad);
        }
    }

    /// Recursively emit C11 drops for `AffineRaii` storage (`Arena*` / `Pool`, directly or nested
    /// inside `Record` / `Sum`).
    ///
    /// **Zero-descriptor sum invariant (`LLP 0031.000` D7):** a zero-initialized or
    /// `memset`-cleared `Sum` local has `tag == 0`, so trap cleanup enters variant 0's branch;
    /// this is sound because `laser_arena_drop` and `laser_pool_drop` are no-ops on all-zero
    /// descriptors (`data == NULL`, `heap_block == NULL`, `len == 0`, `drop_fn == NULL`).
    fn drop_value(&mut self, ty: Ty, place: &str, pad: &str) {
        let defs = self.module.type_defs();
        if !defs.has_droppable_storage(ty) {
            return;
        }
        match ty {
            Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) => {
                let _ = writeln!(self.c, "{pad}laser_arena_drop(&{place});");
            }
            Ty::Pool(_) => {
                let _ = writeln!(self.c, "{pad}laser_pool_drop(&{place});");
            }
            Ty::Record(r) => {
                let row = self.module.record(r);
                for (i, f) in row.fields.iter().enumerate().rev() {
                    let name = c_field(row, i);
                    self.drop_value(f.ty, &format!("{place}.{name}"), pad);
                }
            }
            Ty::Sum(s) => {
                for variant in &self.module.sum(s).variants {
                    if !variant.fields.iter().any(|&(_, ty)| defs.has_droppable_storage(ty)) {
                        continue;
                    }
                    let tag = variant.tag;
                    let _ = writeln!(self.c, "{pad}if ({place}.tag == {tag}u) {{");
                    for (i, &(_, fty)) in variant.fields.iter().enumerate().rev() {
                        let fname = c_payload(variant, i);
                        self.drop_value(
                            fty,
                            &format!("{place}.u.v_{tag}.{fname}"),
                            &format!("{pad}    "),
                        );
                    }
                    let _ = writeln!(self.c, "{pad}}}");
                }
            }
            _ => {}
        }
    }

    /// Invalidate moved caller-owned `AffineRaii` storage slots immediately after value transfer
    /// (in `Let`/`Assign`/`Match` and before `Call`/`BuiltinCall`) so any later `_laser_trap:`
    /// cleanup can NEVER double-free transferred heap pointers (`LLP 0027.000` Step 12.0a,
    /// generalized to aggregates in `LLP 0031.000` Step 16.2).
    ///
    /// Preserves the fast header-field clear for bare `Arena`/`Pool` locals (avoiding 1–2 KiB
    /// `memset` of inline SBO buffers) and uses `memset(&l_N, 0, sizeof(l_N))` for `Record`/`Sum`
    /// aggregates (establishing the zero-descriptor sum invariant).
    pub(crate) fn clear_transferred(&mut self, value: &PureExpr, f: &IrFunction, pad: &str) {
        let defs = self.module.type_defs();
        let mut to_clear = Vec::new();
        defs.moved_affine(value, |id| to_clear.push(id));
        for id in to_clear {
            if self.is_ptr_param(id, f) {
                continue;
            }
            let ty = f.locals[id.0 as usize].ty;
            if !defs.has_droppable_storage(ty) {
                continue;
            }
            match ty {
                Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) => {
                    let _ = writeln!(
                        self.c,
                        "{pad}l_{}.data = NULL; l_{}.len = 0u; l_{}.cap = 0u; l_{}.desc.drop_fn = NULL;",
                        id.0, id.0, id.0, id.0
                    );
                }
                Ty::Pool(_) => {
                    let _ = writeln!(
                        self.c,
                        "{pad}l_{}.heap_block = NULL; l_{}.len = 0u; l_{}.cap = 0u; l_{}.bump_next = 0u; l_{}.free_top = 0u; l_{}.desc.drop_fn = NULL;",
                        id.0, id.0, id.0, id.0, id.0, id.0
                    );
                }
                _ => {
                    let _ = writeln!(self.c, "{pad}memset(&l_{0}, 0, sizeof(l_{0}));", id.0);
                }
            }
        }
    }

    /// Emit byte-range overlap checks across every mutable (`MutPtr` / `MutSlice`) parameter vs.
    /// every other pointer/slice parameter (`MutPtr`, `ConstPtr`, `MutSlice`, `Slice`) on
    /// `@export_abi` entry for checked exports (including the Arm 2 ASan/UBSan oracle — `LLP 0017.000 §1.1`,
    /// deduplicated onto overflow-safe `laser_mul_size_ok` + wrap-free `laser_ranges_disjoint`,
    /// `LLP 0019.000 §1.2`).
    pub(crate) fn emit_export_disjointness_checks(&mut self, f: &IrFunction) {
        let mut regions: Vec<(bool, String, String)> = Vec::new();
        for &pid in &f.params {
            let l = &f.locals[pid.0 as usize];
            match l.ty {
                Ty::Slice { elem, writable } => {
                    let ety = c_ty(Ty::Scalar(elem), self.module);
                    let tid = self.next_tmp();
                    let _ = writeln!(self.c, "    size_t _dsz_{tid} = 0u;");
                    let _ = writeln!(
                        self.c,
                        "    if (!laser_mul_size_ok((size_t)l_{}.len, sizeof({ety}), &_dsz_{tid})) return LASER_TRAP_CONTRACT;",
                        pid.0
                    );
                    // The length-only local deliberately lacks a pointer. Only
                    // this ABI overlap check and checked stores use the real one.
                    let ptr = if self.output_slot(f) == Some(pid) {
                        "(const void *)laser_output.ptr".into()
                    } else {
                        format!("(const void *)l_{}.ptr", pid.0)
                    };
                    regions.push((writable, ptr, format!("_dsz_{tid}")));
                }
                Ty::SlabView(rid) | Ty::RowEdit(rid) => {
                    let rname = &self.module.record(rid).name;
                    let _ = writeln!(self.c,
                        "    if (l_{0}.len != 0u && !l_{0}.ptr) return LASER_TRAP_CONTRACT;", pid.0);
                    let tid = self.next_tmp();
                    let _ = writeln!(self.c, "    size_t _dsz_{tid} = 0u;");
                    let _ = writeln!(
                        self.c,
                        "    if (!laser_mul_size_ok((size_t)l_{}.len, sizeof({rname}), &_dsz_{tid})) return LASER_TRAP_CONTRACT;",
                        pid.0
                    );
                    // @ref LLP 0040.002.000#trial-contract — a native or
                    // Wasm descriptor measures elements, not bytes.
                    if self.module.closed_calls
                        && self.module.record(rid).layout_kind != LayoutKind::SlabIbslV1
                    {
                        let _ = writeln!(
                            self.c,
                            "    if (_dsz_{tid} > INT32_MAX || (_dsz_{tid} && ((uintptr_t)l_{0}.ptr % _Alignof({rname}) || _dsz_{tid} > UINTPTR_MAX - (uintptr_t)l_{0}.ptr))) return LASER_TRAP_CONTRACT;",
                            pid.0
                        );
                    }
                    regions.push((matches!(l.ty, Ty::RowEdit(_)), format!("(const void *)l_{}.ptr", pid.0), format!("_dsz_{tid}")));
                }
                _ => match c_param_passing(l.ty, l.mode, &self.module.records) {
                    ParamPassing::MutPtr => {
                        regions.push((
                            true,
                            format!("(const void *)l_{}", pid.0),
                            format!("sizeof(*l_{})", pid.0),
                        ));
                    }
                    ParamPassing::ConstPtr => {
                        regions.push((
                            false,
                            format!("(const void *)l_{}", pid.0),
                            format!("sizeof(*l_{})", pid.0),
                        ));
                    }
                    ParamPassing::ByVal => {}
                },
            }
        }
        // @ref LLP 0040.002#editable-records — the native return slot is
        // another write, even when no formal parameter is mutable.
        // @ref LLP 0049.010.005#revision — only the private copy
        // receives a result slot created inside its sole caller.
        if !self.fresh_result && f.ret_ty != Ty::Scalar(ScalarTy::Unit) {
            regions.push((true, "(const void *)out_ret".into(), "sizeof(*out_ret)".into()));
        }
        for i in 0..regions.len() {
            for j in (i + 1)..regions.len() {
                if !regions[i].0 && !regions[j].0 {
                    continue; // read/read overlap is always legal!
                }
                let (_, ref p1, ref s1) = regions[i];
                let (_, ref p2, ref s2) = regions[j];
                let _ = writeln!(
                    self.c,
                    "    if (!laser_ranges_disjoint({p1}, {s1}, {p2}, {s2})) return LASER_TRAP_CONTRACT;"
                );
            }
        }
    }

    pub(crate) fn emit_assign_pure(&mut self, dst: LocalId, value: &PureExpr, f: &IrFunction, indent: usize) {
        let pad = "    ".repeat(indent);
        let vs = self.emit_checked_expr(value, f, indent);
        if self.param_passing(dst, f) == ParamPassing::MutPtr {
            let _ = writeln!(self.c, "{pad}*l_{} = {vs};", dst.0);
        } else {
            let _ = writeln!(self.c, "{pad}l_{} = {vs};", dst.0);
        }
    }

    pub(crate) fn emit_checked_expr(&mut self, expr: &PureExpr, f: &IrFunction, indent: usize) -> String {
        let pad = "    ".repeat(indent);
        match expr {
            PureExpr::Int(n, ty, _) => match ty.representation() {
                // @ref LLP 0034.007#mixed-integer-widths — a positive
                // magnitude of 2^63 would make native comparisons unsigned.
                Ty::Scalar(ScalarTy::I64) if *n == i128::from(i64::MIN) => "INT64_MIN".into(),
                Ty::Scalar(ScalarTy::I32) if *n == i128::from(i32::MIN) => "INT32_MIN".into(),
                Ty::Scalar(ScalarTy::U64) => format!("UINT64_C({n})"),
                Ty::Scalar(ScalarTy::I64) => format!("INT64_C({n})"),
                Ty::Scalar(ScalarTy::U32) => format!("{n}u"),
                Ty::Scalar(ScalarTy::U8) => format!("(uint8_t){n}u"),
                _ => format!("{n}"),
            },
            // @ref LLP 0041#exact3-correctness-reports — an unsuffixed literal
            // promotes the entire enclosing expression to double in C.
            PureExpr::Float(v, Ty::Scalar(ScalarTy::F32), _) => format!("{v:.17e}f"),
            PureExpr::Float(v, _, _) => format!("{v:.17e}"),
            PureExpr::Bool(b, _) => if *b { "true" } else { "false" }.to_string(),
            PureExpr::Byte(b, _) => format!("(uint8_t){b}u"),
            PureExpr::ByteStr(bs, _) => {
                let tid = self.next_tmp();
                let n = bs.len();
                // @ref LLP 0046.022#second-review — charge literal storage
                // before expanding one C initializer per byte.
                if let Some(data) = &mut self.copied_data {
                    let Some(left) = data.literal_budget.checked_sub(n.max(1)) else {
                        self.unbound = Some("oversized byte literal in imported inline body".into());
                        return "((LaserSliceU8){0})".into();
                    };
                    data.literal_budget = left;
                }
                let lits: Vec<String> = bs.iter().map(|b| format!("{b}u")).collect();
                let _ = writeln!(
                    self.c,
                    "{pad}static const uint8_t _bs_{tid}[{sz}] = {{{}}};",
                    if lits.is_empty() { "0u".into() } else { lits.join(", ") },
                    sz = n.max(1)
                );
                format!("((LaserSliceU8){{ _bs_{tid}, {n}u }})")
            }
            PureExpr::RomRef {
                defining_mod,
                name,
                len,
                ..
            } => {
                if let Some(data) = &mut self.copied_data {
                    data.roms.insert((defining_mod.clone(), name.clone(), *len));
                }
                format!(
                    "((LaserSliceU8){{ {}{}_{name}, {len}u }})",
                    self.opts.symbol_prefix,
                    crate::ffi::module_tag("rom", defining_mod)
                )
            }
            PureExpr::Local(lid, _, _) => {
                if self.is_ptr_param(*lid, f) {
                    format!("(*l_{})", lid.0)
                } else {
                    format!("l_{}", lid.0)
                }
            }
            PureExpr::SliceLen { slice, .. } => format!("l_{}.len", slice.0),
            PureExpr::ContainerLen { container, .. } => {
                if self.is_ptr_param(*container, f) {
                    format!("l_{}->len", container.0)
                } else {
                    format!("l_{}.len", container.0)
                }
            }
            PureExpr::Cast {
                expr,
                to,
                sign_ext_bits,
                ..
            } => {
                let inner = self.emit_checked_expr(expr, f, indent);
                if *sign_ext_bits == 8 {
                    format!("((int32_t)(int8_t)(uint8_t)({inner}))")
                } else if *sign_ext_bits == 16 {
                    format!("((int32_t)(int16_t)(uint16_t)({inner}))")
                } else {
                    let ct = c_ty(Ty::Scalar(*to), self.module);
                    format!("(({ct})({inner}))")
                }
            }
            PureExpr::FieldGet {
                base,
                record,
                field_idx,
                ..
            } => {
                let fname = c_field(self.module.record(*record), *field_idx as usize);
                if let PureExpr::Local(lid, _, _) = base.as_ref() {
                    if self.is_ptr_param(*lid, f) {
                        return format!("(l_{}->{fname})", lid.0);
                    }
                }
                let b = self.emit_checked_expr(base, f, indent);
                format!("({b}).{fname}")
            }
            PureExpr::Unary { op, expr, ty, unchecked, .. } => {
                let inner = self.emit_checked_expr(expr, f, indent);
                match op {
                    UnaryOp::Neg if *ty == Ty::Scalar(ScalarTy::I32) => {
                        if *unchecked && !self.opts.force_all_checks && !self.opts.audit_deleted_checks {
                            self.checks_elided += 1;
                            format!("(-({inner}))")
                        } else {
                            let is_audit_only = *unchecked && !self.opts.force_all_checks && self.opts.audit_deleted_checks;
                            if is_audit_only {
                                self.checks_elided += 1;
                            } else {
                                self.checks_emitted += 1;
                            }
                            let tid = self.next_tmp();
                            let _ = writeln!(self.c, "{pad}int32_t _ng_{tid} = 0;");
                            let _ = writeln!(self.c, "{pad}uint32_t _ngs_{tid} = laser_i32_neg_checked({inner}, &_ng_{tid});");
                            let trap_code = if is_audit_only {
                                "LASER_TRAP_UNSOUND_DELETION".to_string()
                            } else {
                                format!("_ngs_{tid}")
                            };
                            let trap_stmt = self.emit_trap_return(&trap_code, f);
                            let _ = writeln!(self.c, "{pad}if (_ngs_{tid} != LASER_OK) {{ {trap_stmt} }}");
                            format!("_ng_{tid}")
                        }
                    }
                    UnaryOp::Neg if *ty == Ty::Scalar(ScalarTy::I64) => {
                        if *unchecked && !self.opts.force_all_checks && !self.opts.audit_deleted_checks {
                            self.checks_elided += 1;
                            format!("(-({inner}))")
                        } else {
                            let is_audit_only = *unchecked && !self.opts.force_all_checks && self.opts.audit_deleted_checks;
                            if is_audit_only {
                                self.checks_elided += 1;
                            } else {
                                self.checks_emitted += 1;
                            }
                            let tid = self.next_tmp();
                            let _ = writeln!(self.c, "{pad}int64_t _ng_{tid} = 0;");
                            let _ = writeln!(self.c, "{pad}uint32_t _ngs_{tid} = laser_i64_neg_checked({inner}, &_ng_{tid});");
                            let trap_code = if is_audit_only {
                                "LASER_TRAP_UNSOUND_DELETION".to_string()
                            } else {
                                format!("_ngs_{tid}")
                            };
                            let trap_stmt = self.emit_trap_return(&trap_code, f);
                            let _ = writeln!(self.c, "{pad}if (_ngs_{tid} != LASER_OK) {{ {trap_stmt} }}");
                            format!("_ng_{tid}")
                        }
                    }
                    UnaryOp::Neg => format!("(-({inner}))"),
                    UnaryOp::Not => format!("(!({inner}))"),
                    UnaryOp::BitNot => match ty.representation() {
                        Ty::Scalar(ScalarTy::U8) => format!("((uint8_t)(~(uint8_t)({inner})))"),
                        Ty::Scalar(ScalarTy::U32) => format!("((uint32_t)(~(uint32_t)({inner})))"),
                        Ty::Scalar(ScalarTy::I32) => format!("((int32_t)(~(uint32_t)({inner})))"),
                        Ty::Scalar(ScalarTy::U64) => {
                            format!("((uint64_t)(~(uint64_t)({inner})))")
                        }
                        Ty::Scalar(ScalarTy::I64) => format!("((int64_t)(~(uint64_t)({inner})))"),
                        _ => format!("(~({inner}))"),
                    },
                }
            }
            PureExpr::Binary {
                op,
                lhs,
                rhs,
                ty,
                unchecked,
                site_id,
                ..
            } => {
                // Short-circuit `&&` / `||` MUST evaluate `rhs` ONLY when `lhs` permits it so
                // checked arithmetic / div-by-zero inside `rhs` never traps eagerly (`LLP 0018.000 §1.1`)!
                if matches!(op, BinOp::And | BinOp::Or) {
                    let l = self.emit_checked_expr(lhs, f, indent);
                    let tid = self.next_tmp();
                    if *op == BinOp::And {
                        let _ = writeln!(self.c, "{pad}bool _sc_{tid} = ({l});");
                        let _ = writeln!(self.c, "{pad}if (_sc_{tid}) {{");
                        let r = self.emit_checked_expr(rhs, f, indent + 1);
                        let _ = writeln!(self.c, "{pad}    _sc_{tid} = ({r});");
                        let _ = writeln!(self.c, "{pad}}}");
                    } else {
                        let _ = writeln!(self.c, "{pad}bool _sc_{tid} = ({l});");
                        let _ = writeln!(self.c, "{pad}if (!_sc_{tid}) {{");
                        let r = self.emit_checked_expr(rhs, f, indent + 1);
                        let _ = writeln!(self.c, "{pad}    _sc_{tid} = ({r});");
                        let _ = writeln!(self.c, "{pad}}}");
                    }
                    return format!("_sc_{tid}");
                }
                if *op == BinOp::Rem && let Some(value) = self.bounded_rem(expr, f, &pad) {
                    return value;
                }
                let l = self.emit_checked_expr(lhs, f, indent);
                let r = self.emit_checked_expr(rhs, f, indent);
                if *op == BinOp::Add && self.guarded_add == Some(*site_id) {
                    return format!("((uint32_t)(({l}) + ({r})))");
                }
                match op {
                    BinOp::WrapAdd => match ty.representation() {
                        Ty::Scalar(ScalarTy::U8) => format!("laser_u8_add_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::I32) => format!("laser_i32_add_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::U64) => format!("laser_u64_add_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::I64) => format!("laser_i64_add_wrap({l}, {r})"),
                        _ => format!("laser_u32_add_wrap({l}, {r})"),
                    },
                    BinOp::WrapSub => match ty.representation() {
                        Ty::Scalar(ScalarTy::U8) => format!("laser_u8_sub_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::I32) => format!("laser_i32_sub_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::U64) => format!("laser_u64_sub_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::I64) => format!("laser_i64_sub_wrap({l}, {r})"),
                        _ => format!("laser_u32_sub_wrap({l}, {r})"),
                    },
                    BinOp::WrapMul => match ty.representation() {
                        Ty::Scalar(ScalarTy::U8) => format!("laser_u8_mul_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::I32) => format!("laser_i32_mul_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::U64) => format!("laser_u64_mul_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::I64) => format!("laser_i64_mul_wrap({l}, {r})"),
                        _ => format!("laser_u32_mul_wrap({l}, {r})"),
                    },
                    BinOp::Shl => match ty.representation() {
                        Ty::Scalar(ScalarTy::U8) => format!("((uint8_t)((uint32_t)({l}) << ((uint32_t)({r}) & 7u)))"),
                        Ty::Scalar(ScalarTy::U32) => format!("((uint32_t)({l}) << ((uint32_t)({r}) & 31u))"),
                        Ty::Scalar(ScalarTy::I32) => format!("((int32_t)((uint32_t)({l}) << ((uint32_t)({r}) & 31u)))"),
                        Ty::Scalar(ScalarTy::U64) => format!("((uint64_t)({l}) << ((uint32_t)({r}) & 63u))"),
                        Ty::Scalar(ScalarTy::I64) => format!("((int64_t)((uint64_t)({l}) << ((uint32_t)({r}) & 63u)))"),
                        _ => format!("((uint32_t)({l}) << ((uint32_t)({r}) & 31u))"),
                    },
                    BinOp::Shr => match ty.representation() {
                        Ty::Scalar(ScalarTy::U8) => format!("((uint8_t)((uint32_t)({l}) >> ((uint32_t)({r}) & 7u)))"),
                        Ty::Scalar(ScalarTy::U32) => format!("((uint32_t)({l}) >> ((uint32_t)({r}) & 31u))"),
                        Ty::Scalar(ScalarTy::I32) => format!("((int32_t)((uint32_t)({l}) >> ((uint32_t)({r}) & 31u)))"),
                        Ty::Scalar(ScalarTy::U64) => format!("((uint64_t)({l}) >> ((uint32_t)({r}) & 63u))"),
                        Ty::Scalar(ScalarTy::I64) => format!("((int64_t)((uint64_t)({l}) >> ((uint32_t)({r}) & 63u)))"),
                        _ => format!("((uint32_t)({l}) >> ((uint32_t)({r}) & 31u))"),
                    },
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem if ty.is_int() => {
                        if *unchecked && !self.opts.force_all_checks && !self.opts.audit_deleted_checks {
                            self.checks_elided += 1;
                            let sym = match op {
                                BinOp::Add => "+",
                                BinOp::Sub => "-",
                                BinOp::Mul => "*",
                                BinOp::Div => "/",
                                BinOp::Rem => "%",
                                _ => "+",
                            };
                            format!("(({l}) {sym} ({r}))")
                        } else {
                            let is_audit_only = *unchecked && !self.opts.force_all_checks && self.opts.audit_deleted_checks;
                            if is_audit_only {
                                self.checks_elided += 1;
                            } else {
                                self.checks_emitted += 1;
                            }
                            let tid = self.next_tmp();
                            let cty = c_ty(*ty, self.module);
                            let helper = match (ty.representation(), op) {
                                (Ty::Scalar(ScalarTy::U8), BinOp::Add) => "laser_u8_add_checked",
                                (Ty::Scalar(ScalarTy::U8), BinOp::Sub) => "laser_u8_sub_checked",
                                (Ty::Scalar(ScalarTy::U8), BinOp::Mul) => "laser_u8_mul_checked",
                                (Ty::Scalar(ScalarTy::U8), BinOp::Div) => "laser_u8_div_checked",
                                (Ty::Scalar(ScalarTy::U8), BinOp::Rem) => "laser_u8_rem_checked",
                                (Ty::Scalar(ScalarTy::U32), BinOp::Add) => "laser_u32_add_checked",
                                (Ty::Scalar(ScalarTy::U32), BinOp::Sub) => "laser_u32_sub_checked",
                                (Ty::Scalar(ScalarTy::U32), BinOp::Mul) => "laser_u32_mul_checked",
                                (Ty::Scalar(ScalarTy::U32), BinOp::Div) => "laser_u32_div_checked",
                                (Ty::Scalar(ScalarTy::U32), BinOp::Rem) => "laser_u32_rem_checked",
                                (Ty::Scalar(ScalarTy::I32), BinOp::Add) => "laser_i32_add_checked",
                                (Ty::Scalar(ScalarTy::I32), BinOp::Sub) => "laser_i32_sub_checked",
                                (Ty::Scalar(ScalarTy::I32), BinOp::Mul) => "laser_i32_mul_checked",
                                (Ty::Scalar(ScalarTy::I32), BinOp::Div) => "laser_i32_div_checked",
                                (Ty::Scalar(ScalarTy::I32), BinOp::Rem) => "laser_i32_rem_checked",
                                (Ty::Scalar(ScalarTy::U64), BinOp::Add) => "laser_u64_add_checked",
                                (Ty::Scalar(ScalarTy::U64), BinOp::Sub) => "laser_u64_sub_checked",
                                (Ty::Scalar(ScalarTy::U64), BinOp::Mul) => "laser_u64_mul_checked",
                                (Ty::Scalar(ScalarTy::U64), BinOp::Div) => "laser_u64_div_checked",
                                (Ty::Scalar(ScalarTy::U64), BinOp::Rem) => "laser_u64_rem_checked",
                                (Ty::Scalar(ScalarTy::I64), BinOp::Add) => "laser_i64_add_checked",
                                (Ty::Scalar(ScalarTy::I64), BinOp::Sub) => "laser_i64_sub_checked",
                                (Ty::Scalar(ScalarTy::I64), BinOp::Mul) => "laser_i64_mul_checked",
                                (Ty::Scalar(ScalarTy::I64), BinOp::Div) => "laser_i64_div_checked",
                                (Ty::Scalar(ScalarTy::I64), BinOp::Rem) => "laser_i64_rem_checked",
                                _ => return format!("(({l}) + ({r}))"),
                            };
                            let _ = writeln!(self.c, "{pad}{cty} _ck_{tid} = 0;");
                            let _ = writeln!(
                                self.c,
                                "{pad}uint32_t _cks_{tid} = {helper}({l}, {r}, &_ck_{tid});"
                            );
                            let trap_code = if is_audit_only {
                                "LASER_TRAP_UNSOUND_DELETION".to_string()
                            } else {
                                format!("_cks_{tid}")
                            };
                            let trap_stmt = self.emit_trap_return(&trap_code, f);
                            let _ = writeln!(
                                self.c,
                                "{pad}if (_cks_{tid} != LASER_OK) {{ {trap_stmt} }}"
                            );
                            format!("_ck_{tid}")
                        }
                    }
                    _ => {
                        let sym = match op {
                            BinOp::Add => "+",
                            BinOp::Sub => "-",
                            BinOp::Mul => "*",
                            BinOp::Div => "/",
                            BinOp::Rem => "%",
                            BinOp::Eq => "==",
                            BinOp::Ne => "!=",
                            BinOp::Lt => "<",
                            BinOp::Le => "<=",
                            BinOp::Gt => ">",
                            BinOp::Ge => ">=",
                            BinOp::And => "&&",
                            BinOp::Or => "||",
                            BinOp::BitAnd => "&",
                            BinOp::BitOr => "|",
                            BinOp::BitXor => "^",
                            BinOp::Shl => "<<",
                            BinOp::Shr => ">>",
                            _ => "+",
                        };
                        format!("(({l}) {sym} ({r}))")
                    }
                }
            }
            PureExpr::RecordLit { record, fields, .. } => {
                let r = self.module.record(*record);
                let tid = self.next_tmp();
                // Zero-init entire record first (Alive2 padding-zero rule!).
                let _ = writeln!(self.c, "{pad}{} _rec_{tid} = {{0}};", r.name);
                for (i, fe) in fields.iter().enumerate() {
                    let v = self.emit_checked_expr(fe, f, indent);
                    let _ = writeln!(self.c, "{pad}_rec_{tid}.{} = {v};", c_field(r, i));
                }
                format!("_rec_{tid}")
            }
            PureExpr::SumLit {
                sum,
                variant,
                fields,
                ..
            } => {
                let s = self.module.sum(*sum);
                let tid = self.next_tmp();
                let _ = writeln!(self.c, "{pad}{} _sum_{tid} = {{0}};", s.name);
                let _ = writeln!(self.c, "{pad}_sum_{tid}.tag = {variant}u;");
                let vdef = &s.variants[*variant as usize];
                for (i, fe) in fields.iter().enumerate() {
                    let v = self.emit_checked_expr(fe, f, indent);
                    let _ = writeln!(
                        self.c,
                        "{pad}_sum_{tid}.u.v_{variant}.{} = {v};",
                        c_payload(vdef, i)
                    );
                }
                format!("_sum_{tid}")
            }
            PureExpr::FixedZero { .. } => {
                let ty_s = c_ty(expr.ty(), self.module);
                format!("(({ty_s}){{0}})")
            }
            _ => "0".to_string(),
        }
    }

    /// Emit an ISO C11 UB-free, short-circuit-safe contract expression (`LLP 0019.000 §1.2`).
    /// Never emits GNU statement expressions (`({ ... })`) and NEVER triggers C11 signed overflow,
    /// divide-by-zero, or out-of-range shift UB on adversarial boundary inputs! On any arithmetic
    /// overflow / div-by-zero inside a contract expression, sets `*ok_var = false` (which causes
    /// the enclosing contract guard to trap with `LASER_TRAP_CONTRACT` / fail closed!).
    pub(crate) fn emit_contract_expr_checked(
        &mut self,
        expr: &PureExpr,
        f: &IrFunction,
        param_override: Option<(&[LocalId], &[String], &[Option<String>])>,
        ok_var: &str,
        indent: usize,
    ) -> String {
        let pad = "    ".repeat(indent);
        match expr {
            PureExpr::Int(n, ty, _) => match ty.representation() {
                Ty::Scalar(ScalarTy::U64) => format!("UINT64_C({n})"),
                Ty::Scalar(ScalarTy::I64) => format!("INT64_C({n})"),
                Ty::Scalar(ScalarTy::U32) => format!("{n}u"),
                Ty::Scalar(ScalarTy::U8) => format!("(uint8_t){n}u"),
                _ => format!("{n}"),
            },
            PureExpr::Bool(b, _) => if *b { "true" } else { "false" }.into(),
            PureExpr::Byte(b, _) => format!("(uint8_t){b}u"),
            PureExpr::Local(lid, _, _) => {
                if let Some((cparams, cvals, _)) = param_override {
                    if let Some(pos) = cparams.iter().position(|&p| p == *lid) {
                        return cvals[pos].clone();
                    }
                }
                if self.is_ptr_param(*lid, f) {
                    format!("(*l_{})", lid.0)
                } else {
                    format!("l_{}", lid.0)
                }
            }
            PureExpr::SliceLen { slice, .. } => {
                if let Some((cparams, _, clens)) = param_override {
                    if let Some(pos) = cparams.iter().position(|&p| p == *slice) {
                        if let Some(ref le) = clens[pos] {
                            return le.clone();
                        }
                    }
                }
                if let Ty::FixedArray { len, .. } = f.locals[slice.0 as usize].ty {
                    format!("{len}u")
                } else {
                    format!("l_{}.len", slice.0)
                }
            }
            PureExpr::ContainerLen { container, .. } => {
                if let Some((cparams, _, clens)) = param_override {
                    if let Some(pos) = cparams.iter().position(|&p| p == *container) {
                        if let Some(ref le) = clens[pos] {
                            return le.clone();
                        }
                    }
                }
                if self.is_ptr_param(*container, f) {
                    format!("l_{}->len", container.0)
                } else {
                    format!("l_{}.len", container.0)
                }
            }
            PureExpr::FieldGet {
                base,
                record,
                field_idx,
                ..
            } => {
                let fname = c_field(self.module.record(*record), *field_idx as usize);
                let b = self.emit_contract_expr_checked(base, f, param_override, ok_var, indent);
                format!("({b}).{fname}")
            }
            PureExpr::Cast { expr: inner, to, .. } => {
                let v = self.emit_contract_expr_checked(inner, f, param_override, ok_var, indent);
                format!("(({})({v}))", c_ty(Ty::Scalar(*to), self.module))
            }
            PureExpr::Unary { op, expr: inner, ty, .. } => {
                let v = self.emit_contract_expr_checked(inner, f, param_override, ok_var, indent);
                match op {
                    UnaryOp::Not => format!("(!({v}))"),
                    UnaryOp::BitNot => match ty.representation() {
                        Ty::Scalar(ScalarTy::U8) => format!("((uint8_t)(~(uint8_t)({v})))"),
                        Ty::Scalar(ScalarTy::U32) => format!("((uint32_t)(~(uint32_t)({v})))"),
                        Ty::Scalar(ScalarTy::I32) => format!("((int32_t)(~(uint32_t)({v})))"),
                        Ty::Scalar(ScalarTy::U64) => format!("((uint64_t)(~(uint64_t)({v})))"),
                        Ty::Scalar(ScalarTy::I64) => format!("((int64_t)(~(uint64_t)({v})))"),
                        _ => format!("(~({v}))"),
                    },
                    UnaryOp::Neg if *ty == Ty::Scalar(ScalarTy::I32) => {
                        let tid = self.next_tmp();
                        let _ = writeln!(self.c, "{pad}int32_t _cng_{tid} = 0;");
                        let _ = writeln!(self.c, "{pad}if ({ok_var} && laser_i32_neg_checked({v}, &_cng_{tid}) != LASER_OK) {{ {ok_var} = false; }}");
                        format!("_cng_{tid}")
                    }
                    UnaryOp::Neg if *ty == Ty::Scalar(ScalarTy::I64) => {
                        let tid = self.next_tmp();
                        let _ = writeln!(self.c, "{pad}int64_t _cng_{tid} = 0;");
                        let _ = writeln!(self.c, "{pad}if ({ok_var} && laser_i64_neg_checked({v}, &_cng_{tid}) != LASER_OK) {{ {ok_var} = false; }}");
                        format!("_cng_{tid}")
                    }
                    UnaryOp::Neg => format!("(-({v}))"),
                }
            }
            PureExpr::Binary { op, lhs, rhs, ty, .. } => {
                // Short-circuit `&&` / `||` in ISO C11 statements so guarded expressions like
                // `d != 0 && (x / d) <= 10` NEVER evaluate `rhs` when `lhs` short-circuits!
                if matches!(op, BinOp::And | BinOp::Or) {
                    let l = self.emit_contract_expr_checked(lhs, f, param_override, ok_var, indent);
                    let tid = self.next_tmp();
                    let _ = writeln!(self.c, "{pad}bool _csc_{tid} = ({l});");
                    if *op == BinOp::And {
                        let _ = writeln!(self.c, "{pad}if ({ok_var} && _csc_{tid}) {{");
                    } else {
                        let _ = writeln!(self.c, "{pad}if ({ok_var} && !_csc_{tid}) {{");
                    }
                    let r = self.emit_contract_expr_checked(rhs, f, param_override, ok_var, indent + 1);
                    let _ = writeln!(self.c, "{pad}    _csc_{tid} = ({r});");
                    let _ = writeln!(self.c, "{pad}}}");
                    return format!("_csc_{tid}");
                }
                let l = self.emit_contract_expr_checked(lhs, f, param_override, ok_var, indent);
                let r = self.emit_contract_expr_checked(rhs, f, param_override, ok_var, indent);
                match op {
                    BinOp::WrapAdd => match ty.representation() {
                        Ty::Scalar(ScalarTy::U8) => format!("laser_u8_add_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::I32) => format!("laser_i32_add_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::U64) => format!("laser_u64_add_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::I64) => format!("laser_i64_add_wrap({l}, {r})"),
                        _ => format!("laser_u32_add_wrap({l}, {r})"),
                    },
                    BinOp::WrapSub => match ty.representation() {
                        Ty::Scalar(ScalarTy::U8) => format!("laser_u8_sub_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::I32) => format!("laser_i32_sub_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::U64) => format!("laser_u64_sub_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::I64) => format!("laser_i64_sub_wrap({l}, {r})"),
                        _ => format!("laser_u32_sub_wrap({l}, {r})"),
                    },
                    BinOp::WrapMul => match ty.representation() {
                        Ty::Scalar(ScalarTy::U8) => format!("laser_u8_mul_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::I32) => format!("laser_i32_mul_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::U64) => format!("laser_u64_mul_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::I64) => format!("laser_i64_mul_wrap({l}, {r})"),
                        _ => format!("laser_u32_mul_wrap({l}, {r})"),
                    },
                    BinOp::Shl => match ty.representation() {
                        Ty::Scalar(ScalarTy::U8) => format!("((uint8_t)((uint32_t)({l}) << ((uint32_t)({r}) & 7u)))"),
                        Ty::Scalar(ScalarTy::U32) => format!("((uint32_t)({l}) << ((uint32_t)({r}) & 31u))"),
                        Ty::Scalar(ScalarTy::I32) => format!("((int32_t)((uint32_t)({l}) << ((uint32_t)({r}) & 31u)))"),
                        Ty::Scalar(ScalarTy::U64) => format!("((uint64_t)({l}) << ((uint32_t)({r}) & 63u))"),
                        Ty::Scalar(ScalarTy::I64) => format!("((int64_t)((uint64_t)({l}) << ((uint32_t)({r}) & 63u)))"),
                        _ => format!("((uint32_t)({l}) << ((uint32_t)({r}) & 31u))"),
                    },
                    BinOp::Shr => match ty.representation() {
                        Ty::Scalar(ScalarTy::U8) => format!("((uint8_t)((uint32_t)({l}) >> ((uint32_t)({r}) & 7u)))"),
                        Ty::Scalar(ScalarTy::U32) => format!("((uint32_t)({l}) >> ((uint32_t)({r}) & 31u))"),
                        Ty::Scalar(ScalarTy::I32) => format!("((int32_t)((uint32_t)({l}) >> ((uint32_t)({r}) & 31u)))"),
                        Ty::Scalar(ScalarTy::U64) => format!("((uint64_t)({l}) >> ((uint32_t)({r}) & 63u))"),
                        Ty::Scalar(ScalarTy::I64) => format!("((int64_t)((uint64_t)({l}) >> ((uint32_t)({r}) & 63u)))"),
                        _ => format!("((uint32_t)({l}) >> ((uint32_t)({r}) & 31u))"),
                    },
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem if ty.is_int() => {
                        let tid = self.next_tmp();
                        let cty = c_ty(*ty, self.module);
                        let helper = match (ty.representation(), op) {
                            (Ty::Scalar(ScalarTy::U8), BinOp::Add) => "laser_u8_add_checked",
                            (Ty::Scalar(ScalarTy::U8), BinOp::Sub) => "laser_u8_sub_checked",
                            (Ty::Scalar(ScalarTy::U8), BinOp::Mul) => "laser_u8_mul_checked",
                            (Ty::Scalar(ScalarTy::U8), BinOp::Div) => "laser_u8_div_checked",
                            (Ty::Scalar(ScalarTy::U8), BinOp::Rem) => "laser_u8_rem_checked",
                            (Ty::Scalar(ScalarTy::U32), BinOp::Add) => "laser_u32_add_checked",
                            (Ty::Scalar(ScalarTy::U32), BinOp::Sub) => "laser_u32_sub_checked",
                            (Ty::Scalar(ScalarTy::U32), BinOp::Mul) => "laser_u32_mul_checked",
                            (Ty::Scalar(ScalarTy::U32), BinOp::Div) => "laser_u32_div_checked",
                            (Ty::Scalar(ScalarTy::U32), BinOp::Rem) => "laser_u32_rem_checked",
                            (Ty::Scalar(ScalarTy::I32), BinOp::Add) => "laser_i32_add_checked",
                            (Ty::Scalar(ScalarTy::I32), BinOp::Sub) => "laser_i32_sub_checked",
                            (Ty::Scalar(ScalarTy::I32), BinOp::Mul) => "laser_i32_mul_checked",
                            (Ty::Scalar(ScalarTy::I32), BinOp::Div) => "laser_i32_div_checked",
                            (Ty::Scalar(ScalarTy::I32), BinOp::Rem) => "laser_i32_rem_checked",
                            (Ty::Scalar(ScalarTy::U64), BinOp::Add) => "laser_u64_add_checked",
                            (Ty::Scalar(ScalarTy::U64), BinOp::Sub) => "laser_u64_sub_checked",
                            (Ty::Scalar(ScalarTy::U64), BinOp::Mul) => "laser_u64_mul_checked",
                            (Ty::Scalar(ScalarTy::U64), BinOp::Div) => "laser_u64_div_checked",
                            (Ty::Scalar(ScalarTy::U64), BinOp::Rem) => "laser_u64_rem_checked",
                            (Ty::Scalar(ScalarTy::I64), BinOp::Add) => "laser_i64_add_checked",
                            (Ty::Scalar(ScalarTy::I64), BinOp::Sub) => "laser_i64_sub_checked",
                            (Ty::Scalar(ScalarTy::I64), BinOp::Mul) => "laser_i64_mul_checked",
                            (Ty::Scalar(ScalarTy::I64), BinOp::Div) => "laser_i64_div_checked",
                            (Ty::Scalar(ScalarTy::I64), BinOp::Rem) => "laser_i64_rem_checked",
                            _ => "laser_u32_add_checked",
                        };
                        let _ = writeln!(self.c, "{pad}{cty} _cck_{tid} = 0;");
                        let _ = writeln!(self.c, "{pad}if ({ok_var} && {helper}({l}, {r}, &_cck_{tid}) != LASER_OK) {{ {ok_var} = false; }}");
                        format!("_cck_{tid}")
                    }
                    _ => {
                        let sym = match op {
                            BinOp::Add => "+",
                            BinOp::Sub => "-",
                            BinOp::Mul => "*",
                            BinOp::Div => "/",
                            BinOp::Rem => "%",
                            BinOp::Eq => "==",
                            BinOp::Ne => "!=",
                            BinOp::Lt => "<",
                            BinOp::Le => "<=",
                            BinOp::Gt => ">",
                            BinOp::Ge => ">=",
                            BinOp::BitAnd => "&",
                            BinOp::BitOr => "|",
                            BinOp::BitXor => "^",
                            _ => "==",
                        };
                        format!("(({l}) {sym} ({r}))")
                    }
                }
            }
            // Fail closed: any unemittable contract form traps rather than silently vanishing!
            _ => "false".into(),
        }
    }
}

pub(crate) fn c_zero_init(ty: Ty) -> &'static str {
    match ty {
        Ty::Scalar(ScalarTy::Bool) => "false",
        Ty::Scalar(ScalarTy::F32 | ScalarTy::F64) => "0.0",
        Ty::Scalar(_) => "0",
        Ty::V128U8 => "laser_v128_zero()",
        Ty::V256U8 => "laser_v256_zero()",
        _ => "{0}",
    }
}
