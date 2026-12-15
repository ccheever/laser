include!("inputs.inc");

// JSON null loses the distinction between an absent bound and a nonfinite
// bound. Encode actual nonfinite Rust results as strings in float slots.
fn float_wire(text: String, schema: &ModuleSchema) -> String {
    let TypeRef::Float { min, max } = schema.published_values[0].ty else {
        panic!()
    };
    let mut wire = text;
    for (key, value) in [("min", min), ("max", max)] {
        if let Some(v) = value.filter(|n| !n.is_finite()) {
            wire = wire.replace(&format!("\"{key}\":null"), &format!("\"{key}\":\"{v}\""));
        }
    }
    wire
}
fn audit_readers() {
    for (a, b) in [
        ("inf", "-inf"),
        ("nan", "-inf"),
        ("-nan", "+nan"),
        ("+inf", "nan"),
        ("-0.0", "0.0"),
    ] {
        let raw = audit_float(a, b);
        vector(
            "module_schema_from_toml",
            &raw,
            ModuleSchema::from_toml(&raw)
                .map(|s| float_wire(serde_json::to_string(&s).unwrap(), &s)),
        );
        vector(
            "protocol_schema_from_toml",
            &raw,
            ProtocolSchema::from_toml(&raw)
                .map(|s| float_wire(serde_json::to_string(&s).unwrap(), &s.schema)),
        );
    }
}
fn audit_imports() {
    use std::fs;
    let app = std::env::temp_dir().join("graph-cases");
    fs::create_dir(&app).unwrap();
    let app = app.canonicalize().unwrap();
    let ids = (0..65)
        .map(|i| format!("local/part{i}"))
        .collect::<Vec<_>>();
    let manifest = json!({"packages":ids}).to_string();
    fs::write(app.join("app.json"), &manifest).unwrap();
    let mut nodes = vec![];
    for i in 0..64 {
        let src = format!(
            "use Missing from \"{}\"\nmodule:\n  value x: int",
            ids[i + 1]
        );
        let dir = app.join("modules").join(&ids[i][6..]);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("module.contract"), &src).unwrap();
        nodes.push(parsed(&ids[i], &src));
    }
    // At 63 frames the next unit is still requested. At 64, the
    // reference refuses before asking for the final file.
    let file = app.join("modules/part63/module.contract");
    let request = fields([ids[63].clone(), file.display().to_string()]);
    vector(
        "interface",
        (app.to_str().unwrap(), &ids[0], &manifest, &nodes[..63]).ms_bytes(),
        Err(format!("read:{request}")),
    );
    vector(
        "interface",
        (app.to_str().unwrap(), &ids[0], &manifest, &nodes[..]).ms_bytes(),
        local::interface(&app, &ids[0]).map(|_| unreachable!()),
    );
    fs::remove_dir_all(app).unwrap();
}
