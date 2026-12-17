//! `@export_abi` C11 header (`.h`) and Class-1 safe Rust FFI wrapper (`.rs`) emitter.
//!
//! Split out of `emit.rs` to keep every source file well under the 1,500-line file cap.
//!
//! @ref LLP 0014#12-explicit-cross-language-ffi-ownership-single-owner-moves--memforget-safety-contract — FFI classes

use std::fmt::Write as _;

use laser_ir::*;
use laser_syntax::ParamMode;

use crate::names::{c_field, c_payload, prototype_arg, rust_field, rust_params};
use crate::param_passing::{ParamPassing, c_param_passing};

// @ref LLP 0041#exact3-correctness-reports — give non-identifier
// stems a separate namespace. A dash must not fold onto an underscore.
pub(crate) fn module_tag(kind: &str, name: &str) -> String {
    let folded = name.replace('.', "_");
    if crate::is_valid_symbol_prefix(&folded) {
        return format!("{kind}_{folded}");
    }
    let mut tag = format!("{kind}x_");
    for b in name.bytes() {
        let _ = write!(tag, "{b:02x}");
    }
    tag
}

pub(crate) fn c_ty(ty: Ty, module: &IrModule) -> String {
    match ty {
        Ty::Scalar(ScalarTy::Unit) => "void".into(),
        Ty::Scalar(ScalarTy::Bool) => "bool".into(),
        Ty::Scalar(ScalarTy::U8) => "uint8_t".into(),
        Ty::Scalar(ScalarTy::I32) => "int32_t".into(),
        Ty::Scalar(ScalarTy::U32) => "uint32_t".into(),
        Ty::Scalar(ScalarTy::I64) => "int64_t".into(),
        Ty::Scalar(ScalarTy::U64) => "uint64_t".into(),
        Ty::Scalar(ScalarTy::Usize(_)) => c_ty(ty.representation(), module),
        Ty::Scalar(ScalarTy::F32) => "float".into(),
        Ty::Scalar(ScalarTy::F64) => "double".into(),
        Ty::Record(rid) => module.record(rid).name.clone(),
        Ty::Sum(sid) => module.sum(sid).name.clone(),
        // @ref LLP 0041#native-port-repairs — the pointer type sets the indexing stride.
        Ty::Slice { elem, writable } => {
            let suffix = match elem {
                ScalarTy::Bool => "Bool",
                ScalarTy::U8 => "U8",
                ScalarTy::I32 => "I32",
                ScalarTy::U32 | ScalarTy::Usize(PointerWidth::W32) => "U32",
                ScalarTy::I64 => "I64",
                ScalarTy::U64 | ScalarTy::Usize(PointerWidth::W64) => "U64",
                ScalarTy::F32 => "F32",
                ScalarTy::F64 => "F64",
                ScalarTy::Unit => "InvalidUnit",
            };
            let access = if writable { "Mut" } else { "" };
            format!("Laser{access}Slice{suffix}")
        }
        Ty::RowEdit(rid) => format!("LaserMutRows_{}", module.record(rid).name),
        Ty::SlabView(rid) => format!("SlabView_{}", module.record(rid).name),
        Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) => "LaserArena".into(),
        Ty::Pool(_) => "LaserPool".into(),
        Ty::Handle(_) => "LaserHandle".into(),
        Ty::V128U8 => "LaserV128".into(),
        Ty::V256U8 => "LaserV256".into(),
        Ty::FixedRows { row, len } => format!("struct LaserLocalRows_{}_{}", row.0, len),
        Ty::FixedArray { elem, len } => format!("LaserFixed_{}_{}", scalar_tag(elem), len),
        _ => "uint64_t".into(),
    }
}

pub(crate) fn scalar_tag(s: ScalarTy) -> &'static str {
    match s {
        ScalarTy::U8 => "u8",
        ScalarTy::I32 => "i32",
        ScalarTy::U32 => "u32",
        ScalarTy::I64 => "i64",
        ScalarTy::U64 => "u64",
        ScalarTy::Usize(_) => scalar_tag(s.representation()),
        ScalarTy::F32 => "f32",
        ScalarTy::F64 => "f64",
        ScalarTy::Bool => "bool",
        ScalarTy::Unit => "unit",
    }
}

pub(crate) fn collect_fixed_arrays(module: &IrModule) -> Vec<(ScalarTy, u32)> {
    let mut set = std::collections::BTreeSet::new();
    for r in &module.records {
        for f in &r.fields {
            if let Ty::FixedArray { elem, len } = f.ty {
                set.insert((scalar_tag(elem), elem, len));
            }
        }
    }
    for f in &module.functions {
        for l in &f.locals {
            if let Ty::FixedArray { elem, len } = l.ty {
                set.insert((scalar_tag(elem), elem, len));
            }
        }
        if let Ty::FixedArray { elem, len } = f.ret_ty {
            set.insert((scalar_tag(elem), elem, len));
        }
    }
    set.into_iter().map(|(_, e, l)| (e, l)).collect()
}

