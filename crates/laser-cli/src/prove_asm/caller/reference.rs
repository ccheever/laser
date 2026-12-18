//! @ref LLP 0049.012.004#revision — the checked reference is an
//! independent K closure. Only Lean declarations cross the boundary.
use super::*;
use laser_emit_c::is_valid_symbol_prefix;
use laser_sunfish::blake3_hex;
use std::path::Path;

pub(in crate::prove_asm) struct Reference {
    pub id: String,
    pub pinned: bool,
    source: String,
    entry: String,
    equations: Equations,
}

pub(super) fn alias(side: Side, module: &str, function: &str) -> Result<Option<String>> {
    let group = match side {
        Side::Solo => return Ok(None),
        Side::Frozen => "Reference",
        Side::Live => "Current",
    };
    if !is_valid_symbol_prefix(module) || !is_valid_symbol_prefix(function) {
        return Err("expected ASCII module and function identifiers".into());
    }
    Ok(Some(format!("{group}.M_{module}.F_{function}")))
}

fn digest<'a>(schema: &str, parts: impl IntoIterator<Item = &'a str>) -> String {
    let mut input = schema.as_bytes().to_vec();
    for part in parts {
        input.extend_from_slice(&(part.len() as u64).to_le_bytes());
        input.extend_from_slice(part.as_bytes());
    }
    blake3_hex(&input)
}

pub(in crate::prove_asm) fn reference(
    path: &Path,
    units: &[BoundModule<'_>],
    dir: &Path,
    names: &str,
    pin: Option<&str>,
) -> Result<Reference> {
    let entry = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("invalid reference entry")?;
    let mut packets = Vec::new();
    let mut sources = vec![entry];
    for unit in units {
        let name = &unit.module().name;
        if name == "laser_rt" || !is_valid_symbol_prefix(name) {
            return Err("invalid reference module".into());
        }
        sources.extend([name.as_str(), unit.source(), unit.ir_hash()]);
        if !unit.variants().is_empty() {
            let file = dir.join(format!("{name}.check.lean"));
            let proved = ProvedAssembly::check(unit, None, &file, blake3_hex)
                .map_err(|e| format!("--model-reference {name}: {e}"))?;
            packets.push(Packets::new(name, &proved));
        }
    }
    let source = digest("laser-model-sources-v1", sources);
    let equations = equations(
        units,
        names,
        packets,
        &source,
        Side::Frozen,
        None,
        false,
        false,
    )
    .map_err(|e| format!("--model-reference: {e}"))?;
    // Include ordered roots, actual equations, packets and common library.
    // Deliberately exclude the candidate, invocation paths and native flags.
    let m = &equations.model;
    let id = digest(
        "laser-model-reference-v1",
        [
            PIN.trim(),
            source.as_str(),
            &m.roots,
            &m.bindings,
            &m.script,
        ],
    );
    if pin.is_some_and(|v| v != id) {
        return Err(format!(
            "--require-model-reference-id mismatch, checked reference is {id}"
        ));
    }
    Ok(Reference {
        id,
        pinned: pin.is_some(),
        source,
        entry: entry.into(),
        equations,
    })
}

pub(in crate::prove_asm) fn export(
    units: &[BoundModule<'_>],
    names: &str,
    comparisons: Option<&str>,
    open_calls: bool,
    packets: Vec<Packets>,
    graph: &str,
    frozen: Option<(Reference, f64)>,
    views: &[crate::prove_asm::fixed_view::View<'_>],
    schedule: Option<&schedule::LoopSchedule>,
    image: Option<&super::super::image::Evidence>,
) -> Result<Model> {
    let side = if frozen.is_some() {
        Side::Live
    } else {
        Side::Solo
    };
    // A reference and a live graph in the same file share their view
    // operations. A pre-existing u64-only reference keeps its exact pin.
    let shared_view32 = frozen.as_ref().is_some_and(|(r, _)| r.equations.has_view32);
    let Equations {
        mut model,
        mut signatures,
        ..
    } = equations(
        units,
        names,
        packets,
        graph,
        side,
        schedule,
        open_calls,
        shared_view32,
    )?;
    if let Some((old, ms)) = frozen {
        let Equations {
            model: base,
            signatures: reference,
            ..
        } = old.equations;
        if comparisons.is_none() {
            return Err("--model-reference requires --require-model-eq".into());
        }
        for (k, v) in reference {
            if signatures.insert(k, v).is_some() {
                return Err("ambiguous reference key".into());
            }
        }
        let mut script = base.script;
        writeln!(script, "\n-- Checked reference {}", old.id).unwrap();
        script.push_str(&model.script);
        model.script = script;
        model.reports.extend(base.reports);
        write!(model.bindings,
            r#""reference":{{"entry":{},"id":"{}","pinned":{},"toolchain":{},"sources_ir_blake3":"{}","roots":{},{}"build_ms":{ms:.3},"native":false}},"#,
            jstr(&old.entry),old.id,old.pinned,jstr(PIN.trim()),old.source,base.roots,base.bindings).unwrap();
    }
    model.script.push_str("\nnamespace Laser.Machine.Caller\n");
    if let Some(pairs) = comparisons {
        compare::emit(&mut model, &signatures, pairs, side)?;
    }
    fixed::emit(&mut model, &signatures, views)?;
    if let Some(image) = image {
        fold::emit(
            &mut model,
            &signatures,
            schedule.ok_or("missing schedule")?,
            image,
        )?;
    }
    for theorem in &model.reports {
        writeln!(model.script, "#print axioms {theorem}").unwrap();
    }
    model.script.push_str("end Laser.Machine.Caller\n");
    Ok(model)
}
