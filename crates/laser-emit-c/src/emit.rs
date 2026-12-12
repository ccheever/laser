//! Alive2-clean GNU/ISO C11 emitter + `@export_abi` `.h` and safe Rust `.rs` FFI generator.
//!
//! Key safety invariants verified from `LLP 0013.001` (Low*/EverParse), `LLP 0013.003` (Alive2),
//! and `LLP 0013.004` (Deegen):
//! - Zero-initializes every stack record, sum, and local (`= {0}`) so Clang never sees `undef`
//!   or uninitialized padding bytes.
//! - Honors `force_all_checks: bool` so Arm 2 (ASan/UBSan all-checks-forced) and Arm 1
//!   (`-O3` with Tier-1 proven checks deleted) compile from the exact same `TypedIR`.
//! - Keeps 2-word slices intact by value across `@export_abi` boundaries.
//! - Emits static `_Static_assert` layout checks verifying C11 struct size/alignment matches
//!   `laser-ir`'s `solve_record_layout` (and `IBSL v1` 8-byte stride!).
//! - Compiles with `-std=c11 -fno-strict-aliasing -ffp-contract=off -fno-fast-math -Werror=unknown-attributes`.
//!
//! @ref LLP 0011.000#6-c11-codegen-portable-simd--runtime-contract — C11 codegen

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use laser_ir::*;

use crate::emit_expr::c_zero_init;
use crate::ffi::{
    c_param_ty, c_ty, collect_fixed_arrays, emit_c_header_with_prefix,
    emit_rust_ffi_with_prefix, scalar_tag,
};
use crate::param_passing::ParamPassing;
use crate::rt_h::LASER_RT_H;

pub use crate::cc_driver::{
    compile_c_to_executable, compile_c_to_object, link_objects_with_c_driver,
};

/// Validate a C symbol prefix (`[A-Za-z_][A-Za-z0-9_]*`, non-empty ASCII).
pub fn is_valid_symbol_prefix(pfx: &str) -> bool {
    let mut chars = pfx.bytes();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return false;
    }
    chars.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

#[derive(Clone, Debug)]
pub struct EmitOptions {
    /// When `true` (Arm 2 ASan/UBSan oracle), ignore `unchecked = true` and emit EVERY check!
    pub force_all_checks: bool,
    /// When `true` (Step 4.0 deletion-soundness oracle, `LLP 0018.000 §1.1`), every site that
    /// `verify_t1` marked `unchecked = true` emits an assertion returning
    /// `LASER_TRAP_UNSOUND_DELETION (99u)` if violated on valid inputs!
    pub audit_deleted_checks: bool,
    /// When `true`, emit `static` internal linkage for non-exported helpers (Low* TU bundling).
    pub static_internal: bool,
    /// When `true` (`LLP 0014 §2 A3`), emit every function as `static LASER_ALWAYS_INLINE` inside
    /// a single-include C11 header so `ibex-vm/src/dispatch.c` inlines Laser handlers with zero
    /// function-call overhead and zero escaping context pointers!
    pub header_inline: bool,
    /// When `true` (`LLP 0020.000 §1.1`), emit `#include "laser_rt.h"` instead of inlining the
    /// full 700-line `LASER_RT_H` into the generated `.c` file (used by multi-file `--emit-abi`).
    pub external_rt_h: bool,
    /// Symbol prefix applied to Laser-owned C function/ROM symbols and header guards (`LLP 0025.000 Step 10.1`).
    /// Defaults to `"laser_"`. Does NOT rename `static` runtime helpers in `laser_rt.h` or safe Rust wrappers.
    pub symbol_prefix: String,
}

impl Default for EmitOptions {
    fn default() -> Self {
        Self {
            force_all_checks: false,
            audit_deleted_checks: false,
            static_internal: true,
            header_inline: false,
            external_rt_h: false,
            symbol_prefix: "laser_".to_string(),
        }
    }
}

pub struct EmittedBundle {
    pub c_source: String,
    pub c_header: String,
    pub rust_ffi: String,
    pub checks_emitted: u32,
    pub checks_elided: u32,
}

