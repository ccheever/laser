//! CLI boundary for the named primitive's two-dispatch plan.
use super::*;

pub(super) fn execute(
    command: TileCommand,
    instance: Instance,
    source: &str,
    out: &mut Output<'_>,
) -> std::result::Result<i32, String> {
    if command.debug_skip_checks {
        return Err("attend_decode requires both stages and its host dependency to pass TC3; no debug bypass is provided".into());
    }
    let options = LoweringOptions {
        threads_per_threadgroup: command.threads,
        simdgroup_matrices: command.matrices,
    };
    let plan = attention::lower(&instance, options).map_err(|e| e.to_string())?;
    let stages = attention::emit_plan(&plan).map_err(|e| e.to_string())?;
    if command.mode == "emit" {
        // Both printers use an identical fixed prelude. Retain it once in the
        // combined translation unit; the two checked kernel bodies are unchanged.
        let second = stages[1]
            .find("\n// execution contract:")
            .ok_or("missing emitted dispatch contract")?;
        out.text(&format!("// attend_decode: dispatch split, buffer dependency barrier, dispatch combine in one command buffer.\n{}\n{}",stages[0],&stages[1][second..]));
        return Ok(0);
    }
    let mut input = synthetic_buffers(&instance);
    for (name, path) in &command.inputs {
        let b = instance
            .kernel()
            .buffers
            .iter()
            .find(|b| b.name == *name && b.access == Access::Read)
            .ok_or_else(|| format!("--input '{name}' must name a read buffer"))?;
        let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        input.insert(
            name.clone(),
            buffer_from_bytes(b.element, &bytes).map_err(|e| e.to_string())?,
        );
    }
    let output = &instance
        .kernel()
        .buffers
        .iter()
        .find(|b| b.access == Access::Write)
        .unwrap()
        .name;
    if command.outputs.keys().any(|name| name != output) {
        return Err("--output must name the attention output".into());
    }
    let mut reference = input.clone();
    interpret(&instance, &mut reference).map_err(|e| e.to_string())?;
    let revision = laser_core::revision_of(&[command.path.as_bytes(), source.as_bytes()]);
    let mut row = record("tile", &revision);
    row.set("command", "run");
    row.set("kernel", instance.kernel().name.as_str());
    row.set("pattern_check", "checked");
    row.set("dispatches", 2usize);
    row.set("record_bytes", plan.record_bytes);
    let mut result = reference.clone();
    let mut text = format!("{}: reference complete", instance.kernel().name);
    row.set("status", "reference");
    if command.device {
        let envelope =
            attention::envelope(&instance, options, &input).map_err(|e| e.to_string())?;
        result = input;
        let run = attention::run_device(&plan, &mut result).map_err(|e| e.to_string())?;
        let comparison = attention::compare(&instance, &reference, &result, &envelope)
            .map_err(|e| e.to_string())?;
        row.set("status", "agreement");
        row.set("device", run.device.as_str());
        row.set("device_seconds", run.device_seconds);
        row.set("maximum_absolute_error", comparison.maximum_absolute_error);
        let mut declared = Json::object();
        declared.set("kind", "attention per-head absolute bound");
        for (head, bound) in envelope.absolute.iter().enumerate() {
            declared.set(head.to_string(), *bound);
        }
        row.set("envelope", declared);
        text = format!(
            "{}: agreement ({} elements, max absolute error {}); two dispatches on {}",
            instance.kernel().name,
            comparison.elements,
            comparison.maximum_absolute_error,
            run.device
        );
    }
    let bytes = buffer_bytes(&result[output]);
    if let Some(path) = command.outputs.get(output) {
        std::fs::write(path, &bytes).map_err(|e| format!("{path}: {e}"))?;
    }
    row.set("output_elements", result[output].len());
    row.set(
        "output_fnv1a64",
        format!(
            "{:016x}",
            bytes
                .iter()
                .fold(0xcbf29ce484222325u64, |a, b| (a ^ u64::from(*b))
                    .wrapping_mul(0x100000001b3))
        ),
    );
    row.set("text", text);
    out.emit(row);
    Ok(0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn attention_cli_checks_emits_and_runs() {
        let path = format!(
            "{}/../laser-tile/examples/attend_decode.tile",
            env!("CARGO_MANIFEST_DIR")
        );
        for mode in ["check", "emit", "run"] {
            let args = [
                "tile",
                mode,
                &path,
                "--param",
                "L=7",
                "--param",
                "SPLITS=8",
                "--param",
                "D=64",
                "--threads",
                "256",
            ];
            let args = if mode == "check" {
                &args[..9]
            } else {
                &args[..]
            };
            let mut out = Vec::new();
            let mut err = Vec::new();
            let code = crate::run_with_io(
                &args.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
                &mut std::io::empty(),
                &mut out,
                &mut err,
            );
            assert_eq!(
                code,
                0,
                "{} {}",
                String::from_utf8_lossy(&out),
                String::from_utf8_lossy(&err)
            );
            if mode == "emit" {
                let out = String::from_utf8(out).unwrap();
                assert!(out.contains("tile_decode_attention_split"));
                assert!(out.contains("tile_decode_attention_combine"));
            }
        }
    }
}
