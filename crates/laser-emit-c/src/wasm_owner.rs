//! @ref LLP 0043.033.002#paired-interface — compile the same checked
//! private session as the native host and publish only its Wasm facade.
use crate::ffi::{c_ty, scalar_tag};
use crate::names::c_field;
use crate::owner::{emit_storage, function, packed_result};
use crate::{EmitOptions, is_valid_symbol_prefix};
use laser_ir::*;
use laser_syntax::compact::HostOwner;
use std::fmt::Write as _;

pub struct WasmOwner {
    pub source: String,
    pub exports: Vec<String>,
    pub schema: String,
    pub checks_emitted: u32,
    pub checks_elided: u32,
}

// All labels here are checked ASCII names. Only module stems can also
// contain hyphens. The host compares the schema before resolving exports.
pub fn emit_wasm_owner(
    m: &IrModule,
    owner: &HostOwner,
    name: &str,
    force_all_checks: bool,
) -> Result<WasmOwner, String> {
    if !is_valid_symbol_prefix(name)
        || owner.tag != format!("__ko{}_{name}_", name.len())
        || !m
            .name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        || m.pointer_width == Some(PointerWidth::W64)
        || !m.imported_fns.is_empty()
        || !m.imported_roms.is_empty()
    {
        return Err("expected a wasm32 owner with only checked record imports".into());
    }
    if !owner.records.is_empty() {
        return Err("private owner messages require a native issuing session".into());
    }
    let opts = EmitOptions {
        force_all_checks,
        ..EmitOptions::default()
    };
    let (mut unit, private) = emit_storage(m, owner, opts, false)?;
    let mut code = include_str!("wasm_owner.c.in").to_string();
    let mut exports: Vec<_> = [
        "begin", "create", "destroy", "restart", "end", "reserve", "base",
    ]
    .map(String::from)
    .into();
    let mut methods = Vec::new();
    for (j, method) in owner.methods.iter().enumerate() {
        let f = function(m, &format!("{}call_{method}", owner.tag))?;
        let params = &f.params[owner.fields.len()..];
        let signature = emit_call(m, f, params, j, method, &mut code)?;
        methods.push(signature);
        exports.push(format!("call_{method}"));
    }
    let schema = format!(
        r#"{{"version":1,"module":"{}","owner":"{name}","prefix":"$","methods":[{}]}}"#,
        m.name,
        methods.join(",")
    );
    // Frame the canonical templates before substituting either marker.
    // The private prefix already includes provider identity and checked C.
    let mut hash = 0xcbf29ce484222325u64;
    for part in [&private, &schema, &code] {
        for b in (part.len() as u64)
            .to_le_bytes()
            .into_iter()
            .chain(part.bytes())
        {
            hash = (hash ^ u64::from(b)).wrapping_mul(0x100000001b3);
        }
    }
    let prefix = format!("laserk_owner_v1_{hash:016x}_");
    unit.c_source
        .push_str(&code.replace('@', &private).replace('$', &prefix));
    Ok(WasmOwner {
        source: unit.c_source,
        exports: exports
            .into_iter()
            .map(|suffix| format!("{prefix}{suffix}"))
            .collect(),
        schema: schema.replace('$', &prefix),
        checks_emitted: unit.checks_emitted,
        checks_elided: unit.checks_elided,
    })
}

fn scalar_name(s: ScalarTy) -> &'static str {
    if matches!(s, ScalarTy::Usize(_)) {
        "usize32"
    } else {
        scalar_tag(s)
    }
}

