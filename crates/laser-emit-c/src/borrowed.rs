//! @ref LLP 0046.040.002.001#revised-boundary — one trusted Rust/C
//! implementation. Only the generated Rust module can construct the view
//! in safe code. The private bridge is not a callable public C interface.

pub mod trial;

use crate::{
    EmitOptions, EmittedBundle,
    emit::CEmitter,
    ffi::{c_ty, rust_abi_ty, rust_safe_param_ty},
    is_valid_symbol_prefix,
    names::rust_reserved,
    try_emit_module,
};
use laser_ir::{IrFunction, IrModule, Ty};
use laser_verify::CheckedModule;
use std::fmt::Write;

// Use the same fixed digest as Sunfish. The cache already depends on
// this emitter, so importing the cache crate here would create a cycle.
#[path = "../../laser-sunfish/src/blake3.rs"]
mod identity;

pub fn emit_borrowed_view(
    proof: &CheckedModule<'_>,
    opts: EmitOptions,
    inline: Option<&str>,
    writer: bool,
) -> Result<(EmittedBundle, String), String> {
    let m = proof.module();
    if !cfg!(unix) || m.pointer_width.is_some() {
        return Err("borrowed views require the native Unix host ABI".into());
    }
    if !proof.failures().is_empty()
        || m.has_errors()
        || !m.closed_calls
        || !m.externs.is_empty()
        || !m.imported_fns.is_empty()
        || !opts.static_internal
        || opts.header_inline
        || opts.guard_loops
        || opts.guard_sums
        || opts.audit_deleted_checks
        || !is_valid_symbol_prefix(&opts.symbol_prefix)
    {
        return Err("borrowed views require a standalone checked K module".into());
    }
    // Require a complete row for every portable function, including
    // private entries that may be unreachable from a public K caller.
    for f in &m.functions {
        proof
            .check_results(f)
            .map_err(|(_, why)| format!("{}: {why}", f.name))?;
    }
    let (validator, methods) = m.borrowed_methods().map_err(|e| e.message)?;
    for f in std::iter::once(validator).chain(methods.iter().copied()) {
        if !f.certify.no_alloc {
            return Err(format!(
                "{} requires certify no_alloc for a borrowed view",
                f.name
            ));
        }
    }
    if methods
        .iter()
        .any(|f| !is_valid_symbol_prefix(&f.name) || rust_reserved(&f.name) || f.name == "new")
        || m.records.iter().any(|r| r.name == "CheckedView")
        || m.sums.iter().any(|s| s.name == "CheckedView")
    {
        return Err("reserved Rust view name".into());
    }
    let mut bundle = match inline {
        Some(name) => crate::emit_named_record(m, name, opts.clone())?,
        None => try_emit_module(m, opts.clone())?,
    };
    let mut native = String::new();
    let mut rust = String::from(
        "\n// Trusted paired binding. Do not use the private ABI from other code.\n\
         #[allow(dead_code, unused_imports, non_snake_case, clippy::too_many_arguments)]\n\
         mod laser_borrowed {\n\
         use super::ffi::{LaserError, LaserSlice, LaserMutSlice};\n\
         #[derive(Clone, Copy)]\npub struct CheckedView<'a> {\n",
    );
    for (i, &p) in validator.params.iter().enumerate() {
        let ty = rust_safe_param_ty(validator.locals[p.0 as usize].ty, m);
        writeln!(rust, "    v{i}: {},", ty.replacen('&', "&'a ", 1)).unwrap();
    }
    rust.push_str("}\nimpl<'a> CheckedView<'a> {\n");
    for (index, f) in std::iter::once(validator).chain(methods).enumerate() {
        let symbol = format!("@entry{index}");
        native.push_str(&bridge(m, &opts, f, &symbol));
        method(m, f, &symbol, index == 0, None, &mut rust)?;
    }
    rust.push_str("}\n");
    if writer {
        if m.records
            .iter()
            .any(|r| matches!(r.name.as_str(), "CheckedWriter" | "WriterError"))
            || m.sums
                .iter()
                .any(|s| matches!(s.name.as_str(), "CheckedWriter" | "WriterError"))
        {
            return Err("reserved Rust writer name".into());
        }
        rust.push_str(&crate::writer::emit(validator)?);
    }
    rust.push_str("}\npub use laser_borrowed::CheckedView;\n");
    if writer {
        rust.push_str("pub use laser_borrowed::{CheckedWriter,WriterError};\n");
    }
    // Bind the actual generated texts, including retained-slot order, the
    // validator body, target and the compiler's selected check mask.
    let mut bytes = Vec::new();
    for s in [
        "borrowed-v1",
        std::env::consts::ARCH,
        std::env::consts::OS,
        &usize::BITS.to_string(),
        if cfg!(target_endian = "little") {
            "little"
        } else {
            "big"
        },
        &m.source,
        &bundle.c_source,
        &bundle.rust_ffi,
        &native,
        &rust,
    ] {
        bytes.extend_from_slice(&(s.len() as u64).to_le_bytes());
        bytes.extend_from_slice(s.as_bytes());
    }
    let tag = identity::blake3_hex(&bytes);
    let prefix = format!("laser_view_{tag}_");
    bundle
        .c_source
        .push_str(&native.replace("@entry", &format!("{prefix}entry")));
    bundle
        .rust_ffi
        .push_str(&rust.replace("@entry", &format!("{prefix}entry")));
    Ok((bundle, prefix))
}

fn bridge(m: &IrModule, opts: &EmitOptions, f: &IrFunction, symbol: &str) -> String {
    typed_bridge(
        m,
        opts,
        f,
        symbol,
        if f.validated.is_empty() {
            Bridge::Validator
        } else {
            Bridge::Method
        },
    )
}

