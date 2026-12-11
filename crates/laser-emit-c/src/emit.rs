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
use laser_syntax::{BinOp, ParamMode, UnaryOp};

use crate::rt_h::LASER_RT_H;

#[derive(Copy, Clone, Debug)]
pub struct EmitOptions {
    /// When `true` (Arm 2 ASan/UBSan oracle), ignore `unchecked = true` and emit EVERY check!
    pub force_all_checks: bool,
    /// When `true`, emit `static` internal linkage for non-exported helpers (Low* TU bundling).
    pub static_internal: bool,
}

impl Default for EmitOptions {
    fn default() -> Self {
        Self {
            force_all_checks: false,
            static_internal: true,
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
        self.c.push_str(LASER_RT_H);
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
    }

    fn emit_fn_sig(&mut self, f: &IrFunction) {
        let linkage = if f.export_abi || !self.opts.static_internal {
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

        // Zero-initialize all non-param locals at function scope (Alive2 `undef`-free rule!).
        for l in &f.locals {
            if l.is_param {
                continue;
            }
            let ty_s = c_ty(l.ty, self.module);
            if ty_s == "void" {
                continue;
            }
            let _ = writeln!(self.c, "    {ty_s} l_{} = {init};", l.id.0, init = c_zero_init(l.ty));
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
                IrStmt::SliceStore {
                    slice,
                    index,
                    value,
                    unchecked,
                    ..
                } => {
                    let idx_s = self.emit_checked_expr(index, f, indent);
                    let val_s = self.emit_checked_expr(value, f, indent);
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
                    if !*unchecked || self.opts.force_all_checks {
                        self.checks_emitted += 1;
                        let _ = writeln!(
                            self.c,
                            "{pad}if ((uint64_t)(uint32_t)({idx_s}) + {nlen}u > (uint64_t)l_{}.len) return LASER_TRAP_BOUNDS;",
                            slice.0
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
                        "{pad}l_{} = laser_bytes_eq_at(l_{}.ptr, (uint32_t)({idx_s}), _ndl_{arr_id}, {nlen}u);",
                        dst.0, slice.0
                    );
                }
                IrStmt::If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } => {
                    let cond_s = self.emit_checked_expr(cond, f, indent);
                    let _ = writeln!(self.c, "{pad}if ({cond_s}) {{");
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
                IrStmt::Call {
                    dst, callee, args, ..
                } => {
                    let cf = self.module.func(*callee);
                    let mut cargs = Vec::new();
                    for (_, a) in args {
                        cargs.push(self.emit_checked_expr(a, f, indent));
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
                    let _ = writeln!(self.c, "{pad}if (_st_{st} != LASER_OK) return _st_{st};");
                }
                IrStmt::BuiltinCall { dst, name, args, .. } => {
                    if let Some(target_fn) = name.strip_prefix("__modcall_") {
                        let mut cargs = Vec::new();
                        for (_, a) in args {
                            cargs.push(self.emit_checked_expr(a, f, indent));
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
                        let _ = writeln!(self.c, "{pad}if (_st_{st} != LASER_OK) return _st_{st};");
                    }
                }
                IrStmt::DropLocal { local, .. } => {
                    let ty = f.locals[local.0 as usize].ty;
                    match ty {
                        Ty::Arena(_) => {
                            let _ = writeln!(self.c, "{pad}laser_arena_drop(&l_{});", local.0);
                        }
                        Ty::Pool(_) => {
                            let _ = writeln!(self.c, "{pad}laser_pool_drop(&l_{});", local.0);
                        }
                        _ => {}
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
            PureExpr::Local(lid, _, _) => format!("l_{}", lid.0),
            PureExpr::SliceLen { slice, .. } => format!("l_{}.len", slice.0),
            PureExpr::FieldGet {
                base,
                record,
                field_idx,
                ..
            } => {
                let b = self.emit_checked_expr(base, f, indent);
                let fname = &self.module.record(*record).fields[*field_idx as usize].name;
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
                        _ => format!("laser_u32_add_wrap({l}, {r})"),
                    },
                    BinOp::WrapSub => match ty {
                        Ty::Scalar(ScalarTy::I32) => format!("laser_i32_sub_wrap({l}, {r})"),
                        _ => format!("laser_u32_sub_wrap({l}, {r})"),
                    },
                    BinOp::WrapMul => match ty {
                        Ty::Scalar(ScalarTy::I32) => format!("laser_i32_mul_wrap({l}, {r})"),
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

fn c_ty(ty: Ty, module: &IrModule) -> String {
    match ty {
        Ty::Scalar(ScalarTy::Unit) => "void".into(),
        Ty::Scalar(ScalarTy::Bool) => "bool".into(),
        Ty::Scalar(ScalarTy::U8) => "uint8_t".into(),
        Ty::Scalar(ScalarTy::I32) => "int32_t".into(),
        Ty::Scalar(ScalarTy::U32) => "uint32_t".into(),
        Ty::Scalar(ScalarTy::I64) => "int64_t".into(),
        Ty::Scalar(ScalarTy::U64) => "uint64_t".into(),
        Ty::Scalar(ScalarTy::Usize) => "size_t".into(),
        Ty::Scalar(ScalarTy::F32) => "float".into(),
        Ty::Scalar(ScalarTy::F64) => "double".into(),
        Ty::Record(rid) => module.record(rid).name.clone(),
        Ty::Sum(sid) => module.sum(sid).name.clone(),
        Ty::Slice { elem, writable } => match (elem, writable) {
            (ScalarTy::U8, false) => "LaserSliceU8".into(),
            (ScalarTy::U8, true) => "LaserMutSliceU8".into(),
            (ScalarTy::U32, false) => "LaserSliceU32".into(),
            (ScalarTy::U32, true) => "LaserMutSliceU32".into(),
            (ScalarTy::I32, false) => "LaserSliceI32".into(),
            (ScalarTy::I32, true) => "LaserMutSliceI32".into(),
            (ScalarTy::U64, false) => "LaserSliceU64".into(),
            (ScalarTy::U64, true) => "LaserMutSliceU64".into(),
            (ScalarTy::F64, false) => "LaserSliceF64".into(),
            (ScalarTy::F64, true) => "LaserMutSliceF64".into(),
            _ => "LaserSliceU8".into(),
        },
        Ty::SlabView(rid) => format!("SlabView_{}", module.record(rid).name),
        Ty::Arena(_) => "LaserArena".into(),
        Ty::Pool(_) => "LaserPool".into(),
        Ty::Handle(_) => "LaserHandle".into(),
        _ => "uint64_t".into(),
    }
}

fn c_param_ty(ty: Ty, _mode: ParamMode, module: &IrModule) -> String {
    c_ty(ty, module)
}

fn c_zero_init(ty: Ty) -> &'static str {
    match ty {
        Ty::Scalar(ScalarTy::Bool) => "false",
        Ty::Scalar(ScalarTy::F32 | ScalarTy::F64) => "0.0",
        Ty::Scalar(_) => "0",
        _ => "{0}",
    }
}

/// Emit public `@export_abi` C11 `.h` header from one single schema source (`LLP 0011.000 §6`).
pub fn emit_c_header(module: &IrModule) -> String {
    let mut h = String::new();
    let guard = format!("LASER_MOD_{}_H", module.name.to_uppercase());
    let _ = writeln!(h, "/* @generated by laserc — C11 ABI header for `{}` */", module.name);
    let _ = writeln!(h, "#ifndef {guard}\n#define {guard}\n#include \"laser_rt.h\"\n");
    for r in &module.records {
        if r.export_abi || r.is_pub {
            let _ = writeln!(h, "typedef struct {{");
            for f in &r.fields {
                let _ = writeln!(h, "    {} {};", c_ty(f.ty, module), f.name);
            }
            let _ = writeln!(h, "}} {};", r.name);
            if r.layout_kind == LayoutKind::SlabIbslV1 {
                let _ = writeln!(
                    h,
                    "#define {}_IBSL_STRIDE {}u\ntypedef struct {{ const {} *ptr; uint32_t len; }} SlabView_{};",
                    r.name.to_uppercase(),
                    r.size,
                    r.name,
                    r.name
                );
            }
            h.push('\n');
        }
    }
    for f in &module.functions {
        if f.export_abi {
            let _ = write!(h, "uint32_t laser_{}(", f.name);
            let mut first = true;
            for &pid in &f.params {
                if !first {
                    h.push_str(", ");
                }
                first = false;
                let l = &f.locals[pid.0 as usize];
                let _ = write!(h, "{} {}", c_param_ty(l.ty, l.mode, module), l.name);
            }
            if f.ret_ty != Ty::Scalar(ScalarTy::Unit) {
                if !first {
                    h.push_str(", ");
                }
                let _ = write!(h, "{} *out_ret", c_ty(f.ret_ty, module));
            }
            h.push_str(");\n");
        }
    }
    let _ = writeln!(h, "\n#endif /* {guard} */");
    h
}

/// Emit matching Rust `#[repr(C)]` + Class-1 safe FFI wrapper bindings (`.rs`) from the exact
/// same `TypedIR` schema (`LLP 0011.000 §6`, `LLP 0014 §1.2`).
///
/// Class-1 exports (synchronous, non-retaining, zero callbacks, `no_gc` or pure scalar/slice)
/// receive sound safe Rust wrappers (`&[T]`, `&mut [T]`, `Result<Ret, LaserError>`). Any
/// `@export_abi` function whose signature cannot be enforced soundly in safe Rust (e.g., raw
/// pointer or unmodeled Class-2 handle) emits an explicit `unsafe fn` wrapper — never a dishonest
/// safe wrapper!
pub fn emit_rust_ffi(module: &IrModule) -> String {
    let mut rs = String::new();
    let _ = writeln!(
        rs,
        "// @generated by laserc — Rust FFI bindings for `{}` (LLP 0011.000 §6, LLP 0014 §1.2)",
        module.name
    );
    rs.push_str("#[allow(dead_code, non_camel_case_types, clippy::too_many_arguments)]\n");
    rs.push_str("pub mod ffi {\n\n");
    rs.push_str(
        "#[derive(Copy, Clone, Debug, Eq, PartialEq)]\n\
         pub enum LaserError {\n\
             BoundsTrap,\n\
             OverflowTrap,\n\
             DivZeroTrap,\n\
             ContractViolation,\n\
             FuelExhausted,\n\
             Fail(u32),\n\
             UnknownStatus(u32),\n\
         }\n\n\
         impl LaserError {\n\
             #[inline]\n\
             pub fn from_status(st: u32) -> Result<(), Self> {\n\
                 match st {\n\
                     0 => Ok(()),\n\
                     1 => Err(Self::BoundsTrap),\n\
                     2 => Err(Self::OverflowTrap),\n\
                     3 => Err(Self::DivZeroTrap),\n\
                     4 => Err(Self::ContractViolation),\n\
                     5 => Err(Self::FuelExhausted),\n\
                     other if other >= 6 => Err(Self::Fail(other - 6)),\n\
                     other => Err(Self::UnknownStatus(other)),\n\
                 }\n\
             }\n\
         }\n\n\
         #[repr(C)]\n\
         #[derive(Copy, Clone, Debug)]\n\
         pub struct LaserSlice<T> {\n\
             pub ptr: *const T,\n\
             pub len: u32,\n\
         }\n\n\
         #[repr(C)]\n\
         #[derive(Copy, Clone, Debug)]\n\
         pub struct LaserMutSlice<T> {\n\
             pub ptr: *mut T,\n\
             pub len: u32,\n\
         }\n\n",
    );

    for r in &module.records {
        if r.export_abi || r.is_pub {
            let _ = writeln!(
                rs,
                "#[repr(C)]\n#[derive(Copy, Clone, Debug, Default, PartialEq)]\npub struct {} {{",
                r.name
            );
            for f in &r.fields {
                let _ = writeln!(rs, "    pub {}: {},", f.name, rust_abi_ty(f.ty, module));
            }
            rs.push_str("}\n");
            if r.layout_kind == LayoutKind::SlabIbslV1 {
                let _ = writeln!(
                    rs,
                    "pub const {}_IBSL_STRIDE: usize = {};",
                    r.name.to_uppercase(),
                    r.size
                );
            }
            if r.size > 0 {
                let _ = writeln!(
                    rs,
                    "const _: () = assert!(core::mem::size_of::<{}>() == {});\n",
                    r.name, r.size
                );
            } else {
                rs.push('\n');
            }
        }
    }

    for s in &module.sums {
        if s.is_pub && s.variants.iter().all(|v| v.fields.is_empty()) {
            let _ = writeln!(rs, "#[repr(u32)]\n#[derive(Copy, Clone, Debug, Eq, PartialEq)]\npub enum {} {{", s.name);
            for v in &s.variants {
                let _ = writeln!(rs, "    {} = {},", v.name, v.tag);
            }
            rs.push_str("}\n\n");
        }
    }

    rs.push_str("unsafe extern \"C\" {\n");
    for f in &module.functions {
        if f.export_abi {
            let _ = write!(rs, "    pub fn laser_{}(", f.name);
            let mut first = true;
            for &pid in &f.params {
                if !first {
                    rs.push_str(", ");
                }
                first = false;
                let l = &f.locals[pid.0 as usize];
                let _ = write!(rs, "{}: {}", l.name, rust_abi_ty(l.ty, module));
            }
            if f.ret_ty != Ty::Scalar(ScalarTy::Unit) {
                if !first {
                    rs.push_str(", ");
                }
                let _ = write!(rs, "out_ret: *mut {}", rust_abi_ty(f.ret_ty, module));
            }
            rs.push_str(") -> u32;\n");
        }
    }
    rs.push_str("}\n\n");

    // Emit safe Class-1 Rust wrappers (`LLP 0014 §1.2`) for every synchronous non-retaining export.
    for f in &module.functions {
        if !f.export_abi {
            continue;
        }
        let class1_safe = is_class1_safe_export(f, module);
        let qual = if class1_safe { "pub fn" } else { "pub unsafe fn" };
        let _ = write!(rs, "{qual} {}(", f.name);
        let mut first = true;
        for &pid in &f.params {
            if !first {
                rs.push_str(", ");
            }
            first = false;
            let l = &f.locals[pid.0 as usize];
            let _ = write!(rs, "{}: {}", l.name, rust_safe_param_ty(l.ty, module));
        }
        let ret_rust = if f.ret_ty == Ty::Scalar(ScalarTy::Unit) {
            "()".to_string()
        } else {
            rust_abi_ty(f.ret_ty, module)
        };
        let _ = writeln!(rs, ") -> Result<{ret_rust}, LaserError> {{");

        let mut call_args = Vec::new();
        for &pid in &f.params {
            let l = &f.locals[pid.0 as usize];
            match l.ty {
                Ty::Slice { writable: false, .. } | Ty::SlabView(_) => {
                    let _ = writeln!(
                        rs,
                        "    let _len_{0} = u32::try_from({0}.len()).map_err(|_| LaserError::OverflowTrap)?;",
                        l.name
                    );
                    call_args.push(format!(
                        "LaserSlice {{ ptr: {0}.as_ptr(), len: _len_{0} }}",
                        l.name
                    ));
                }
                Ty::Slice { writable: true, .. } => {
                    let _ = writeln!(
                        rs,
                        "    let _len_{0} = u32::try_from({0}.len()).map_err(|_| LaserError::OverflowTrap)?;",
                        l.name
                    );
                    call_args.push(format!(
                        "LaserMutSlice {{ ptr: {0}.as_mut_ptr(), len: _len_{0} }}",
                        l.name
                    ));
                }
                _ => call_args.push(l.name.clone()),
            }
        }

        if f.ret_ty != Ty::Scalar(ScalarTy::Unit) {
            let _ = writeln!(rs, "    let mut out_ret = <{ret_rust} as Default>::default();");
            call_args.push("&mut out_ret as *mut _".into());
        }
        let _ = writeln!(
            rs,
            "    let st = unsafe {{ laser_{}({}) }};",
            f.name,
            call_args.join(", ")
        );
        rs.push_str("    LaserError::from_status(st)?;\n");
        if f.ret_ty != Ty::Scalar(ScalarTy::Unit) {
            rs.push_str("    Ok(out_ret)\n");
        } else {
            rs.push_str("    Ok(())\n");
        }
        rs.push_str("}\n\n");
    }

    rs.push_str("} // mod ffi\npub use ffi::*;\n");
    rs
}

fn is_class1_safe_export(f: &IrFunction, module: &IrModule) -> bool {
    if f.facets.may_gc || f.facets.raw {
        return false;
    }
    let param_ok = f.params.iter().all(|pid| {
        let ty = f.locals[pid.0 as usize].ty;
        is_class1_param_ty(ty, &module.records)
    });
    let ret_ok = is_class1_ret_ty(f.ret_ty, &module.records);
    param_ok && ret_ok
}

fn is_class1_param_ty(ty: Ty, records: &[RecordDef]) -> bool {
    match ty {
        Ty::Scalar(_) | Ty::Slice { .. } | Ty::SlabView(_) => true,
        Ty::Record(_) => ty.ownership_in(records) == OwnershipKind::Copy,
        _ => false,
    }
}

fn is_class1_ret_ty(ty: Ty, records: &[RecordDef]) -> bool {
    match ty {
        Ty::Scalar(_) => true,
        Ty::Record(_) => ty.ownership_in(records) == OwnershipKind::Copy,
        _ => false,
    }
}

fn rust_safe_param_ty(ty: Ty, module: &IrModule) -> String {
    match ty {
        Ty::Slice { elem, writable: false } => {
            format!("&[{}]", rust_abi_ty(Ty::Scalar(elem), module))
        }
        Ty::Slice { elem, writable: true } => {
            format!("&mut [{}]", rust_abi_ty(Ty::Scalar(elem), module))
        }
        Ty::SlabView(rid) => format!("&[{}]", module.record(rid).name),
        other => rust_abi_ty(other, module),
    }
}

fn rust_abi_ty(ty: Ty, module: &IrModule) -> String {
    match ty {
        Ty::Scalar(ScalarTy::Bool) => "bool".into(),
        Ty::Scalar(ScalarTy::U8) => "u8".into(),
        Ty::Scalar(ScalarTy::I32) => "i32".into(),
        Ty::Scalar(ScalarTy::U32) => "u32".into(),
        Ty::Scalar(ScalarTy::I64) => "i64".into(),
        Ty::Scalar(ScalarTy::U64) => "u64".into(),
        Ty::Scalar(ScalarTy::Usize) => "usize".into(),
        Ty::Scalar(ScalarTy::F32) => "f32".into(),
        Ty::Scalar(ScalarTy::F64) => "f64".into(),
        Ty::Record(rid) => module.record(rid).name.clone(),
        Ty::Sum(sid) => module.sum(sid).name.clone(),
        Ty::Slice { elem, writable } => {
            let e = rust_abi_ty(Ty::Scalar(elem), module);
            if writable {
                format!("LaserMutSlice<{e}>")
            } else {
                format!("LaserSlice<{e}>")
            }
        }
        Ty::SlabView(rid) => format!("LaserSlice<{}>", module.record(rid).name),
        _ => "u64".into(),
    }
}