pub(crate) fn c_param_ty(ty: Ty, mode: ParamMode, module: &IrModule) -> String {
    match c_param_passing(ty, mode, &module.records) {
        ParamPassing::ConstPtr => format!("const {} *", c_ty(ty, module)),
        ParamPassing::MutPtr => format!("{} *", c_ty(ty, module)),
        ParamPassing::ByVal => c_ty(ty, module),
    }
}

// @ref LLP 0035.001#direct-outcome-binding-trial — keep module-local
// type IDs out of the key. A separately compiled caller can number them
// differently. This catches stale artifacts, not malicious replacements.
fn tag_symbol<'a>(
    m: &IrModule,
    module: &str,
    name: &str,
    params: impl Iterator<Item = (&'a str, ParamMode, Ty)> + Clone,
    ret: Ty,
) -> Option<String> {
    let types = params.clone().map(|(_, _, ty)| ty).chain([ret]);
    if !types.clone().any(|ty| matches!(ty, Ty::Sum(id) if m.sum(id).is_fieldless())) {
        return None;
    }
    let mut key = format!("tag-v1|{module}|{name}");
    for (arg, mode, ty) in params {
        let _ = write!(key, "|{arg}:{mode:?}:{}", c_param_ty(ty, mode, m));
    }
    let _ = write!(key, "->{}", c_ty(ret, m));
    for ty in types {
        if let Ty::Sum(id) = ty {
            let s = m.sum(id);
            let _ = write!(key, "|{}", s.name);
            for v in &s.variants {
                let _ = write!(key, ":{}={}", v.name, v.tag);
            }
        }
    }
    let hash = key.bytes().fold(0xcbf29ce484222325u64, |a, b| {
        (a ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    Some(format!("outcome_{hash:016x}_{name}"))
}

fn outcome_symbol(m: &IrModule, f: &IrFunction) -> Option<String> {
    let params = f.params.iter().map(|id| {
        let p = &f.locals[id.0 as usize];
        (p.name.as_str(), p.mode, p.ty)
    });
    tag_symbol(m, &m.name, &f.name, params, f.ret_ty)
}

pub(crate) fn imported_outcomes(out: &mut String, m: &IrModule, prefix: &str) {
    for f in &m.imported_fns {
        let params = f.params.iter().map(|(n, mode, ty, _)| (n.as_str(), *mode, *ty));
        if let Some(name) = tag_symbol(m, &f.module, &f.name, params, f.ret_ty) {
            let _ = writeln!(out, "#define {prefix}{} {prefix}{name}", f.name);
        }
    }
}

// Use the same symbol for C callers and definitions. Never publish
// an unversioned synonym that an old numeric binding could silently link.
pub(crate) fn outcome_aliases(out: &mut String, m: &IrModule, prefix: &str) {
    for f in m.functions.iter().filter(|f| f.export_abi) {
        if let Some(name) = outcome_symbol(m, f) {
            let _ = writeln!(out, "#define {prefix}{} {prefix}{name}", f.name);
        }
    }
}

fn uses_outcome(m: &IrModule, id: SumId) -> bool {
    let is_tag = |ty: Ty| ty == Ty::Sum(id);
    m.functions.iter().any(|f| {
        is_tag(f.ret_ty) || f.params.iter().any(|p| is_tag(f.locals[p.0 as usize].ty))
    }) || m.records.iter().any(|r| r.fields.iter().any(|f| is_tag(f.ty)))
}

fn raw_type(ty: Ty, m: &IrModule) -> String {
    match ty {
        Ty::Sum(id) if m.sum(id).is_fieldless() => "LaserRawTag".into(),
        _ => rust_abi_ty(ty, m),
    }
}

/// Both foreign interfaces need the full layout of every by-value field.
/// Walk the IR order backwards to discover dependencies, then emit leaves
/// first so C sees complete types. Keep owned records out of Copy mirrors.
fn binding_records<'a>(
    module: &'a IrModule,
    results: &[RecordId],
) -> impl Iterator<Item = &'a RecordDef> {
    let mut needed = std::collections::HashSet::new();
    needed.extend(results.iter().copied().map(Ty::Record));
    for f in module.functions.iter().filter(|f| f.export_abi) {
        needed.insert(f.ret_ty);
        needed.extend(f.params.iter().map(|p| f.locals[p.0 as usize].ty));
    }
    let mut records = Vec::new();
    for &node in module.aggregate_order.iter().rev() {
        let Aggregate::Record(id) = node else {
            continue;
        };
        let r = module.record(id);
        if r.ownership == OwnershipKind::Copy
            && (r.is_pub
                || r.export_abi
                || needed.contains(&Ty::Record(id))
                || needed.contains(&Ty::RowEdit(id))
                || needed.contains(&Ty::SlabView(id)))
        {
            needed.extend(r.fields.iter().map(|field| field.ty));
            records.push(r);
        }
    }
    records.into_iter().rev()
}

// @ref LLP 0038.003#row-contract — the record keeps its own stride.
// A sibling header may already have declared the row without using a view.
fn record_views(m: &IrModule, public: bool, edits_only: bool) -> std::collections::HashSet<RecordId> {
    m.functions
        .iter()
        .filter(|f| !public || f.export_abi)
        // @ref LLP 0040.002.001#local-storage — a private view may
        // only occur in the body. Keep local-only views out of the ABI.
        .flat_map(|f| f.locals.iter().filter(move |l| !public || l.is_param))
        .filter_map(|local| match local.ty {
            Ty::RowEdit(id) => Some(id),
            Ty::SlabView(id) if !edits_only && m.record(id).layout_kind != LayoutKind::SlabIbslV1 => Some(id),
            _ => None,
        })
        .collect()
}

// @ref LLP 0040.002.000#trial-contract — a nested family has a
// single declaration in a C translation unit. Keep private declarations
// separate. Shared records have an origin check and field assertions.
fn nested_rows(
    m: &IrModule,
    views: &std::collections::HashSet<RecordId>,
) -> std::collections::HashSet<RecordId> {
    let mut family = std::collections::HashSet::new();
    if m.closed_calls && !views.is_empty() {
        for &item in m.aggregate_order.iter().rev() {
            let Aggregate::Record(id) = item else {
                continue;
            };
            if family.contains(&id) || views.contains(&id) {
                for field in &m.record(id).fields {
                    if let Ty::Record(child) = field.ty {
                        family.insert(id);
                        family.insert(child);
                    }
                }
            }
        }
    }
    family
}

// @ref LLP 0040.002#editable-records — independent guards let a read-only
// header and a writer share a row declaration in either include order.
fn emit_record_view(out: &mut String, prefix: &str, r: &RecordDef, edit: bool, m: &IrModule) {
    let row = &r.name;
    let guard = format!("{prefix}VIEW_{row}");
    let _ = writeln!(out, "#ifndef {guard}\n#define {guard}");
    let _ = writeln!(out, "typedef struct {{ const {row} *ptr; uint32_t len; }} SlabView_{row};");
    out.push_str("#endif\n");
    if edit {
        let guard = format!("{prefix}MUT_ROWS_{row}");
        let _ = writeln!(out, "#ifndef {guard}\n#define {guard}");
        let _ = writeln!(out, "typedef struct {{ {row} *ptr; uint32_t len; }} LaserMutRows_{row};");
        out.push_str("#endif\n");
    }
    assert_row_layout(out, r, m);
}

// @ref LLP 0043.017#final-admission-rules — compatible sibling
// declarations can appear in either header order. A typedef guard alone
// cannot tell two different providers with the same spelling apart.
fn shared_record(m: &IrModule, r: &RecordDef) -> bool {
    m.closed_calls && (r.is_pub || r.defining_mod.is_some())
}

fn shared_guard(out: &mut String, m: &IrModule, r: &RecordDef, guard: &str) {
    if shared_record(m, r) {
        let origin = r.origin(&m.name);
        let key = format!("LASER_K_{}_{origin}_{guard}_{}", origin.len(), r.fields.len());
        let _ = writeln!(out, "#if defined({guard}) && !defined({key})\n#error conflicting shared K record {}\n#endif\n#define {key} 1", r.name);
    }
}

fn assert_bool_layout(out: &mut String, r: &RecordDef) {
    // @ref LLP 0043.018#revised-foreign-contract — bool has exactly
    // the same representation constraints in code and in headers.
    if r.fields.iter().any(|f| f.ty == Ty::Scalar(ScalarTy::Bool)) {
        out.push_str("/* Foreign callers must supply initialized fields with valid bool values (0 or 1). */\n");
        out.push_str("_Static_assert(sizeof(bool) == 1 && _Alignof(bool) == 1, \"K bool layout\");\n");
    }
}

pub(crate) fn assert_row_layout(out: &mut String, r: &RecordDef, m: &IrModule) {
    let row = &r.name;
    // Check even on a repeated include from another module with this prefix.
    let _ = writeln!(out, "_Static_assert(sizeof({row}) == {}u, \"{row} stride\");", r.size);
    let _ = writeln!(out, "_Static_assert(_Alignof({row}) == {}u, \"{row} alignment\");", r.align);
    for (i, f) in r.fields.iter().enumerate() {
        let name = c_field(r, i);
        // Same offset and width do not distinguish, for example, f32 and u32.
        let ty = c_ty(f.ty, m);
        let _ = writeln!(out, "_Static_assert(_Generic((({row} *)0)->{name}, {ty}: 1, default: 0), \"{row}.{name} type\");");
        let _ = writeln!(out, "_Static_assert(offsetof({row}, {name}) == {}u, \"{row}.{name}\");", f.offset);
    }
}

/// Emit public `@export_abi` C11 `.h` header from one single schema source (`LLP 0011.000 §6`).
pub fn emit_c_header(module: &IrModule) -> String {
    emit_c_header_with_prefix(module, "laser_")
}

// @ref LLP 0041.004#artifact-identity — an emitted C bundle can be
// consumed by a different compiler long after Laser exits.
pub(crate) fn guard_width(out: &mut String, module: &IrModule) {
    if let Some(width) = module.pointer_width {
        let bits = width.bits();
        let _ = writeln!(out, "_Static_assert(sizeof(void*) == {0} && sizeof(size_t) == {0} && SIZE_MAX == UINT{bits}_MAX, \"Laser usize requires {bits}-bit pointers and size_t\");", bits / 8);
    }
}

/// Emit public `@export_abi` C11 `.h` header with configurable symbol & guard prefix (`LLP 0025.000 Step 10.1`).
pub fn emit_c_header_with_prefix(module: &IrModule, symbol_prefix: &str) -> String {
    let mut h = String::new();
    let pfx_upper = symbol_prefix.to_uppercase();
    let guard = format!(
        "{pfx_upper}{}_H",
        module_tag("MOD", &module.name).to_uppercase()
    );
    let _ = writeln!(
        h,
        "/* @generated by laserc — C11 ABI header for `{}`\n * Class-1 FFI precondition (LLP 0017.000 §1.1): every mutable parameter\n * (`T *` / `LaserMutSlice*`) MUST be byte-range disjoint from every other\n * pointer/slice parameter passed to the same call.\n */",
        module.name
    );
    let _ = writeln!(h, "#ifndef {guard}\n#define {guard}\n#include \"laser_rt.h\"\n");
    guard_width(&mut h, module);
    for (elem, len) in collect_fixed_arrays(module) {
        let name = format!("LaserFixed_{}_{}", scalar_tag(elem), len);
        let ety = c_ty(Ty::Scalar(elem), module);
        let _ = writeln!(
            h,
            "#ifndef LASER_FIXED_TY_{name}\n#define LASER_FIXED_TY_{name}\ntypedef struct {{ {ety} data[{len}]; }} {name};\n#endif\n"
        );
    }
    for s in module.sums.iter().filter(|s| s.is_fieldless()) {
        if !uses_outcome(module, s.id) {
            continue;
        }
        let name = &s.name;
        let guard = format!("{pfx_upper}TY_{name}");
        let _ = writeln!(h, "#ifndef {guard}\n#define {guard}\ntypedef struct {{ uint32_t tag; }} {name};");
        for v in &s.variants {
            let _ = writeln!(h, "#define {pfx_upper}{name}_{} {}u", v.name, v.tag);
        }
        h.push_str("#endif\n\n");
    }
    let edits = record_views(module, true, true);
    if !edits.is_empty() {
        h.push_str("/* Exclusive row loans and the out_ret slot must be byte-disjoint from every other loan. */\n");
    }
    let views = record_views(module, true, false);
    let nested = nested_rows(module, &views);
    for r in binding_records(module, &[]) {
        // Prefix-scoped typedef guard (`LLP 0025.000 Step 10.1`): deduplicates identical records
        // across sibling headers of the SAME consumer prefix without silently shadowing
        // incompatible record layouts across DIFFERENT consumer prefixes!
        let ty_guard = format!("{pfx_upper}TY_{}", r.name);
        let guarded = !nested.contains(&r.id) || shared_record(module, r);
        if guarded {
            shared_guard(&mut h, module, r, &ty_guard);
            let _ = writeln!(h, "#ifndef {ty_guard}\n#define {ty_guard}");
        }
        let _ = writeln!(h, "typedef struct {{");
        for (i, f) in r.fields.iter().enumerate() {
            let _ = writeln!(h, "    {} {};", c_ty(f.ty, module), c_field(r, i));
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
        if guarded {
            let _ = writeln!(h, "#endif /* {ty_guard} */\n");
        }
        assert_bool_layout(&mut h, r);
        if views.contains(&r.id) {
            emit_record_view(&mut h, &pfx_upper, r, edits.contains(&r.id), module);
        } else if r.layout_request.is_some() || nested.contains(&r.id) || shared_record(module, r) {
            assert_row_layout(&mut h, r, module);
        }
    }
    outcome_aliases(&mut h, module, symbol_prefix);
    for f in &module.functions {
        if f.export_abi {
            let _ = write!(h, "uint32_t {symbol_prefix}{}(", f.name);
            let mut first = true;
            for &pid in &f.params {
                if !first {
                    h.push_str(", ");
                }
                first = false;
                let l = &f.locals[pid.0 as usize];
                h.push_str(&prototype_arg(
                    c_param_ty(l.ty, l.mode, module),
                    &l.name,
                    module,
                ));
            }
            if f.ret_ty != Ty::Scalar(ScalarTy::Unit) {
                if !first {
                    h.push_str(", ");
                }
                first = false;
                let _ = write!(h, "{} *out_ret", c_ty(f.ret_ty, module));
            }
            if first {
                h.push_str("void");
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
/// receive safe Rust wrappers. Raw and GC effects require unsafe calls.
/// Signatures without an exact Rust representation remain C-only.
pub fn emit_rust_ffi(module: &IrModule) -> String {
    emit_rust_ffi_with_prefix(module, "laser_")
}

/// Emit matching Rust `#[repr(C)]` + Class-1 safe FFI wrappers targeting `{symbol_prefix}<fn>` (`LLP 0025.000 Step 10.1`).
pub fn emit_rust_ffi_with_prefix(module: &IrModule, symbol_prefix: &str) -> String {
    rust_bindings(module, symbol_prefix, &[])
}

// @ref LLP 0043.032.000#result-boundary — a local result can also be
// reachable from an ordinary export. Emit one mirror by resolved ID.
pub(crate) fn rust_bindings(
    module: &IrModule,
    symbol_prefix: &str,
    results: &[RecordId],
) -> String {
    let mut rs = String::new();
    let _ = writeln!(
        rs,
        "// @generated by laserc — Rust FFI bindings for `{}` (LLP 0011.000 §6, LLP 0014 §1.2)",
        module.name
    );
    rs.push_str("#[allow(dead_code, non_camel_case_types, clippy::too_many_arguments)]\n");
    let has_tags = module.sums.iter().any(|s| s.is_fieldless() && uses_outcome(module, s.id));
    rs.push_str("pub mod ffi {\n\n");
    if let Some(width) = module.pointer_width {
        let bits = width.bits();
        let _ = writeln!(rs, "#[cfg(not(target_pointer_width = \"{bits}\"))]\ncompile_error!(\"Laser usize requires a {bits}-bit target\");");
    }
    rs.push_str(
        "#[derive(Copy, Clone, Debug, Eq, PartialEq)]\n\
         pub enum LaserError {\n\
             BoundsTrap,\n\
             OverflowTrap,\n\
             DivZeroTrap,\n\
             ContractViolation,\n\
             FuelExhausted,\n\
             Fail(u32),\n\
             UnknownStatus(u32),\n",
    );
    if has_tags {
        rs.push_str("InvalidTag(u32),\n");
    }
    // @ref LLP 0046.026#binding-regression — a K record or sum may be
    // named Result. Keep the shorter spelling in unaffected bindings.
    let shadows = |name: &str| {
        module.records.iter().any(|r| r.name == name) || module.sums.iter().any(|s| s.name == name)
    };
    let result_ty = if shadows("Result") { "::core::result::Result" } else { "Result" };
    let option_ty = if shadows("Option") { "::core::option::Option" } else { "Option" };
    rs.push_str(
        "}\n\n\
         impl LaserError {\n\
             #[inline]\n\
             pub fn from_status(st: u32) -> ",
    );
    rs.push_str(result_ty);
    rs.push_str(
        "<(), Self> {\n\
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

    if has_tags {
        rs.push_str("#[repr(C)]\n#[derive(Copy, Clone, Debug, PartialEq, Eq)]\npub struct LaserRawTag { pub tag: u32 }\nimpl Default for LaserRawTag { fn default() -> Self { Self { tag: u32::MAX } } }\n\n");
    }
    let views = record_views(module, true, false);
    let nested = nested_rows(module, &views);
    for r in binding_records(module, results) {
        let _ = writeln!(
            rs,
            "#[repr(C)]\n#[derive(Copy, Clone, Debug, Default, PartialEq)]\npub struct {} {{",
            r.name
        );
        for (i, f) in r.fields.iter().enumerate() {
            let _ = writeln!(
                rs,
                "    pub {}: {},",
                rust_field(r, i),
                raw_type(f.ty, module)
            );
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
        if r.layout_request.is_some() || views.contains(&r.id) || nested.contains(&r.id) || results.contains(&r.id) {
            let row = &r.name;
            let _ = writeln!(rs, "const _: () = assert!(core::mem::align_of::<{row}>() == {});", r.align);
            for (i, f) in r.fields.iter().enumerate() {
                let _ = writeln!(
                    rs,
                    "const _: () = assert!(core::mem::offset_of!({row}, {}) == {});",
                    rust_field(r, i),
                    f.offset
                );
            }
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

    for s in &module.sums {
        if s.is_pub && s.is_fieldless() {
            let _ = writeln!(
                rs,
                "#[repr(u32)]\n#[derive(Copy, Clone, Debug, Eq, PartialEq)]\npub enum {} {{",
                s.name
            );
            for v in &s.variants {
                let _ = writeln!(rs, "    {} = {},", v.name, v.tag);
            }
            rs.push_str("}\n\n");
            // Compiler-enforced exhaustive tag decoder (`LLP 0025.000 Step 10.1/10.2`)!
            let _ = writeln!(rs, "impl {} {{\n    #[inline]\n    pub const fn from_tag(tag: u32) -> {option_ty}<Self> {{\n        match tag {{", s.name);
            for v in &s.variants {
                let _ = writeln!(rs, "            {} => Some(Self::{}),", v.tag, v.name);
            }
            rs.push_str("            _ => None,\n        }\n    }\n}\n\n");
            let _ = writeln!(
                rs,
                "impl core::convert::TryFrom<u32> for {} {{\n    type Error = u32;\n    #[inline]\n    fn try_from(tag: u32) -> {result_ty}<Self, u32> {{\n        Self::from_tag(tag).ok_or(tag)\n    }}\n}}\n",
                s.name
            );
        }
    }

    // @ref LLP 0041#exact3-correctness-reports — unsafe cannot make a
    // u64 stand in for an arena. Filter raw declarations and wrappers
    // together, leaving the actual C interface available to C callers.
    let defs = module.type_defs();
    let mut bindings = Vec::new();
    rs.push_str("unsafe extern \"C\" {\n");
    for f in &module.functions {
        if f.export_abi {
            // The frame protocol already has matching one-word C and Rust
            // handles. Keep that interface explicitly unsafe.
            let handle = |ty| matches!(ty, Ty::FrameBuffer(_) | Ty::SharedBytes);
            let public = |ty| !matches!(ty, Ty::Sum(id) if !module.sum(id).is_pub);
            let mut safe = !f.facets.may_gc && !f.facets.raw && !handle(f.ret_ty);
            let available = public(f.ret_ty)
                && (is_class1_ret_ty(f.ret_ty, defs) || handle(f.ret_ty))
                && f.params.iter().all(|id| {
                    let l = &f.locals[id.0 as usize];
                    safe &= !handle(l.ty);
                    (is_class1_param_ty(l.ty, defs) || handle(l.ty))
                        && public(l.ty)
                        && (!matches!(l.ty, Ty::Sum(_)) || l.mode == ParamMode::In)
                });
            if !available {
                let _ = writeln!(rs, "    // C only. No Rust ABI for {}.", f.name);
                continue;
            }
            let names = rust_params(f, symbol_prefix);
            if let Some(name) = outcome_symbol(module, f) {
                let _ = writeln!(rs, "    #[link_name = \"{symbol_prefix}{name}\"]");
            }
            let _ = write!(rs, "    pub fn {symbol_prefix}{}(", f.name);
            let mut first = true;
            for (&pid, name) in f.params.iter().zip(&names) {
                if !first {
                    rs.push_str(", ");
                }
                first = false;
                let l = &f.locals[pid.0 as usize];
                match c_param_passing(l.ty, l.mode, &module.records) {
                    ParamPassing::ConstPtr => {
                        let _ = write!(rs, "{}: *const {}", name, rust_abi_ty(l.ty, module));
                    }
                    ParamPassing::MutPtr => {
                        let _ = write!(rs, "{}: *mut {}", name, rust_abi_ty(l.ty, module));
                    }
                    ParamPassing::ByVal => {
                        let _ = write!(rs, "{}: {}", name, raw_type(l.ty, module));
                    }
                }
            }
            if f.ret_ty != Ty::Scalar(ScalarTy::Unit) {
                if !first {
                    rs.push_str(", ");
                }
                let _ = write!(rs, "out_ret: *mut {}", raw_type(f.ret_ty, module));
            }
            rs.push_str(") -> u32;\n");
            bindings.push((f, safe, names));
        }
    }
    rs.push_str("}\n\n");

    for (f, class1_safe, names) in bindings {
        let qual = if class1_safe { "pub fn" } else { "pub unsafe fn" };
        rs.push_str("#[inline]\n");
        let _ = write!(rs, "{qual} {}(", f.name);
        let mut first = true;
        for (&pid, name) in f.params.iter().zip(&names) {
            if !first {
                rs.push_str(", ");
            }
            first = false;
            let l = &f.locals[pid.0 as usize];
            match c_param_passing(l.ty, l.mode, &module.records) {
                ParamPassing::ConstPtr => {
                    let _ = write!(rs, "{}: &{}", name, rust_abi_ty(l.ty, module));
                }
                ParamPassing::MutPtr => {
                    let _ = write!(rs, "{}: &mut {}", name, rust_abi_ty(l.ty, module));
                }
                ParamPassing::ByVal => {
                    let _ = write!(rs, "{}: {}", name, rust_safe_param_ty(l.ty, module));
                }
            }
        }
        let ret_rust = if f.ret_ty == Ty::Scalar(ScalarTy::Unit) {
            "()".to_string()
        } else {
            rust_abi_ty(f.ret_ty, module)
        };
        let _ = writeln!(rs, ") -> {result_ty}<{ret_rust}, LaserError> {{");

        let mut call_args = Vec::new();
        for (&pid, name) in f.params.iter().zip(&names) {
            let l = &f.locals[pid.0 as usize];
            match l.ty {
                Ty::Slice { writable: false, .. } | Ty::SlabView(_) => {
                    let _ = writeln!(
                        rs,
                        "    let _len_{0} = u32::try_from({0}.len()).map_err(|_| LaserError::OverflowTrap)?;",
                        name
                    );
                    call_args.push(format!(
                        "LaserSlice {{ ptr: {0}.as_ptr(), len: _len_{0} }}",
                        name
                    ));
                }
                Ty::Slice { writable: true, .. } | Ty::RowEdit(_) => {
                    let _ = writeln!(
                        rs,
                        "    let _len_{0} = u32::try_from({0}.len()).map_err(|_| LaserError::OverflowTrap)?;",
                        name
                    );
                    call_args.push(format!(
                        "LaserMutSlice {{ ptr: {0}.as_mut_ptr(), len: _len_{0} }}",
                        name
                    ));
                }
                Ty::Sum(_) => call_args.push(format!("LaserRawTag {{ tag: {} as u32 }}", name)),
                _ => match c_param_passing(l.ty, l.mode, &module.records) {
                    ParamPassing::ConstPtr => call_args.push(format!("{} as *const _", name)),
                    ParamPassing::MutPtr => call_args.push(format!("{} as *mut _", name)),
                    ParamPassing::ByVal => call_args.push(name.to_string()),
                },
            }
        }

        if f.ret_ty != Ty::Scalar(ScalarTy::Unit) {
            let raw = raw_type(f.ret_ty, module);
            let _ = writeln!(rs, "    let mut out_ret = <{raw} as Default>::default();");
            call_args.push("&mut out_ret as *mut _".into());
        }
        let _ = writeln!(
            rs,
            "    let st = unsafe {{ {symbol_prefix}{}({}) }};",
            f.name,
            call_args.join(", ")
        );
        rs.push_str("    LaserError::from_status(st)?;\n");
        if matches!(f.ret_ty, Ty::Sum(_)) {
            let _ = writeln!(rs, "    {ret_rust}::from_tag(out_ret.tag).ok_or(LaserError::InvalidTag(out_ret.tag))");
        } else if f.ret_ty != Ty::Scalar(ScalarTy::Unit) {
            rs.push_str("    Ok(out_ret)\n");
        } else {
            rs.push_str("    Ok(())\n");
        }
        rs.push_str("}\n\n");
    }

    rs.push_str("} // mod ffi\npub use ffi::*;\n");
    rs
}

fn is_class1_param_ty(ty: Ty, defs: TypeDefs<'_>) -> bool {
    match ty {
        Ty::Scalar(_) | Ty::Slice { .. } | Ty::SlabView(_) | Ty::RowEdit(_) => true,
        Ty::Record(_) => defs.ownership(ty) == OwnershipKind::Copy,
        Ty::Sum(id) => defs.sums[id.0 as usize].is_fieldless(),
        _ => false,
    }
}

fn is_class1_ret_ty(ty: Ty, defs: TypeDefs<'_>) -> bool {
    match ty {
        Ty::Scalar(_) => true,
        Ty::Record(_) => defs.ownership(ty) == OwnershipKind::Copy,
        Ty::Sum(id) => defs.sums[id.0 as usize].is_fieldless(),
        _ => false,
    }
}

pub(crate) fn rust_safe_param_ty(ty: Ty, module: &IrModule) -> String {
    match ty {
        Ty::Slice { elem, writable: false } => {
            format!("&[{}]", rust_abi_ty(Ty::Scalar(elem), module))
        }
        Ty::Slice { elem, writable: true } => {
            format!("&mut [{}]", rust_abi_ty(Ty::Scalar(elem), module))
        }
        Ty::RowEdit(rid) => format!("&mut [{}]", module.record(rid).name),
        Ty::SlabView(rid) => format!("&[{}]", module.record(rid).name),
        other => rust_abi_ty(other, module),
    }
}

pub(crate) fn rust_abi_ty(ty: Ty, module: &IrModule) -> String {
    match ty {
        Ty::Scalar(ScalarTy::Bool) => "bool".into(),
        Ty::Scalar(ScalarTy::U8) => "u8".into(),
        Ty::Scalar(ScalarTy::I32) => "i32".into(),
        Ty::Scalar(ScalarTy::U32) => "u32".into(),
        Ty::Scalar(ScalarTy::I64) => "i64".into(),
        Ty::Scalar(ScalarTy::U64) => "u64".into(),
        Ty::Scalar(ScalarTy::Usize(_)) => rust_abi_ty(ty.representation(), module),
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
        Ty::RowEdit(rid) => format!("LaserMutSlice<{}>", module.record(rid).name),
        Ty::SlabView(rid) => format!("LaserSlice<{}>", module.record(rid).name),
        _ => "u64".into(),
    }
}

/// Emit record, slab, and sum declarations in topological dependency order (`aggregate_order`)
/// so mutually nested `record`-in-`sum` and `sum`-in-`record` compile cleanly in ISO C11.
///
/// `_Static_assert(sizeof(T) == N)` is emitted ONLY on fixed-width, non-empty aggregates
/// (`!defs.has_target_dependent_size(ty)`) so 32-bit and `wasm32` targets never fail assertions
/// on `Arena`/`Pool`/`SharedBytes`/`Slice` descriptors (`LLP 0031.000` D7).
pub(crate) fn emit_aggregates(
    out: &mut String,
    m: &IrModule,
    pfx_upper: &str,
    guard_types: bool,
    header_only: bool,
) {
    use std::collections::HashSet;
    let defs = m.type_defs();
    let edits = record_views(m, header_only, true);
    let views = record_views(m, header_only, false);
    let nested = nested_rows(m, &views);
    let mut visible = HashSet::new();
    if header_only {
        for f in m.functions.iter().filter(|f| f.export_abi) {
            visible.insert(f.ret_ty);
            for &p in &f.params {
                visible.insert(f.locals[p.0 as usize].ty);
            }
        }
        for &node in m.aggregate_order.iter().rev() {
            match node {
                Aggregate::Record(id) => {
                    let r = m.record(id);
                    if r.is_pub
                        || r.export_abi
                        || visible.contains(&Ty::Record(id))
                        || visible.contains(&Ty::RowEdit(id))
                        || visible.contains(&Ty::SlabView(id))
                    {
                        visible.insert(Ty::Record(id));
                        visible.extend(r.fields.iter().map(|f| f.ty));
                    }
                }
                Aggregate::Sum(id) => {
                    let s = m.sum(id);
                    if s.is_pub || visible.contains(&Ty::Sum(id)) {
                        visible.insert(Ty::Sum(id));
                        visible.extend(s.variants.iter().flat_map(|v| &v.fields).map(|p| p.1));
                    }
                }
            }
        }
    }
    for &node in &m.aggregate_order {
        match node {
            Aggregate::Record(id) => {
                if header_only && !visible.contains(&Ty::Record(id)) {
                    continue;
                }
                let r = m.record(id);
                let ty_guard = format!("{pfx_upper}TY_{}", r.name);
                let guard_types = guard_types && (!nested.contains(&id) || shared_record(m, r));
                if guard_types {
                    shared_guard(out, m, r, &ty_guard);
                    let _ = writeln!(out, "#ifndef {ty_guard}\n#define {ty_guard}");
                }
                // @ref LLP 0046.012#revision — raise only the first member's
                // alignment. All field offsets are checked below.
                let extended = r.layout_request.is_some() && r.align > 8;
                if extended {
                    out.push_str("#if !defined(__clang__) || !defined(__LP64__) || !(defined(__aarch64__) || defined(__x86_64__))\n#error Unsupported scratch alignment target\n#endif\n");
                }
                out.push_str("typedef struct {\n");
                if extended { let _ = write!(out, "    _Alignas({}) ", r.align); }
                for (i, f) in r.fields.iter().enumerate() {
                    let _ = writeln!(out, "    {} {};", c_ty(f.ty, m), c_field(r, i));
                }
                if r.fields.is_empty() {
                    out.push_str("    uint8_t _empty;\n");
                }
                let _ = writeln!(out, "}} {};", r.name);
                if r.layout_kind == LayoutKind::SlabIbslV1 {
                    if header_only {
                        let _ = writeln!(
                            out,
                            "#define {}_IBSL_STRIDE {}u",
                            r.name.to_uppercase(),
                            r.size
                        );
                    }
                    let _ = writeln!(
                        out,
                        "typedef struct {{ const {} *ptr; uint32_t len; }} SlabView_{};",
                        r.name, r.name
                    );
                }
                if !header_only && r.size > 0 && !defs.has_target_dependent_size(Ty::Record(id)) {
                    let _ = writeln!(
                        out,
                        "_Static_assert(sizeof({}) == {}u, \"Laser layout size mismatch for {}\");",
                        r.name, r.size, r.name
                    );
                }
                if guard_types {
                    let _ = writeln!(out, "#endif /* {ty_guard} */");
                }
                assert_bool_layout(out, r);
                if views.contains(&id) {
                    emit_record_view(out, pfx_upper, r, edits.contains(&id), m);
                } else if r.layout_request.is_some() || nested.contains(&id) || shared_record(m, r) {
                    assert_row_layout(out, r, m);
                }
                out.push('\n');
            }
            Aggregate::Sum(id) => {
                if header_only && !visible.contains(&Ty::Sum(id)) {
                    continue;
                }
                let s = m.sum(id);
                let ty_guard = format!("{pfx_upper}TY_{}", s.name);
                if guard_types {
                    let _ = writeln!(out, "#ifndef {ty_guard}\n#define {ty_guard}");
                }
                out.push_str("typedef struct {\n    uint32_t tag;\n");
                if s.variants.iter().any(|v| !v.fields.is_empty()) {
                    out.push_str("    union {\n");
                    for v in s.variants.iter().filter(|v| !v.fields.is_empty()) {
                        out.push_str("        struct {\n");
                        for (i, (_, ty)) in v.fields.iter().enumerate() {
                            let _ =
                                writeln!(out, "            {} {};", c_ty(*ty, m), c_payload(v, i));
                        }
                        let _ = writeln!(out, "        }} v_{};", v.tag);
                    }
                    out.push_str("    } u;\n");
                }
                let _ = writeln!(out, "}} {};", s.name);
                if guard_types {
                    let _ = writeln!(out, "#endif /* {ty_guard} */");
                }
                out.push('\n');
            }
        }
    }
}
