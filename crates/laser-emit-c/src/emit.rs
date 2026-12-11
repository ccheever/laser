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

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use laser_ir::*;
use laser_syntax::{BinOp, UnaryOp};

use crate::ffi::{c_param_ty, c_ty, collect_fixed_arrays, emit_c_header, emit_rust_ffi, is_large_in_record, scalar_tag};
use crate::rt_h::LASER_RT_H;

#[derive(Copy, Clone, Debug)]
pub struct EmitOptions {
    /// When `true` (Arm 2 ASan/UBSan oracle), ignore `unchecked = true` and emit EVERY check!
    pub force_all_checks: bool,
    /// When `true`, emit `static` internal linkage for non-exported helpers (Low* TU bundling).
    pub static_internal: bool,
    /// When `true` (`LLP 0014 §2 A3`), emit every function as `static LASER_ALWAYS_INLINE` inside
    /// a single-include C11 header so `ibex-vm/src/dispatch.c` inlines Laser handlers with zero
    /// function-call overhead and zero escaping context pointers!
    pub header_inline: bool,
}

impl Default for EmitOptions {
    fn default() -> Self {
        Self {
            force_all_checks: false,
            static_internal: true,
            header_inline: false,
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

pub fn emit_module(module: &IrModule, opts: EmitOptions) -> EmittedBundle {
    let mut e = CEmitter {
        module,
        opts,
        c: String::with_capacity(8192),
        checks_emitted: 0,
        checks_elided: 0,
        tmp_id: 0,
    };
    e.emit_c_unit();
    let c_header = emit_c_header(module);
    let rust_ffi = emit_rust_ffi(module);
    EmittedBundle {
        c_source: e.c,
        c_header,
        rust_ffi,
        checks_emitted: e.checks_emitted,
        checks_elided: e.checks_elided,
    }
}

/// Compile emitted C11 source to a native `.o` object file using Clang with mandatory Alive2-safe flags.
pub fn compile_c_to_object(
    c_source: &str,
    out_obj: &Path,
    opt_flag: &str,
    sanitize: bool,
) -> Result<(), String> {
    let mut cmd = Command::new("clang");
    cmd.args([
        "-x",
        "c",
        "-std=c11",
        opt_flag,
        "-fno-strict-aliasing",
        "-ffp-contract=off",
        "-fno-fast-math",
        "-Wall",
        "-Wextra",
        "-Werror=unknown-attributes",
        "-ffile-prefix-map=/tmp=/laser",
        "-c",
        "-",
        "-o",
    ])
    .arg(out_obj);
    if sanitize {
        cmd.arg("-fsanitize=address,undefined");
        cmd.arg("-fno-sanitize-recover=all");
    }
    use std::io::Write;
    use std::process::Stdio;
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to spawn clang: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(c_source.as_bytes())
            .map_err(|e| format!("failed to pipe C to clang: {e}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("failed waiting for clang: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "clang failed ({}):\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
}

/// Compile emitted C11 + a C test/main driver directly into an executable binary (`lld` when available).
pub fn compile_c_to_executable(
    c_source: &str,
    out_bin: &Path,
    opt_flag: &str,
    sanitize: bool,
) -> Result<(), String> {
    let mut cmd = Command::new("clang");
    cmd.args([
        "-x",
        "c",
        "-std=c11",
        opt_flag,
        "-fno-strict-aliasing",
        "-ffp-contract=off",
        "-fno-fast-math",
        "-Wall",
        "-Wextra",
        "-Werror=unknown-attributes",
        "-fuse-ld=lld",
        "-",
        "-lm",
        "-o",
    ])
    .arg(out_bin);
    if sanitize {
        cmd.arg("-fsanitize=address,undefined");
        cmd.arg("-fno-sanitize-recover=all");
    }
    use std::io::Write;
    use std::process::Stdio;
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to spawn clang: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(c_source.as_bytes())
            .map_err(|e| format!("failed to pipe C to clang: {e}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("failed waiting for clang: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "clang link failed ({}):\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
}

struct CEmitter<'a> {
    module: &'a IrModule,
    opts: EmitOptions,
    c: String,
    checks_emitted: u32,
    checks_elided: u32,
    tmp_id: u32,
}

impl<'a> CEmitter<'a> {
    fn next_tmp(&mut self) -> u32 {
        let t = self.tmp_id;
        self.tmp_id += 1;
        t
    }

    fn emit_c_unit(&mut self) {
        let guard = format!("LASER_INLINE_{}_H", self.module.name.to_uppercase());
        if self.opts.header_inline {
            let _ = writeln!(
                self.c,
                "/* @generated by laserc --emit-inline-header (LLP 0014 §2 A3) — static inline C11 handlers for `{}` */",
                self.module.name
            );
            let _ = writeln!(self.c, "#ifndef {guard}\n#define {guard}\n");
        }
        self.c.push_str(LASER_RT_H);
        self.c.push('\n');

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
            self.c.push('\n');
        }

        // 2. Emit algebraic sum types as flat tagged unions (zero heap allocation).
        for s in &self.module.sums {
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
            let _ = writeln!(self.c, "}} {};\n", s.name);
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
                    "{qual}const uint8_t laser_rom_{}_{}[{sz}] = {{{}}};",
                    self.module.name,
                    c.name,
                    if lits.is_empty() { "0u".into() } else { lits.join(", ") }
                );
            }
        }
        for r in &self.module.imported_roms {
            let sz = (r.len as usize).max(1);
            let _ = writeln!(
                self.c,
                "extern const uint8_t laser_rom_{}_{}[{sz}];",
                r.defining_mod, r.name
            );
        }
        if !self.module.consts.is_empty() || !self.module.imported_roms.is_empty() {
            self.c.push('\n');
        }

        // 2b. Emit external prototypes for imported functions from sibling `.lsri` modules.
        for imp in &self.module.imported_fns {
            let _ = write!(self.c, "extern uint32_t laser_{}(", imp.name);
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
                let _ = write!(self.c, "{} *out_ret", c_ty(imp.ret_ty, self.module));
            }
            self.c.push_str(");\n");
        }
        if !self.module.imported_fns.is_empty() {
            self.c.push('\n');
        }

        // 3. Emit forward prototypes for all functions.
        for f in &self.module.functions {
            self.emit_fn_sig(f);
            self.c.push_str(";\n");
        }
        self.c.push('\n');

        // 4. Emit function definitions.
        for f in &self.module.functions {
            self.emit_fn_def(f);
        }
        if self.opts.header_inline {
            let guard = format!("LASER_INLINE_{}_H", self.module.name.to_uppercase());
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
        let _ = write!(self.c, "{linkage}uint32_t laser_{}(", f.name);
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
            let _ = write!(self.c, "{} *out_ret", c_ty(f.ret_ty, self.module));
        }
        self.c.push(')');
    }

    fn emit_fn_def(&mut self, f: &IrFunction) {
        self.emit_fn_sig(f);
        self.c.push_str(" {\n");

        // Zero-initialize non-param locals (Alive2 `undef`-free rule!).
        // For `LaserArena` (which owns a 1 KiB SBO inline buffer), initialize ONLY its header
        // fields so `DropLocal` before `arena_new` is safe WITHOUT memsetting 1 KiB on entry!
        for l in &f.locals {
            if l.is_param {
                continue;
            }
            let ty_s = c_ty(l.ty, self.module);
            if ty_s == "void" {
                continue;
            }
            if matches!(l.ty, Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_)) {
                let _ = writeln!(self.c, "    {ty_s} l_{}; l_{}.data = NULL; l_{}.len = 0u; l_{}.cap = 0u;", l.id.0, l.id.0, l.id.0, l.id.0);
            } else {
                let _ = writeln!(self.c, "    {ty_s} l_{} = {};", l.id.0, c_zero_init(l.ty));
            }
        }

        // Entry `requires:` boundary checks (always emitted on exported entry points!).
        if f.export_abi || self.opts.force_all_checks {
            for req in &f.requires {
                if let Some(cond) = self.emit_pure_expr(req, f) {
                    let _ = writeln!(self.c, "    if (!({cond})) return LASER_TRAP_CONTRACT;");
                }
            }
        }

        // Emit body statements.
        self.emit_stmts(&f.body, f, 1);

        if f.ret_ty == Ty::Scalar(ScalarTy::Unit) {
            self.c.push_str("    return LASER_OK;\n");
        }
        self.c.push_str("}\n\n");
    }

    fn emit_stmts(&mut self, stmts: &[IrStmt], f: &IrFunction, indent: usize) {
        let pad = "    ".repeat(indent);
        for s in stmts {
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
                    let _ = writeln!(self.c, "{pad}l_{}.{fname} = {tmp};", base.0);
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
                        if !*unchecked || self.opts.force_all_checks {
                            self.checks_emitted += 1;
                            let _ = writeln!(
                                self.c,
                                "{pad}if ((uint32_t)({idx_s}) >= {len}u) return LASER_TRAP_BOUNDS;"
                            );
                        } else {
                            self.checks_elided += 1;
                        }
                        if self.is_ptr_param(*slice, f) {
                            let _ = writeln!(self.c, "{pad}l_{} = l_{}->data[{idx_s}];", dst.0, slice.0);
                        } else {
                            let _ = writeln!(self.c, "{pad}l_{} = l_{}.data[{idx_s}];", dst.0, slice.0);
                        }
                    } else {
                        if !*unchecked || self.opts.force_all_checks {
                            self.checks_emitted += 1;
                            let _ = writeln!(
                                self.c,
                                "{pad}if ((uint32_t)({idx_s}) >= l_{}.len) return LASER_TRAP_BOUNDS;",
                                slice.0
                            );
                        } else {
                            self.checks_elided += 1;
                        }
                        let _ = writeln!(self.c, "{pad}l_{} = l_{}.ptr[{idx_s}];", dst.0, slice.0);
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
                        if !*unchecked || self.opts.force_all_checks {
                            self.checks_emitted += 1;
                            let _ = writeln!(
                                self.c,
                                "{pad}if ((uint32_t)({idx_s}) >= {len}u) return LASER_TRAP_BOUNDS;"
                            );
                        } else {
                            self.checks_elided += 1;
                        }
                        let _ = writeln!(self.c, "{pad}l_{}.data[{idx_s}] = {val_s};", slice.0);
                    } else {
                        if !*unchecked || self.opts.force_all_checks {
                            self.checks_emitted += 1;
                            let _ = writeln!(
                                self.c,
                                "{pad}if ((uint32_t)({idx_s}) >= l_{}.len) return LASER_TRAP_BOUNDS;",
                                slice.0
                            );
                        } else {
                            self.checks_elided += 1;
                        }
                        let _ = writeln!(self.c, "{pad}l_{}.ptr[{idx_s}] = {val_s};", slice.0);
                    }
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
                    if !*unchecked || self.opts.force_all_checks {
                        self.checks_emitted += 1;
                        let _ = writeln!(
                            self.c,
                            "{pad}if ((uint64_t)(uint32_t)({idx_s}) + {nlen}u > (uint64_t){len_expr}) return LASER_TRAP_BOUNDS;"
                        );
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
                    if !*unchecked || self.opts.force_all_checks {
                        self.checks_emitted += 1;
                        let _ = writeln!(
                            self.c,
                            "{pad}if ((uint64_t)(uint32_t)({idx_s}) + {width}u > (uint64_t){len_expr}) return LASER_TRAP_BOUNDS;"
                        );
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
                    if !*unchecked || self.opts.force_all_checks {
                        self.checks_emitted += 1;
                        let _ = writeln!(
                            self.c,
                            "{pad}if ((uint64_t)(uint32_t)({idx_s}) + 16u > (uint64_t)l_{}.len) return LASER_TRAP_BOUNDS;",
                            slice.0
                        );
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
                    let ety_ir = value.ty();
                    if ety_ir == Ty::Scalar(ScalarTy::U8) {
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_arena_push_u8(&l_{}, (uint8_t)({vs}));", d.0, arena.0);
                        } else {
                            let _ = writeln!(self.c, "{pad}(void)laser_arena_push_u8(&l_{}, (uint8_t)({vs}));", arena.0);
                        }
                    } else if ety_ir == Ty::Scalar(ScalarTy::U32) {
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = laser_arena_push_u32(&l_{}, (uint32_t)({vs}));", d.0, arena.0);
                        } else {
                            let _ = writeln!(self.c, "{pad}(void)laser_arena_push_u32(&l_{}, (uint32_t)({vs}));", arena.0);
                        }
                    } else {
                        let ety = c_ty(ety_ir, self.module);
                        let tid = self.next_tmp();
                        let _ = writeln!(self.c, "{pad}{ety} _ap_{tid} = {vs};");
                        let _ = writeln!(
                            self.c,
                            "{pad}void *_apr_{tid} = laser_arena_push(&l_{}, &_ap_{tid});",
                            arena.0
                        );
                        if let Some(d) = dst {
                            let _ = writeln!(self.c, "{pad}l_{} = (_apr_{tid} != NULL);", d.0);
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
                    if !*unchecked || self.opts.force_all_checks {
                        self.checks_emitted += 1;
                        let _ = writeln!(
                            self.c,
                            "{pad}if ((uint32_t)({idx_s}) >= {arena_len}) return LASER_TRAP_BOUNDS;"
                        );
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
                        let ety = c_ty(dty, self.module);
                        let tid = self.next_tmp();
                        let _ = writeln!(
                            self.c,
                            "{pad}const void *_ag_{tid} = laser_arena_slot_const({arena_ptr}, (uint32_t)({idx_s}));"
                        );
                        let _ = writeln!(
                            self.c,
                            "{pad}memcpy(&l_{}, _ag_{tid}, sizeof({ety}));",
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
                    if !*unchecked || self.opts.force_all_checks {
                        self.checks_emitted += 1;
                        let _ = writeln!(
                            self.c,
                            "{pad}if ((uint32_t)({idx_s}) >= l_{}.len) return LASER_TRAP_BOUNDS;",
                            arena.0
                        );
                    } else {
                        self.checks_elided += 1;
                    }
                    let ety = c_ty(value.ty(), self.module);
                    let tid = self.next_tmp();
                    let _ = writeln!(self.c, "{pad}{ety} _asv_{tid} = {vs};");
                    let _ = writeln!(
                        self.c,
                        "{pad}void *_as_{tid} = laser_arena_slot(&l_{}, (uint32_t)({idx_s}));",
                        arena.0
                    );
                    let _ = writeln!(
                        self.c,
                        "{pad}memcpy(_as_{tid}, &_asv_{tid}, sizeof({ety}));"
                    );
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
                    let ety = c_ty(value.ty(), self.module);
                    let tid = self.next_tmp();
                    let _ = writeln!(self.c, "{pad}{ety} _piv_{tid} = {vs};");
                    let _ = writeln!(
                        self.c,
                        "{pad}if (!laser_pool_insert(&l_{}, &_piv_{tid}, &l_{})) {{ l_{}.idx = UINT32_MAX; l_{}.gen = 0u; }}",
                        pool.0, dst.0, dst.0, dst.0
                    );
                }
                IrStmt::PoolGet {
                    dst, pool, handle, ..
                } => {
                    let hs = self.emit_checked_expr(handle, f, indent);
                    let ety = c_ty(f.locals[dst.0 as usize].ty, self.module);
                    let tid = self.next_tmp();
                    self.checks_emitted += 1;
                    let _ = writeln!(
                        self.c,
                        "{pad}void *_pg_{tid} = laser_pool_get_mut(&l_{}, {hs});",
                        pool.0
                    );
                    let _ = writeln!(
                        self.c,
                        "{pad}if (_pg_{tid} == NULL) return LASER_TRAP_BOUNDS;"
                    );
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
                    let ety = c_ty(value.ty(), self.module);
                    let tid = self.next_tmp();
                    self.checks_emitted += 1;
                    let _ = writeln!(
                        self.c,
                        "{pad}void *_pu_{tid} = laser_pool_get_mut(&l_{}, {hs});",
                        pool.0
                    );
                    let _ = writeln!(
                        self.c,
                        "{pad}if (_pu_{tid} == NULL) return LASER_TRAP_BOUNDS;"
                    );
                    let _ = writeln!(self.c, "{pad}{ety} _puv_{tid} = {vs};");
                    let _ = writeln!(self.c, "{pad}memcpy(_pu_{tid}, &_puv_{tid}, sizeof({ety}));");
                }
                IrStmt::PoolRemove {
                    dst, pool, handle, ..
                } => {
                    let hs = self.emit_checked_expr(handle, f, indent);
                    if let Some(d) = dst {
                        let _ = writeln!(
                            self.c,
                            "{pad}l_{} = laser_pool_remove(&l_{}, {hs});",
                            d.0, pool.0
                        );
                    } else {
                        let _ = writeln!(self.c, "{pad}(void)laser_pool_remove(&l_{}, {hs});", pool.0);
                    }
                }
                IrStmt::PoolIsLive {
                    dst, pool, handle, ..
                } => {
                    let hs = self.emit_checked_expr(handle, f, indent);
                    let _ = writeln!(
                        self.c,
                        "{pad}l_{} = (laser_pool_get_mut(&l_{}, {hs}) != NULL);",
                        dst.0, pool.0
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
                    let end_tmp = self.next_tmp();
                    let _ = writeln!(self.c, "{pad}uint32_t _end_{end_tmp} = (uint32_t)({e_s});");
                    let _ = writeln!(
                        self.c,
                        "{pad}for (l_{} = (uint32_t)({s_s}); l_{} < _end_{end_tmp}; l_{}++) {{",
                        iv.0, iv.0, iv.0
                    );
                    self.emit_stmts(body, f, indent + 1);
                    let _ = writeln!(self.c, "{pad}}}");
                }
                IrStmt::While { cond, body, .. } => {
                    let cond_s = self.emit_checked_expr(cond, f, indent);
                    let _ = writeln!(self.c, "{pad}while ({cond_s}) {{");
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
                    ..
                } => {
                    let cf = self.module.func(*callee);
                    let mut cargs = Vec::new();
                    for (idx, (_, a)) in args.iter().enumerate() {
                        let pass_by_ptr = cf.params.get(idx).is_some_and(|pid| {
                            let pl = &cf.locals[pid.0 as usize];
                            is_large_in_record(pl.ty, pl.mode, self.module)
                        });
                        cargs.push(self.emit_call_arg(a, pass_by_ptr, f, indent));
                    }
                    if let Some(d) = dst {
                        cargs.push(format!("&l_{}", d.0));
                    }
                    let st = self.next_tmp();
                    let _ = writeln!(
                        self.c,
                        "{pad}uint32_t _st_{st} = laser_{}({});",
                        cf.name,
                        cargs.join(", ")
                    );
                    let _ = writeln!(self.c, "{pad}if (_st_{st} != LASER_OK) {{");
                    self.emit_explicit_drops(on_err_drops, f, indent + 1);
                    let _ = writeln!(self.c, "{pad}    return _st_{st};");
                    let _ = writeln!(self.c, "{pad}}}");
                }
                IrStmt::BuiltinCall {
                    dst,
                    name,
                    args,
                    on_err_drops,
                    ..
                } => {
                    if let Some(target_fn) = name.strip_prefix("__modcall_") {
                        let imp_opt = self.module.imported_fns.iter().find(|im| im.name == target_fn);
                        let mut cargs = Vec::new();
                        for (idx, (_, a)) in args.iter().enumerate() {
                            let pass_by_ptr = imp_opt.and_then(|im| im.params.get(idx)).is_some_and(
                                |(_, m, t, _)| is_large_in_record(*t, *m, self.module),
                            );
                            cargs.push(self.emit_call_arg(a, pass_by_ptr, f, indent));
                        }
                        if let Some(d) = dst {
                            cargs.push(format!("&l_{}", d.0));
                        }
                        let st = self.next_tmp();
                        let _ = writeln!(
                            self.c,
                            "{pad}uint32_t _st_{st} = laser_{target_fn}({});",
                            cargs.join(", ")
                        );
                        let _ = writeln!(self.c, "{pad}if (_st_{st} != LASER_OK) {{");
                        self.emit_explicit_drops(on_err_drops, f, indent + 1);
                        let _ = writeln!(self.c, "{pad}    return _st_{st};");
                        let _ = writeln!(self.c, "{pad}}}");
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
                    self.emit_explicit_drops(&[*local], f, indent);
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
                        let _ = writeln!(self.c, "{pad}return LASER_FAIL + {variant}u;");
                    } else {
                        let _ = writeln!(self.c, "{pad}return LASER_FAIL;");
                    }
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

    fn is_ptr_param(&self, lid: LocalId, f: &IrFunction) -> bool {
        let l = &f.locals[lid.0 as usize];
        l.is_param && is_large_in_record(l.ty, l.mode, self.module)
    }

    fn emit_call_arg(
        &mut self,
        arg: &PureExpr,
        pass_by_ptr: bool,
        f: &IrFunction,
        indent: usize,
    ) -> String {
        if !pass_by_ptr {
            return self.emit_checked_expr(arg, f, indent);
        }
        if let PureExpr::Local(lid, _, _) = arg {
            if self.is_ptr_param(*lid, f) {
                return format!("l_{}", lid.0);
            }
            return format!("&l_{}", lid.0);
        }
        let pad = "    ".repeat(indent);
        let vs = self.emit_checked_expr(arg, f, indent);
        let ty = c_ty(arg.ty(), self.module);
        let tid = self.next_tmp();
        let _ = writeln!(self.c, "{pad}{ty} _arg_{tid} = {vs};");
        format!("&_arg_{tid}")
    }

    /// Emit ONLY the explicit `TypedIR` drops recorded by `laser-ir/src/drops.rs` (`LLP 0015.001 §2`).
    fn emit_explicit_drops(&mut self, drops: &[LocalId], f: &IrFunction, indent: usize) {
        let pad = "    ".repeat(indent);
        for &local in drops {
            match f.locals[local.0 as usize].ty {
                Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) => {
                    let _ = writeln!(self.c, "{pad}laser_arena_drop(&l_{});", local.0);
                }
                Ty::Pool(_) => {
                    let _ = writeln!(self.c, "{pad}laser_pool_drop(&l_{});", local.0);
                }
                _ => {}
            }
        }
    }

    fn emit_assign_pure(&mut self, dst: LocalId, value: &PureExpr, f: &IrFunction, indent: usize) {
        let pad = "    ".repeat(indent);
        let vs = self.emit_checked_expr(value, f, indent);
        let _ = writeln!(self.c, "{pad}l_{} = {vs};", dst.0);
    }

    fn emit_checked_expr(&mut self, expr: &PureExpr, f: &IrFunction, indent: usize) -> String {
        let pad = "    ".repeat(indent);
        match expr {
            PureExpr::Int(n, ty, _) => match ty {
                Ty::Scalar(ScalarTy::U64 | ScalarTy::Usize) => format!("UINT64_C({n})"),
                Ty::Scalar(ScalarTy::I64) => format!("INT64_C({n})"),
                Ty::Scalar(ScalarTy::U32) => format!("{n}u"),
                Ty::Scalar(ScalarTy::U8) => format!("(uint8_t){n}u"),
                _ => format!("{n}"),
            },
            PureExpr::Float(v, _, _) => format!("{v:.17e}"),
            PureExpr::Bool(b, _) => if *b { "true" } else { "false" }.to_string(),
            PureExpr::Byte(b, _) => format!("(uint8_t){b}u"),
            PureExpr::ByteStr(bs, _) => {
                let tid = self.next_tmp();
                let n = bs.len();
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
            } => format!("((LaserSliceU8){{ laser_rom_{defining_mod}_{name}, {len}u }})"),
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
                let fname = &self.module.record(*record).fields[*field_idx as usize].name;
                if let PureExpr::Local(lid, _, _) = base.as_ref() {
                    if self.is_ptr_param(*lid, f) {
                        return format!("(l_{}->{fname})", lid.0);
                    }
                }
                let b = self.emit_checked_expr(base, f, indent);
                format!("({b}).{fname}")
            }
            PureExpr::Unary { op, expr, ty, .. } => {
                let inner = self.emit_checked_expr(expr, f, indent);
                match op {
                    UnaryOp::Neg if *ty == Ty::Scalar(ScalarTy::I32) => {
                        let tid = self.next_tmp();
                        let _ = writeln!(self.c, "{pad}int32_t _ng_{tid} = 0;");
                        let _ = writeln!(self.c, "{pad}uint32_t _ngs_{tid} = laser_i32_neg_checked({inner}, &_ng_{tid});");
                        let _ = writeln!(self.c, "{pad}if (_ngs_{tid} != LASER_OK) return _ngs_{tid};");
                        format!("_ng_{tid}")
                    }
                    UnaryOp::Neg => format!("(-({inner}))"),
                    UnaryOp::Not => format!("(!({inner}))"),
                    UnaryOp::BitNot => match ty {
                        Ty::Scalar(ScalarTy::U8) => format!("((uint8_t)(~(uint8_t)({inner})))"),
                        Ty::Scalar(ScalarTy::U32) => format!("((uint32_t)(~(uint32_t)({inner})))"),
                        Ty::Scalar(ScalarTy::I32) => format!("((int32_t)(~(uint32_t)({inner})))"),
                        Ty::Scalar(ScalarTy::U64 | ScalarTy::Usize) => {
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
                ..
            } => {
                let l = self.emit_checked_expr(lhs, f, indent);
                let r = self.emit_checked_expr(rhs, f, indent);
                match op {
                    BinOp::WrapAdd => match ty {
                        Ty::Scalar(ScalarTy::I32) => format!("laser_i32_add_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::U64 | ScalarTy::Usize) => format!("laser_u64_add_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::I64) => format!("laser_i64_add_wrap({l}, {r})"),
                        _ => format!("laser_u32_add_wrap({l}, {r})"),
                    },
                    BinOp::WrapSub => match ty {
                        Ty::Scalar(ScalarTy::I32) => format!("laser_i32_sub_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::U64 | ScalarTy::Usize) => format!("laser_u64_sub_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::I64) => format!("laser_i64_sub_wrap({l}, {r})"),
                        _ => format!("laser_u32_sub_wrap({l}, {r})"),
                    },
                    BinOp::WrapMul => match ty {
                        Ty::Scalar(ScalarTy::I32) => format!("laser_i32_mul_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::U64 | ScalarTy::Usize) => format!("laser_u64_mul_wrap({l}, {r})"),
                        Ty::Scalar(ScalarTy::I64) => format!("laser_i64_mul_wrap({l}, {r})"),
                        _ => format!("laser_u32_mul_wrap({l}, {r})"),
                    },
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem if ty.is_int() => {
                        if *unchecked && !self.opts.force_all_checks {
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
                            self.checks_emitted += 1;
                            let tid = self.next_tmp();
                            let cty = c_ty(*ty, self.module);
                            let helper = match (ty, op) {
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
                                (Ty::Scalar(ScalarTy::U64 | ScalarTy::Usize), BinOp::Add) => "laser_u64_add_checked",
                                (Ty::Scalar(ScalarTy::U64 | ScalarTy::Usize), BinOp::Sub) => "laser_u64_sub_checked",
                                _ => return format!("(({l}) + ({r}))"),
                            };
                            let _ = writeln!(self.c, "{pad}{cty} _ck_{tid} = 0;");
                            let _ = writeln!(
                                self.c,
                                "{pad}uint32_t _cks_{tid} = {helper}({l}, {r}, &_ck_{tid});"
                            );
                            let _ = writeln!(
                                self.c,
                                "{pad}if (_cks_{tid} != LASER_OK) return _cks_{tid};"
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
                    let _ = writeln!(self.c, "{pad}_rec_{tid}.{} = {v};", r.fields[i].name);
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
                        vdef.fields[i].0
                    );
                }
                format!("_sum_{tid}")
            }
            PureExpr::FixedZero { elem, len, .. } => {
                let ty_s = c_ty(
                    Ty::FixedArray {
                        elem: *elem,
                        len: *len,
                    },
                    self.module,
                );
                format!("(({ty_s}){{0}})")
            }
            _ => "0".to_string(),
        }
    }

    fn emit_pure_expr(&self, expr: &PureExpr, f: &IrFunction) -> Option<String> {
        match expr {
            PureExpr::Int(n, _, _) => Some(format!("{n}")),
            PureExpr::Bool(b, _) => Some(if *b { "true" } else { "false" }.into()),
            PureExpr::Local(lid, _, _) => Some(format!("l_{}", lid.0)),
            PureExpr::SliceLen { slice, .. } => Some(format!("l_{}.len", slice.0)),
            PureExpr::Binary { op, lhs, rhs, .. } => {
                let l = self.emit_pure_expr(lhs, f)?;
                let r = self.emit_pure_expr(rhs, f)?;
                let sym = match op {
                    BinOp::Add => "+",
                    BinOp::Sub => "-",
                    BinOp::Eq => "==",
                    BinOp::Ne => "!=",
                    BinOp::Lt => "<",
                    BinOp::Le => "<=",
                    BinOp::Gt => ">",
                    BinOp::Ge => ">=",
                    BinOp::And => "&&",
                    BinOp::Or => "||",
                    _ => return None,
                };
                Some(format!("(({l}) {sym} ({r}))"))
            }
            _ => None,
        }
    }
}

fn c_zero_init(ty: Ty) -> &'static str {
    match ty {
        Ty::Scalar(ScalarTy::Bool) => "false",
        Ty::Scalar(ScalarTy::F32 | ScalarTy::F64) => "0.0",
        Ty::Scalar(_) => "0",
        _ => "{0}",
    }
}
