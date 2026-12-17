//! @ref LLP 0046.044.008#revision — private, unlinked test fragments.
//! The harness supplies ffi types and binds both sites to its final
//! caller, register adapter and assembly. There is no raw view opener.
use super::{bridge, method};
use crate::{EmitOptions, emit::emit_field_caller, ffi::rust_safe_param_ty};
use laser_ir::{IrFunction, IrModule, columns};
use std::collections::BTreeSet;
use std::fmt::Write;

fn same_signature(a: &IrFunction, b: &IrFunction) -> bool {
    a.ret_ty == b.ret_ty
        && a.params.len() == b.params.len()
        && a.params.iter().zip(&b.params).all(|(i, j)| {
            let x = &a.locals[i.0 as usize];
            let y = &b.locals[j.0 as usize];
            x.name == y.name && (x.ty, x.mode) == (y.ty, y.mode)
        })
}

/// Experimental paired test only. The returned C unit contains the checked
/// caller and a second hidden method bridge. Bind the private sites before compiling Rust.
#[doc(hidden)]
pub fn emit_writer_trial(
    m: &IrModule,
    caller: &str,
    entry: &str,
    region: &str,
    plan: &columns::Plan,
) -> Result<(String, String), String> {
    // Reconstruct the actual walk, recheck every validated edge, and
    // keep the ordinary caller's ban on any undischarged requirement.
    let mut c = emit_field_caller(m, caller, region, Some(plan))?;
    let (validator, methods) = m.borrowed_methods().map_err(|e| e.message)?;
    let f = methods
        .into_iter()
        .find(|f| f.name == entry)
        .ok_or("expected a private @view_method")?;
    let raw = m.functions.iter().find(|f| f.name == caller).unwrap();
    if validator.id != plan.validator
        || !validator.certify.no_alloc
        || !f.certify.no_alloc
        || !same_signature(f, raw)
        || m.pointer_width.is_some()
        || !m.closed_calls
    {
        return Err(
            "writer trial requires the same validation, host signature and no_alloc".into(),
        );
    }
    // The method starts with one fact. With no way to acquire another
    // one, every invocation of the inner function must use the writer's
    // exact whole inputs in validation order, including via helpers.
    let mut seen = BTreeSet::new();
    let mut pending = vec![f.id];
    while let Some(id) = pending.pop() {
        if id == validator.id {
            return Err("writer method may not revalidate storage".into());
        }
        if seen.insert(id.0) {
            let callee = m.func(id);
            if callee.name != region {
                let effects = laser_verify::contracts::scan_fn_effects_exhaustive(callee, m);
                pending.extend(effects.local_calls);
            }
        }
    }
    if !m
        .functions
        .iter()
        .any(|g| g.name == region && seen.contains(&g.id.0))
    {
        return Err("writer method does not reach this region".into());
    }
    let opts = EmitOptions {
        force_all_checks: true,
        symbol_prefix: "k_trial_".into(),
        ..Default::default()
    };
    c.push_str(&bridge(m, &opts, f, "@writer_method"));
    // The raw trial already has its disjointness checks at K entry.
    c.push_str(&super::typed_bridge(
        m,
        &opts,
        raw,
        "@writer_scan",
        super::Bridge::CheckedTrial,
    ));
    let mut rust = String::from(
        "#[allow(dead_code, unused_imports, non_snake_case)]
mod producer {
use super::ffi::{LaserError, LaserSlice, LaserMutSlice};
pub struct CheckedView<'a> {
",
    );
    for (j, &slot) in validator.params.iter().enumerate() {
        let ty = rust_safe_param_ty(validator.locals[slot.0 as usize].ty, m);
        writeln!(rust, "v{j}: {},", ty.replacen('&', "&'a ", 1)).unwrap();
    }
    rust.push_str("}\nimpl CheckedView<'_> {\n");
    // Let the independent safe consumer read the same final allocations.
    for (j, &slot) in validator.params.iter().enumerate() {
        let ty = rust_safe_param_ty(validator.locals[slot.0 as usize].ty, m);
        writeln!(rust, "pub fn input_{j}(&self) -> {ty} {{ self.v{j} }}").unwrap();
    }
    method(m, f, "@writer_call", false, Some("enter"), &mut rust)?;
    method(m, f, "@writer_rescan", false, Some("rescan"), &mut rust)?;
    rust.push_str("}\n");
    rust.push_str(&crate::writer::trial(validator, plan)?);
    rust.push_str("}\npub use producer::{CheckedWriter, CheckedView, WriterError};\n");
    Ok((c, rust))
}