/// Emit ONLY the C11 source unit + check counts (skipping unused `.h`/`.rs` generation inside `SunfishCache`, `LLP 0025.000 Step 10.0`).
pub fn emit_c_source_only(module: &IrModule, opts: EmitOptions) -> (String, u32, u32) {
    let mut e = CEmitter {
        module,
        opts,
        c: String::with_capacity(8192),
        checks_emitted: 0,
        checks_elided: 0,
        tmp_id: 0,
        fn_has_affine_locals: false,
        fn_used_trap_label: false,
        error_cleanup_map: BTreeMap::new(),
        error_cleanup_order: Vec::new(),
    };
    e.emit_c_unit();
    (e.c, e.checks_elided, e.checks_emitted)
}

pub fn emit_module(module: &IrModule, opts: EmitOptions) -> EmittedBundle {
    let pfx = opts.symbol_prefix.clone();
    let (c_source, checks_elided, checks_emitted) = emit_c_source_only(module, opts);
    let c_header = emit_c_header_with_prefix(module, &pfx);
    let rust_ffi = emit_rust_ffi_with_prefix(module, &pfx);
    EmittedBundle {
        c_source,
        c_header,
        rust_ffi,
        checks_emitted,
        checks_elided,
    }
}

pub(crate) struct CEmitter<'a> {
    pub(crate) module: &'a IrModule,
    pub(crate) opts: EmitOptions,
    pub(crate) c: String,
    pub(crate) checks_emitted: u32,
    pub(crate) checks_elided: u32,
    pub(crate) tmp_id: u32,
    pub(crate) fn_has_affine_locals: bool,
    pub(crate) fn_used_trap_label: bool,
    pub(crate) error_cleanup_map: BTreeMap<Vec<LocalId>, usize>,
    pub(crate) error_cleanup_order: Vec<Vec<LocalId>>,
}

impl<'a> CEmitter<'a> {
    /// Emit a trap exit that cleans up live `AffineRaii` locals via `_laser_trap:` when present,
    /// or returns directly with zero overhead in functions without `Arena`/`Pool` locals.
    pub(crate) fn emit_trap_return(&mut self, code_expr: &str, _f: &IrFunction) -> String {
        if self.fn_has_affine_locals {
            self.fn_used_trap_label = true;
            format!("_trap_code = {code_expr}; goto _laser_trap;")
        } else {
            format!("return {code_expr};")
        }
    }

