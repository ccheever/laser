//! @ref LLP 0049.017.000#revision — abstract direct uses, leaving the
//! transitive closure and its proof of packet substitution unchanged.
use super::*;

pub(super) struct Slot {
    provider: String,
    span: [u32; 2],
    target: String,
    signature: String,
}

pub(super) fn call(
    slots: &mut Vec<Slot>,
    m: &IrModule,
    f: &IrFunction,
    span: [u32; 2],
    target: String,
) -> Result<String> {
    let mut signature = String::new();
    for id in &f.params {
        let t = shape(m, f.locals[id.0 as usize].ty)?;
        write!(signature, "({t}) → ").unwrap();
    }
    write!(signature, "Option ({})", shape(m, f.ret_ty)?).unwrap();
    let name = format!("run.site{}", slots.len());
    slots.push(Slot {
        provider: format!("{}.{}", m.name, f.name),
        span,
        target,
        signature,
    });
    Ok(name)
}

pub(super) fn emit<'a>(
    ex: &mut Export<'a>,
    index: usize,
    f: &'a IrFunction,
    entry: usize,
    scope: &str,
    reports: &mut Vec<String>,
) -> Result<String> {
    let m = ex.modules[index];
    let module = &m.name;
    let function = &f.name;
    if !laser_emit_c::is_valid_symbol_prefix(module)
        || !laser_emit_c::is_valid_symbol_prefix(function)
    {
        return Err("--open-calls needs ASCII identifiers".into());
    }
    if ex.table.contains_key(&(index, f.id.0)) {
        return Err(format!(
            "--open-calls needs an ordinary caller, got selected {module}.{function}"
        ));
    }
    // All providers are already closed. Keep this traversal's loop
    // declarations out of the ordinary equality and schedule proofs.
    let start = ex.script.len();
    let closed = std::mem::take(&mut ex.used);
    ex.opening = Some(Vec::new());
    let body = body::emit(ex, index, m, f, "invoke", None)?;
    let turns = ex.script.split_off(start);
    let slots = ex.opening.take().unwrap();
    ex.used = closed;
    if slots.is_empty() {
        return Err(format!(
            "--open-calls found no calls in {module}.{function}"
        ));
    }
    let namespace = format!("Open.M_{module}.F_{function}");
    let script = &mut ex.script;
    writeln!(script, "namespace {namespace}\nstructure Calls where").unwrap();
    for (i, slot) in slots.iter().enumerate() {
        writeln!(script, "  site{i} : {}", slot.signature).unwrap();
    }
    script.push_str(&turns);
    let params = binders(m, f, &f.params)?;
    let ret = shape(m, f.ret_ty)?;
    writeln!(script, "def invoke (run : Calls) (fuel : Nat){params} : Option ({ret}) := do\n{body}def actual (run : Dispatch) (fuel : Nat) : Calls where").unwrap();
    let mut sites = vec![];
    for (i, slot) in slots.iter().enumerate() {
        writeln!(script, "  site{i} := {} run fuel", slot.target).unwrap();
        sites.push(format!(
            r#"{{"field":"site{i}","provider":{},"lowered_span":{:?}}}"#,
            jstr(&slot.provider),
            slot.span
        ));
    }
    writeln!(
        script,
        "abbrev closed := entry{entry}
theorem binding (run : Dispatch) (fuel : Nat) :
    closed run fuel = invoke (actual run fuel) fuel := by rfl
end {namespace}"
    )
    .unwrap();
    reports.push(format!("{scope}{namespace}.binding"));
    Ok(format!(
        r#","open_calls":{{"model":"{scope}{namespace}","sites":[{}]}}"#,
        sites.join(",")
    ))
}
