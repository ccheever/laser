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
    let (c, validator, f) = checked(m, caller, entry, region, plan, "")?;
    let mut rust = view(m, validator);
    method(m, f, "@writer_call", false, Some("enter"), &mut rust)?;
    method(m, f, "@writer_rescan", false, Some("rescan"), &mut rust)?;
    finish(&mut rust, validator, plan)?;
    Ok((c, rust))
}

fn checked<'m>(
    m: &'m IrModule,
    caller: &str,
    entry: &str,
    region: &str,
    plan: &columns::Plan,
    suffix: &str,
) -> Result<(String, &'m IrFunction, &'m IrFunction), String> {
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
    let target = m.functions.iter().find(|g| g.name == region).unwrap();
    let seen = reachable(m, f, Some(target.id));
    if seen.contains(&validator.id.0) {
        return Err("writer method may not revalidate storage".into());
    }
    if !seen.contains(&target.id.0) {
        return Err("writer method does not reach this region".into());
    }
    let opts = EmitOptions {
        force_all_checks: true,
        symbol_prefix: "k_trial_".into(),
        ..Default::default()
    };
    c.push_str(&bridge(m, &opts, f, &format!("@writer_method{suffix}")));
    // The raw trial already has its disjointness checks at K entry.
    c.push_str(&super::typed_bridge(
        m,
        &opts,
        raw,
        &format!("@writer_scan{suffix}"),
        super::Bridge::CheckedTrial,
    ));
    Ok((c, validator, f))
}

fn view(m: &IrModule, validator: &IrFunction) -> String {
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
    rust
}

fn finish(rust: &mut String, validator: &IrFunction, plan: &columns::Plan) -> Result<(), String> {
    rust.push_str("}\n");
    rust.push_str(&crate::writer::trial(validator, plan)?);
    rust.push_str("}\npub use producer::{CheckedWriter, CheckedView, WriterError};\n");
    Ok(())
}

fn reachable(m: &IrModule, f: &IrFunction, stop: Option<laser_ir::FnId>) -> BTreeSet<u32> {
    let mut seen = BTreeSet::new();
    let mut pending = vec![f.id];
    while let Some(id) = pending.pop() {
        if seen.insert(id.0) && Some(id) != stop {
            let effects = laser_verify::contracts::scan_fn_effects_exhaustive(m.func(id), m);
            pending.extend(effects.local_calls);
        }
    }
    seen
}

// @ref LLP 0046.044.010#revision — every member keeps its own
// complete substitution and independently linked caller and rescan.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct WriterMember<'a> {
    pub caller: &'a str,
    pub entry: &'a str,
    pub region: &'a str,
    pub plan: &'a columns::Plan,
}

fn held(f: &IrFunction, validator: &IrFunction) -> Result<Vec<usize>, String> {
    let [fact] = f.validated.as_slice() else {
        return Err("expected one validated clause".into());
    };
    if fact.validator != validator.id {
        return Err("different method validator".into());
    }
    fact.inputs
        .iter()
        .map(|id| {
            f.params
                .iter()
                .position(|p| p == id)
                .ok_or_else(|| "expected validated parameter".into())
        })
        .collect()
}

/// Return separate private C translation units in request order, and
/// one Rust unit. Each named link slot must be bound by the test driver.
#[doc(hidden)]
pub fn emit_writer_family(
    m: &IrModule,
    members: &[WriterMember<'_>],
) -> Result<(Vec<String>, String), String> {
    if members.len() < 2 {
        return Err("expected multiple writer members".into());
    }
    let mut callers = BTreeSet::new();
    let mut entries = BTreeSet::new();
    let mut targets = BTreeSet::new();
    let mut units = vec![];
    for &WriterMember {
        caller,
        entry,
        region,
        plan,
    } in members
    {
        if !crate::is_valid_symbol_prefix(entry)
            || !callers.insert(caller)
            || !entries.insert(entry)
        {
            return Err("invalid or duplicate writer member".into());
        }
        // checked calls emit_field_caller, which reconstructs the entire
        // plan in m and requires equality before we compare the shared walk.
        let (c, v, f) = checked(m, caller, entry, region, plan, &format!("_{entry}@"))?;
        let target = m.functions.iter().find(|g| g.name == region).unwrap();
        let raw = m.functions.iter().find(|g| g.name == caller).unwrap();
        if !targets.insert(target.id.0) || !plan.same_walk(members[0].plan) {
            return Err("duplicate region or incompatible validator walk".into());
        }
        units.push((c, v, f, raw, target));
    }
    let (_, validator, first, ..) = units[0];
    let mut rust = view(m, validator);
    let mut output = vec![];
    let inputs = held(first, validator)?;
    for (c, v, f, raw, target) in units {
        if v.id != validator.id
            || held(f, validator)? != inputs
            || held(target, validator)? != inputs
        {
            return Err("different validated input positions".into());
        }
        for root in [f, raw] {
            let seen = reachable(m, root, None);
            if !seen.contains(&target.id.0) || seen.intersection(&targets).count() != 1 {
                return Err(format!(
                    "{} must reach only its own machine region",
                    root.name
                ));
            }
            if root.id == f.id && seen.contains(&validator.id.0) {
                return Err("writer method may not revalidate storage".into());
            }
        }
        for (symbol, name) in [("call", "enter"), ("rescan", "rescan")] {
            method(
                m,
                f,
                &format!("@writer_{symbol}_{}@", f.name),
                false,
                Some(&format!("{name}_{}", f.name)),
                &mut rust,
            )?;
        }
        output.push(c);
    }
    finish(&mut rust, validator, members[0].plan)?;
    Ok((output, rust))
}