// @ref LLP 0043.033.002#checked-exchange — a validated output and
// nonoverlapping mutable arguments precede even a purely scalar call.
fn emit_call(
    m: &IrModule,
    f: &IrFunction,
    params: &[LocalId],
    index: usize,
    name: &str,
    code: &mut String,
) -> Result<String, String> {
    let mut signature = Vec::new();
    let mut decl = String::new();
    let mut args = String::new();
    let mut checks = String::new();
    let mut spans = vec![];
    let (size, align) = ty_size_align(f.ret_ty, &m.records);
    if size == 0 || !align.is_power_of_two() {
        return Err(format!("invalid Wasm owner result layout for {name}"));
    }
    writeln!(checks, "    if (!@span(out, 1, {size}, {align})) return 3;").unwrap();
    for (i, id) in params.iter().enumerate() {
        let local = &f.locals[id.0 as usize];
        let label = &local.name;
        let ty = c_ty(local.ty, m);
        let (kind, mode) = match local.ty {
            Ty::Scalar(s) => {
                // An i32 boundary must check the whole argument before
                // narrowing. Wasm does not enforce a C caller's range.
                if matches!(s, ScalarTy::Bool | ScalarTy::U8) {
                    let max = if s == ScalarTy::Bool { 1 } else { 255 };
                    write!(decl, ", uint32_t a{i}").unwrap();
                    writeln!(checks, "    if (a{i} > {max}) return 3;").unwrap();
                } else {
                    write!(decl, ", {ty} a{i}").unwrap();
                }
                write!(args, ", a{i}").unwrap();
                (scalar_name(s), "value")
            }
            Ty::Slice { elem, writable } => {
                let (stride, alignment) = elem.size_align();
                let element = c_ty(Ty::Scalar(elem), m);
                write!(decl, ", uint32_t a{i}, uint32_t n{i}").unwrap();
                writeln!(
                    checks,
                    "    if (!@span(a{i}, n{i}, {stride}, {alignment})) return 3;"
                )
                .unwrap();
                let bytes = format!("n{i} * {stride}u");
                writeln!(
                    checks,
                    "    if (!@apart(out, {size}, a{i}, {bytes})) return 3;"
                )
                .unwrap();
                for (other, count, edit) in &spans {
                    if writable || *edit {
                        writeln!(
                            checks,
                            "    if (!@apart(a{other}, {count}, a{i}, {bytes})) return 3;"
                        )
                        .unwrap();
                    }
                }
                spans.push((i, bytes, writable));
                write!(args, ", ({ty}){{ ({element} *)(@exchange + a{i}), n{i} }}").unwrap();
                (scalar_name(elem), if writable { "edit" } else { "read" })
            }
            _ => return Err(format!("unsupported Wasm owner argument {label}")),
        };
        signature.push(format!(
            r#"{{"name":"{label}","type":"{kind}","mode":"{mode}"}}"#
        ));
    }
    let ct = c_ty(f.ret_ty, m);
    writeln!(
        code,
        "uint32_t $call_{name}(uint32_t slot{decl}, uint32_t out) {{"
    )
    .unwrap();
    code.push_str("    if (!@session) return 1;\n    if (@session->poisoned) return 5;\n");
    code.push_str(&checks);
    let call = format!("@method{index}(@session, slot{args}");
    // Exclusive owner scalar methods use the private packed transport.
    // Expose status separately and never commit the low word on failure.
    // Wasm uses ordinary slots. Only paged native calls can be shared.
    if packed_result(f.ret_ty, true).is_some() {
        writeln!(code, "    uint64_t pair = {call});").unwrap();
        writeln!(code, "    uint32_t status = (uint32_t)(pair >> 32);").unwrap();
        writeln!(code, "    {ct} value = ({ct})(uint32_t)pair;").unwrap();
    } else {
        writeln!(code, "    {ct} value = {{0}};").unwrap();
        writeln!(code, "    uint32_t status = {call}, &value);").unwrap();
    }
    code.push_str("    if (status) return status;\n");
    // @ref LLP 0043.033.002#checked-exchange — expose only the
    // fixed-width scalar copies to freestanding Clang. Each destination
    // passed the span checks above and is disjoint from the typed local.
    let result = match f.ret_ty {
        Ty::Scalar(s) => {
            code.push_str("    __builtin_memcpy(@exchange + out, &value, sizeof(value));\n");
            format!(r#""type":"{}""#, scalar_name(s))
        }
        Ty::Record(id) => {
            let r = m.record(id);
            if r.fields.iter().map(|f| f.size).sum::<u32>() != r.size {
                writeln!(code, "    memset(@exchange + out, 0, {size});").unwrap();
            }
            let mut fields = vec![];
            for (i, field) in r.fields.iter().enumerate() {
                let Ty::Scalar(s) = field.ty else {
                    return Err("expected a plain owner result".into());
                };
                let label = c_field(r, i);
                writeln!(
                    code,
                    "    __builtin_memcpy(@exchange + out + {}, &value.{label}, {});",
                    field.offset, field.size
                )
                .unwrap();
                fields.push(format!(
                    r#"{{"name":"{}","type":"{}","offset":{}}}"#,
                    field.name,
                    scalar_name(s),
                    field.offset
                ));
            }
            let origin = r.defining_mod.as_deref().unwrap_or(&m.name);
            format!(
                r#""type":"record","name":"{}","origin":"{origin}","fields":[{}]"#,
                r.name,
                fields.join(",")
            )
        }
        _ => return Err("expected a scalar or copied owner result".into()),
    };
    code.push_str("    return 0;\n}\n");
    Ok(format!(
        r#"{{"name":"{name}","args":[{}],"result":{{{result},"size":{size},"align":{align}}}}}"#,
        signature.join(",")
    ))
}
