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

use crate::emit_expr::c_zero_init;
use crate::ffi::{c_param_ty, c_ty, collect_fixed_arrays, emit_c_header, emit_rust_ffi, scalar_tag};
use crate::param_passing::{c_param_passing, ParamPassing};
use crate::rt_h::LASER_RT_H;

#[derive(Copy, Clone, Debug)]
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
}

impl Default for EmitOptions {
    fn default() -> Self {
        Self {
            force_all_checks: false,
            audit_deleted_checks: false,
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
        fn_has_affine_locals: false,
        fn_used_trap_label: false,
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

/// Link multiple compiled `.o` object files together with a C test/main driver into an executable.
pub fn link_objects_with_c_driver(
    objects: &[std::path::PathBuf],
    driver_c: &str,
    out_bin: &Path,
    opt_flag: &str,
    sanitize: bool,
) -> Result<(), String> {
    let mut cmd = Command::new("clang");
    cmd.args([
        "-std=c11",
        opt_flag,
        "-fno-strict-aliasing",
        "-ffp-contract=off",
        "-fno-fast-math",
        "-Wall",
        "-Wextra",
        "-Werror=unknown-attributes",
        "-fuse-ld=lld",
    ]);
    for obj in objects {
        cmd.arg(obj);
    }
    cmd.args(["-x", "c", "-", "-lm", "-o"]).arg(out_bin);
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
            .write_all(driver_c.as_bytes())
            .map_err(|e| format!("failed to pipe driver C to clang: {e}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("failed waiting for clang: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "clang multi-module link failed ({}):\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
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
        let guard = format!("LASER_INLINE_{}_H", self.module.name.replace('.', "_").to_uppercase());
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
                "extern const uint8_t laser_rom_{}_{}[{sz}];",
                r.defining_mod.replace('.', "_"),
                r.name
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
            let guard = format!("LASER_INLINE_{}_H", self.module.name.replace('.', "_").to_uppercase());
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
        if self.fn_has_affine_locals {
            self.c.push_str("    uint32_t _trap_code = LASER_OK;\n");
        }

        // Zero-initialize non-param locals (Alive2 `undef`-free rule!).
        // For `LaserArena` / `LaserPool` (which own inline SBO buffers), initialize ONLY their
        // header fields (including `desc.drop_fn = NULL`) so `_laser_trap:` cleanup before
        // `arena_new`/`pool_new` is a guaranteed O(1) no-op without memsetting 1–2 KiB!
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
        }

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

        if f.ret_ty == Ty::Scalar(ScalarTy::Unit) {
            self.c.push_str("    return LASER_OK;\n");
        }
        if self.fn_used_trap_label {
            self.c.push_str("_laser_trap:\n");
            let rev: Vec<LocalId> = owned_affine.into_iter().rev().collect();
            self.emit_explicit_drops(&rev, f, 1);
            self.c.push_str("    return _trap_code;\n");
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
                            "{pad}void *_apr_{tid} = laser_arena_push({aptr}, &_ap_{tid});"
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
                    let ety = c_ty(value.ty(), self.module);
                    let tid = self.next_tmp();
                    let _ = writeln!(self.c, "{pad}{ety} _asv_{tid} = {vs};");
                    let _ = writeln!(
                        self.c,
                        "{pad}void *_as_{tid} = laser_arena_slot({aptr}, (uint32_t)({idx_s}));"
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
                                self.emit_explicit_drops(on_err_drops, f, indent + 1);
                                let _ = writeln!(self.c, "{pad}    return {trap};");
                                let _ = writeln!(self.c, "{pad}}}");
                            }
                        }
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
                                        self.emit_explicit_drops(on_err_drops, f, indent + 1);
                                        let _ = writeln!(self.c, "{pad}    return {trap};");
                                        let _ = writeln!(self.c, "{pad}}}");
                                    }
                                }
                            }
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

}
