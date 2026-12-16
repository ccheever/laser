fn lo_decode_json(result: &Result<(Unit, bool), String>) -> serde_json::Value {
    use serde_json::json;
    let text = |v: &Option<String>| v.clone();
    let number = |v: Option<u64>| v.map(|n| n.to_string());
    match result {
        Err(error) => json!({ "error": error }),
        Ok((unit, has_requires)) => json!({
            "flags": [unit.whole_tables, unit.cargo_inputs, unit.quiet, unit.daily, unit.warm,
                      unit.block_on_dependency_change, *has_requires],
            "check": unit.check,
            "prepare": text(&unit.prepare),
            "build_prepare": text(&unit.build_prepare),
            "tool_build": text(&unit.tool_build),
            "hourly_seconds": number(unit.hourly_seconds.map(f64::to_bits)),
            "budget_ms": number(unit.budget_ms),
            "linux_budget_ms": number(unit.linux_budget_ms),
            "measured_ms": number(unit.measured_ms),
            "readings_ms": unit.readings_ms.map(|r| r.map(|n| n.to_string())),
            "max_format_files": number(unit.max_format_files.map(|n| n as u64)),
            "platform": unit.platform.map(|p| if p == Platform::Linux { "linux" } else { "macos" }),
            "publishes": text(&unit.publishes),
            "simulator_slots": number(unit.simulator_slots.map(|n| n as u64)),
            "builds": text(&unit.builds),
            "gate": unit.gate,
            "unavailable_exit": unit.unavailable_exit.map(|n| n.to_string()),
            "awaited": unit.awaited.as_ref().map(|a| json!([a.reason, a.until, a.diagnostic])),
            "package": text(&unit.package),
            "exclusive": unit.exclusive,
            "prebuilt": unit.prebuilt,
            "paths": unit.paths,
            "requires": unit.requires,
        }),
    }
}

fn lo_decode_log(file: &str, text: &str, result: &Result<(Unit, bool), String>) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LOOP_DECODE_OBSERVATIONS") else {
        return;
    };
    let row = serde_json::json!([file, text, lo_decode_json(result)]);
    let mut out = std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
    writeln!(out, "{row}").unwrap();
}

#[test]
fn lo_decode_cases() {
    // Every declaration in the pinned tree, then targeted refusals.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tables/units");
    let mut files: Vec<_> = std::fs::read_dir(&root).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    for path in files {
        let name = format!("loop/tables/units/{}", path.file_name().unwrap().to_str().unwrap());
        let _ = parse_unit(&name, &std::fs::read_to_string(&path).unwrap());
    }
    for text in lo_decode_samples() {
        let _ = parse_unit("loop/tables/units/sample.toml", text);
    }
    for text in lo_decode_numbers() {
        let _ = parse_unit("loop/tables/units/numbers.toml", text);
    }
    // A file name longer than every byte the projection writes, so the
    // refusal prefix sets the least dst loan of an accepted declaration.
    let long = format!("loop/tables/units/{}.toml", "n".repeat(180));
    for text in ["check = \"x\"\n", "check = \"x\"\nwhole_tables = true\n", "check = 1\n"] {
        let _ = parse_unit(&long, text);
    }
}