    pub(crate) fn check_trap_code(&self, unchecked: bool, normal_trap: &'static str) -> Option<&'static str> {
        if !unchecked || self.opts.force_all_checks {
            Some(normal_trap)
        } else if self.opts.audit_deleted_checks {
            Some("LASER_TRAP_UNSOUND_DELETION")
        } else {
            None
        }
    }

    /// Format a non-truncating bounds-check predicate `idx < 0 || (uint64_t)idx + width > len`
    /// (preventing `(uint32_t)(idx)` truncation on 64-bit or negative indices, `LLP 0018.000 §1.1`).
    pub(crate) fn bounds_fail_cond(
        &self,
        idx_expr: &PureExpr,
        idx_s: &str,
        width: u32,
        len_expr: &str,
        inclusive: bool,
    ) -> String {
        let is_signed = matches!(
            idx_expr.ty(),
            Ty::Scalar(ScalarTy::I32 | ScalarTy::I64)
        );
        let neg_guard = if is_signed {
            format!("(({idx_s}) < 0) || ")
        } else {
            String::new()
        };
        if width == 0 {
            if inclusive {
                format!("{neg_guard}((uint64_t)({idx_s}) > (uint64_t)({len_expr}))")
            } else {
                format!("{neg_guard}((uint64_t)({idx_s}) >= (uint64_t)({len_expr}))")
            }
        } else if width == 1 && !inclusive {
            format!("{neg_guard}((uint64_t)({idx_s}) >= (uint64_t)({len_expr}))")
        } else {
            // Overflow-safe `idx > len || (len - idx) < width` in uint64_t!
            format!(
                "{neg_guard}((uint64_t)({idx_s}) > (uint64_t)({len_expr}) || ((uint64_t)({len_expr}) - (uint64_t)({idx_s})) < {width}u)"
            )
        }
    }

    pub(crate) fn next_tmp(&mut self) -> u32 {
        let t = self.tmp_id;
        self.tmp_id += 1;
        t
    }

    fn emit_c_unit(&mut self) {
        let pfx = self.opts.symbol_prefix.clone();
        let pfx_upper = pfx.to_uppercase();
        let guard = format!(
            "{pfx_upper}INLINE_{}_H",
            self.module.name.replace('.', "_").to_uppercase()
        );
        if self.opts.header_inline {
            let _ = writeln!(
                self.c,
                "/* @generated by laserc --emit-inline-header (LLP 0014 §2 A3) — static inline C11 handlers for `{}` */",
                self.module.name
            );
            let _ = writeln!(self.c, "#ifndef {guard}\n#define {guard}\n");
        }
        if self.opts.external_rt_h {
            self.c.push_str("#include \"laser_rt.h\"\n\n");
        } else {
            self.c.push_str(LASER_RT_H);
            self.c.push('\n');
        }

        // 0. Emit inline `FixedArray[T, N]` wrapper structs (`LLP 0016 §1.5`, zero heap alloc).
        for (elem, len) in collect_fixed_arrays(self.module) {
            let name = format!("LaserFixed_{}_{}", scalar_tag(elem), len);
            let ety = c_ty(Ty::Scalar(elem), self.module);
            let _ = writeln!(
                self.c,
                "#ifndef LASER_FIXED_TY_{name}\n#define LASER_FIXED_TY_{name}\ntypedef struct {{ {ety} data[{len}]; }} {name};\n#endif"
            );
        }
        self.c.push('\n');

        // 1. Emit record & slab structs + `_Static_assert` layout parity checks.
        for r in &self.module.records {
            let ty_guard = format!("{pfx_upper}TY_{}", r.name);
            if self.opts.header_inline {
                let _ = writeln!(self.c, "#ifndef {ty_guard}\n#define {ty_guard}");
            }
            let _ = writeln!(self.c, "typedef struct {{");
            for f in &r.fields {
                let _ = writeln!(self.c, "    {} {};", c_ty(f.ty, self.module), f.name);
            }
            if r.fields.is_empty() {
                self.c.push_str("    uint8_t _empty;\n");
            }
            let _ = writeln!(self.c, "}} {};", r.name);
            if r.layout_kind == LayoutKind::SlabIbslV1 {
                let _ = writeln!(
                    self.c,
                    "typedef struct {{ const {} *ptr; uint32_t len; }} SlabView_{};",
                    r.name, r.name
                );
            }
            if r.size > 0 {
                let _ = writeln!(
                    self.c,
                    "_Static_assert(sizeof({}) == {}u, \"Laser layout size mismatch for {}\");",
                    r.name, r.size, r.name
                );
            }
            if self.opts.header_inline {
                let _ = writeln!(self.c, "#endif /* {ty_guard} */");
            }
            self.c.push('\n');
        }

        // 2. Emit algebraic sum types as flat tagged unions (zero heap allocation).
        for s in &self.module.sums {
            let ty_guard = format!("{pfx_upper}TY_{}", s.name);
            if self.opts.header_inline {
                let _ = writeln!(self.c, "#ifndef {ty_guard}\n#define {ty_guard}");
            }
            let _ = writeln!(self.c, "typedef struct {{");
            self.c.push_str("    uint32_t tag;\n");
            let has_payload = s.variants.iter().any(|v| !v.fields.is_empty());
            if has_payload {
                self.c.push_str("    union {\n");
                for v in &s.variants {
                    if !v.fields.is_empty() {
                        self.c.push_str("        struct {\n");
                        for (fname, fty) in &v.fields {
                            let _ = writeln!(
                                self.c,
                                "            {} {};",
                                c_ty(*fty, self.module),
                                fname
                            );
                        }
                        let _ = writeln!(self.c, "        }} v_{};", v.tag);
                    }
                }
                self.c.push_str("    } u;\n");
            }
            let _ = writeln!(self.c, "}} {};", s.name);
            if self.opts.header_inline {
                let _ = writeln!(self.c, "#endif /* {ty_guard} */");
            }
            self.c.push('\n');
        }

        // 2a. Emit module-scope ROM byte arrays (`LLP 0015.000 §1`, Fable Pass 2 #4):
        //     private `const` -> `static const uint8_t`, `pub const` -> non-static `const uint8_t`
        //     + `extern const uint8_t` in importing modules!
        for c in &self.module.consts {
            if let ConstVal::RomBytes(ref bs) = c.value {
                let qual = if c.is_pub { "" } else { "static " };
                let sz = bs.len().max(1);
                let lits: Vec<String> = bs.iter().map(|b| format!("{b}u")).collect();
                let _ = writeln!(
                    self.c,
                    "{qual}const uint8_t {pfx}rom_{}_{}[{sz}] = {{{}}};",
                    self.module.name.replace('.', "_"),
                    c.name,
                    if lits.is_empty() { "0u".into() } else { lits.join(", ") }
                );
            }
        }
        for r in &self.module.imported_roms {
            let sz = (r.len as usize).max(1);
            let _ = writeln!(
                self.c,
                "extern const uint8_t {pfx}rom_{}_{}[{sz}];",
                r.defining_mod.replace('.', "_"),
                r.name
            );
        }
        if !self.module.consts.is_empty() || !self.module.imported_roms.is_empty() {
            self.c.push('\n');
        }

        // 2b. Emit external prototypes for imported functions from sibling `.lsri` modules.
        for imp in &self.module.imported_fns {
            let _ = write!(self.c, "extern uint32_t {pfx}{}(", imp.name);
            let mut first = true;
            for (pname, pmode, pty, _) in &imp.params {
                if !first {
                    self.c.push_str(", ");
                }
                first = false;
                let _ = write!(self.c, "{} {pname}", c_param_ty(*pty, *pmode, self.module));
            }
            if imp.ret_ty != Ty::Scalar(ScalarTy::Unit) {
                if !first {
                    self.c.push_str(", ");
                }
                first = false;
                let _ = write!(self.c, "{} *out_ret", c_ty(imp.ret_ty, self.module));
            }
            if first {
                self.c.push_str("void");
            }
            self.c.push_str(");\n");
        }
        if !self.module.imported_fns.is_empty() {
            self.c.push('\n');
        }

        // 3. Emit forward prototypes for all functions (omitting private `test_*` in header-inline mode).
        for f in &self.module.functions {
            if self.opts.header_inline && !f.export_abi && f.name.starts_with("test_") {
                continue;
            }
            self.emit_fn_sig(f);
            self.c.push_str(";\n");
        }
        self.c.push('\n');

        // 4. Emit function definitions (matching prototype filter).
        for f in &self.module.functions {
            if self.opts.header_inline && !f.export_abi && f.name.starts_with("test_") {
                continue;
            }
            self.emit_fn_def(f);
        }
        if self.opts.header_inline {
            let _ = writeln!(self.c, "#endif /* {guard} */");
        }
    }

    fn emit_fn_sig(&mut self, f: &IrFunction) {
        let linkage = if self.opts.header_inline {
            "static LASER_ALWAYS_INLINE "
        } else if f.export_abi || !self.opts.static_internal {
            ""
        } else {
            "static "
        };
        let pfx = &self.opts.symbol_prefix;
        let _ = write!(self.c, "{linkage}uint32_t {pfx}{}(", f.name);
        let mut first = true;
        for &pid in &f.params {
            if !first {
                self.c.push_str(", ");
            }
            first = false;
            let l = &f.locals[pid.0 as usize];
            let _ = write!(self.c, "{} l_{}", c_param_ty(l.ty, l.mode, self.module), l.id.0);
        }
        if f.ret_ty != Ty::Scalar(ScalarTy::Unit) {
            if !first {
                self.c.push_str(", ");
            }
            first = false;
            let _ = write!(self.c, "{} *out_ret", c_ty(f.ret_ty, self.module));
        }
        if first {
            self.c.push_str("void");
        }
        self.c.push(')');
    }

    fn emit_fn_def(&mut self, f: &IrFunction) {
        self.emit_fn_sig(f);
        self.c.push_str(" {\n");

        // Track live `AffineRaii` locals owned by this frame so trap exits clean them up cleanly!
        let owned_affine: Vec<LocalId> = f
            .locals
            .iter()
            .filter(|l| {
                (!l.is_param || l.mode == laser_syntax::ParamMode::Move)
                    && matches!(
                        l.ty,
                        Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_)
                    )
            })
            .map(|l| l.id)
            .collect();
        self.fn_has_affine_locals = !owned_affine.is_empty();
        self.fn_used_trap_label = false;
        self.error_cleanup_map.clear();
        self.error_cleanup_order.clear();

        // Buffer the function body so `_trap_code` is emitted ONLY if `_laser_trap:` is actually
        // referenced (zero `-Wunused-variable` warnings when Lean deletes all traps!), and emit
        // `(void)l_N;` for non-param locals that are never read (zero `-Wunused-but-set-variable`)!
        let mut read_locals = BTreeSet::new();
        collect_read_locals_stmts(&f.body, &mut read_locals);
        for req in &f.requires {
            collect_read_locals_expr(req, &mut read_locals);
        }

        let outer_c = std::mem::take(&mut self.c);
        // Zero-initialize `out` Copy pointer params at function entry so partial/trap paths
        // never expose uninitialized bits (`LLP 0017.000 §1.1`).
        for &pid in &f.params {
            let l = &f.locals[pid.0 as usize];
            if l.mode == laser_syntax::ParamMode::Out && self.param_passing(pid, f) == ParamPassing::MutPtr {
                let _ = writeln!(self.c, "    memset(l_{}, 0, sizeof(*l_{}));", pid.0, pid.0);
            }
        }

        // Byte-range disjointness entry guard on `@export_abi` functions under `force_all_checks`
        // (ASan/UBSan Arm 2 — verifying Class-1 C-caller byte-range non-aliasing across all
        // mutable pointers & slices, while keeping `-O3` bodies pure `0 LASER_TRAP_*`!).
        if f.export_abi && self.opts.force_all_checks {
            self.emit_export_disjointness_checks(f);
        }

        // Entry `requires:` boundary checks (fail-closed, ISO C11 UB-free short-circuit lowering,
        // ALWAYS emitted on exported entry points — `LLP 0019.000 §1.2`).
        if f.export_abi || self.opts.force_all_checks {
            for req in &f.requires {
                let ok_id = self.next_tmp();
                let ok_var = format!("_cok_{ok_id}");
                let _ = writeln!(self.c, "    bool {ok_var} = true;");
                let cond = self.emit_contract_expr_checked(req, f, None, &ok_var, 1);
                let tr = self.emit_trap_return("LASER_TRAP_CONTRACT", f);
                let _ = writeln!(self.c, "    if (!{ok_var} || !({cond})) {{ {tr} }}");
            }
        }

        // Emit body statements.
        self.emit_stmts(&f.body, f, 1);
        let body_c = std::mem::replace(&mut self.c, outer_c);

        if self.fn_used_trap_label {
            self.c.push_str("    uint32_t _trap_code = LASER_OK;\n");
        }
        if !self.error_cleanup_order.is_empty() {
            self.c.push_str("    uint32_t _error_code = LASER_OK;\n");
        }

        // Zero-initialize non-param locals (Alive2 `undef`-free rule!).
        for l in &f.locals {
            if l.is_param {
                continue;
            }
            let ty_s = c_ty(l.ty, self.module);
            if ty_s == "void" {
                continue;
            }
            if matches!(l.ty, Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_)) {
                let _ = writeln!(
                    self.c,
                    "    {ty_s} l_{}; l_{}.data = NULL; l_{}.len = 0u; l_{}.cap = 0u; l_{}.desc.drop_fn = NULL;",
                    l.id.0, l.id.0, l.id.0, l.id.0, l.id.0
                );
            } else if matches!(l.ty, Ty::Pool(_)) {
                let _ = writeln!(
                    self.c,
                    "    {ty_s} l_{}; l_{}.heap_block = NULL; l_{}.len = 0u; l_{}.cap = 0u; l_{}.bump_next = 0u; l_{}.free_top = 0u; l_{}.desc.drop_fn = NULL;",
                    l.id.0, l.id.0, l.id.0, l.id.0, l.id.0, l.id.0, l.id.0
                );
            } else {
                let _ = writeln!(self.c, "    {ty_s} l_{} = {};", l.id.0, c_zero_init(l.ty));
            }
            if !read_locals.contains(&l.id) {
                let _ = writeln!(self.c, "    (void)l_{};", l.id.0);
            }
        }