enum Bridge {
    Validator,
    Method,
    CheckedTrial,
}

fn typed_bridge(
    m: &IrModule,
    opts: &EmitOptions,
    f: &IrFunction,
    symbol: &str,
    kind: Bridge,
) -> String {
    // Reuse the ordinary checked foreign-entry alias rules, including
    // partial overlaps and the write performed via out_ret. Keep the
    // actual K implementation static even for a chosen method.
    let mut emitter = CEmitter::new(m, opts.clone());
    let mut args = Vec::new();
    writeln!(
        emitter.c,
        "\n__attribute__((visibility(\"hidden\"))) uint32_t {symbol}("
    )
    .unwrap();
    for &id in &f.params {
        let name = format!("l_{}", id.0);
        let ty = c_ty(f.locals[id.0 as usize].ty, m);
        writeln!(emitter.c, "    {ty} {name},").unwrap();
        args.push(name);
    }
    let open = matches!(kind, Bridge::Validator);
    let result = if open {
        "uint8_t".to_owned()
    } else {
        c_ty(f.ret_ty, m)
    };
    writeln!(emitter.c, "    {result} *out_ret) {{").unwrap();
    if !matches!(kind, Bridge::CheckedTrial) {
        emitter.emit_export_disjointness_checks(f);
    }
    if open {
        writeln!(
            emitter.c,
            "    bool ok = false;\n    uint32_t status = {}{}({}, &ok);",
            opts.symbol_prefix,
            f.name,
            args.join(", ")
        )
        .unwrap();
        emitter
            .c
            .push_str("    if (!status) *out_ret = ok ? 1 : 0;\n    return status;\n}\n");
        return emitter.c;
    }
    writeln!(
        emitter.c,
        "    return {}{}({}, out_ret);\n}}",
        opts.symbol_prefix,
        f.name,
        args.join(", ")
    )
    .unwrap();
    emitter.c
}

fn method(
    m: &IrModule,
    f: &IrFunction,
    symbol: &str,
    open: bool,
    trial: Option<&str>,
    rust: &mut String,
) -> Result<(), String> {
    let mut params = Vec::new();
    let mut ffi = Vec::new();
    let mut convert = String::new();
    let mut args = Vec::new();
    let mut fields = Vec::new();
    if !open {
        params.push("&self".to_string());
    }
    for (i, &p) in f.params.iter().enumerate() {
        let l = &f.locals[p.0 as usize];
        let raw = rust_abi_ty(l.ty, m);
        ffi.push(format!("a{i}: {raw}"));
        let held = f
            .validated
            .first()
            .and_then(|v| v.inputs.iter().position(|&id| id == p));
        let value = if let Some(slot) = held {
            format!("self.v{slot}")
        } else {
            if !is_valid_symbol_prefix(&l.name) {
                return Err("unsupported view argument".into());
            }
            let name = format!("a{i}_{}", l.name);
            let mut ty = rust_safe_param_ty(l.ty, m);
            if open {
                ty = ty.replacen('&', "&'a ", 1);
                fields.push(format!("v{i}: {name}"));
            }
            params.push(format!("{name}: {ty}"));
            name
        };
        if let Ty::Slice { writable, .. } = l.ty {
            let (ty, ptr) = if writable {
                ("LaserMutSlice", "as_mut_ptr")
            } else {
                ("LaserSlice", "as_ptr")
            };
            let len = if held.is_some() {
                // The constructor checked the exact slice, including its length.
                format!("{value}.len() as u32")
            } else {
                writeln!(convert,"    let len{i} = u32::try_from({value}.len()).map_err(|_| LaserError::OverflowTrap)?;").unwrap();
                format!("len{i}")
            };
            args.push(format!("{ty} {{ ptr: {value}.{ptr}(), len: {len} }}"));
        } else {
            args.push(value);
        }
    }
    let raw_result = if open {
        "u8".to_owned()
    } else {
        rust_abi_ty(f.ret_ty, m)
    };
    let (name, result) = if open {
        ("new", "Option<Self>")
    } else {
        (f.name.as_str(), raw_result.as_str())
    };
    // @ref LLP 0046.044.008#revision — the experimental machine
    // implementation is not covered by the portable proof.
    let (qualifier, name) = match trial {
        Some(binding) => ("unsafe ", binding),
        None => ("", name),
    };
    writeln!(
        rust,
        "#[inline]\npub {qualifier}fn {name}({}) -> Result<{result}, LaserError> {{",
        params.join(", ")
    )
    .unwrap();
    writeln!(rust, "    unsafe extern \"C\" {{ #[link_name = \"{symbol}\"] fn invoke({}, answer: *mut {raw_result}) -> u32; }}",ffi.join(", ")).unwrap();
    rust.push_str(&convert);
    writeln!(rust, "    let mut answer = {raw_result}::default();").unwrap();
    rust.push_str(
        "    // SAFETY: exact paired ABI, live slice loans, disjoint edits and a local result.\n",
    );
    writeln!(
        rust,
        "    let status = unsafe {{ invoke({}, &mut answer) }};",
        args.join(", ")
    )
    .unwrap();
    rust.push_str("    LaserError::from_status(status)?;\n");
    if open {
        writeln!(
            rust,
            "    match answer {{ 1 => Ok(Some(Self {{ {} }})), 0 => Ok(None), _ => Err(LaserError::ContractViolation) }}",
            fields.join(", ")
        )
        .unwrap();
    } else {
        rust.push_str("    Ok(answer)\n");
    }
    rust.push_str("}\n");
    Ok(())
}