        self.c.push_str(&body_c);

        if f.ret_ty == Ty::Scalar(ScalarTy::Unit) {
            self.c.push_str("    return LASER_OK;\n");
        }
        if self.fn_used_trap_label {
            self.c.push_str("_laser_trap:\n");
            let rev: Vec<LocalId> = owned_affine.into_iter().rev().collect();
            self.emit_explicit_drops(&rev, f, 1);
            self.c.push_str("    return _trap_code;\n");
        }
        // @ref LLP 0027.000#summary — shared error-cleanup labels emitted in deterministic
        // ascending numeric order (`_laser_error_0`, `_laser_error_1`, ...) for identical
        // ordered droppable local sets.
        let cleanups = std::mem::take(&mut self.error_cleanup_order);
        self.error_cleanup_map.clear();
        for (label, drops) in cleanups.into_iter().enumerate() {
            let _ = writeln!(self.c, "_laser_error_{label}:");
            self.emit_explicit_drops(&drops, f, 1);
            self.c.push_str("    return _error_code;\n");
        }
        self.c.push_str("}\n\n");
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
        PureExpr::WhenIs { scrutinee, body, .. } => {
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

fn collect_read_locals_stmts(stmts: &[IrStmt], out: &mut BTreeSet<LocalId>) {
    for s in stmts {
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
            IrStmt::SliceStore { slice, index, value, .. } => {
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
            IrStmt::FixedAsSlice { array, .. } => {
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
            IrStmt::ArenaClear { arena, .. } => {
                out.insert(*arena);
            }
            IrStmt::ArenaFill { arena, count, value, .. } => {
                out.insert(*arena);
                collect_read_locals_expr(count, out);
                collect_read_locals_expr(value, out);
            }
            IrStmt::ArenaGet { arena, index, .. } => {
                out.insert(*arena);
                collect_read_locals_expr(index, out);
            }
            IrStmt::ArenaSet { arena, index, value, .. } => {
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
            IrStmt::PoolUpdate { pool, handle, value, .. } => {
                out.insert(*pool);
                collect_read_locals_expr(handle, out);
                collect_read_locals_expr(value, out);
            }
            IrStmt::CageLoad { cage, offset, .. } => {
                out.insert(*cage);
                collect_read_locals_expr(offset, out);
            }
            IrStmt::CageStoreBarrier { cage, offset, value, .. } => {
                out.insert(*cage);
                collect_read_locals_expr(offset, out);
                collect_read_locals_expr(value, out);
            }
            IrStmt::Call { args, on_err_drops, .. }
            | IrStmt::BuiltinCall { args, on_err_drops, .. } => {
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
            IrStmt::If { cond, then_body, else_body, .. } => {
                collect_read_locals_expr(cond, out);
                collect_read_locals_stmts(then_body, out);
                collect_read_locals_stmts(else_body, out);
            }
            IrStmt::ForCounted { start, end, body, .. } => {
                collect_read_locals_expr(start, out);
                collect_read_locals_expr(end, out);
                collect_read_locals_stmts(body, out);
            }
            IrStmt::While { cond, body, .. } => {
                collect_read_locals_expr(cond, out);
                collect_read_locals_stmts(body, out);
            }
            IrStmt::WithLock { root, init_call, body, .. } => {
                out.insert(*root);
                if let Some(ic) = init_call {
                    collect_read_locals_stmts(std::slice::from_ref(ic.as_ref()), out);
                }
                collect_read_locals_stmts(body, out);
            }
            IrStmt::Match { scrutinee, arms, .. } => {
                collect_read_locals_expr(scrutinee, out);
                for a in arms {
                    collect_read_locals_stmts(&a.body, out);
                }
            }
            IrStmt::SwitchInt { scrutinee, arms, default, .. } => {
                collect_read_locals_expr(scrutinee, out);
                for a in arms {
                    collect_read_locals_stmts(&a.body, out);
                }
                collect_read_locals_stmts(default, out);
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
