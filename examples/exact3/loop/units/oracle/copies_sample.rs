fn lo_copy_sample(seed: &mut u64, n: usize) -> Units {
    let mut draw = || {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        *seed ^ (*seed >> 32)
    };
    let files = ["copied/a.toml", "copied/b.toml", "copied/é.toml"];
    let names = [
        "", "b", "a", "a.b", "a.b.c", "a.c", "a..x", "a.", "b.é", ".a", "a.🦀", ".",
    ];
    let checks = ["x", "y", "x", ""];
    let opts = [None, None, Some("a"), Some("")];
    let mut units = lo_empty();
    for i in 0..n {
        let file = files[draw() as usize % 3];
        let name = names[draw() as usize % names.len()];
        let copied = draw() % 5 != 0;
        units.units.push(super::Unit {
            id: if copied {
                format!("{file}:{name}")
            } else {
                format!("copies/{i}")
            },
            source: copied.then(|| file.to_string()),
            check: checks[draw() as usize % 4].into(),
            package: opts[draw() as usize % 4].map(str::to_string),
            prepare: opts[draw() as usize % 4].map(str::to_string),
            gate: match draw() % 6 {
                0 => None,
                1 => Some(false),
                _ => Some(true),
            },
            whole_tables: draw() % 5 == 0,
            measured_ms: Some(draw() % 17),
            ..Default::default()
        });
    }
    for _ in 0..draw() % (n as u64 + 4) {
        let file = files[draw() as usize % 3];
        let name = names[draw() as usize % names.len()];
        let mut table = toml::Table::new();
        if n != 0 && draw() % 4 != 0 {
            let u = &units.units[draw() as usize % n];
            for (key, value) in ["check", "package", "prepare"]
                .into_iter()
                .zip(u.copy_signature())
            {
                if let Some(s) = value {
                    table.insert(key.into(), toml::Value::String(s.into()));
                }
            }
        } else {
            table.insert("check".into(), toml::Value::Integer(1));
        }
        let row = (name.to_string(), toml::Value::Table(table));
        let entries = units.copy_rows.entry(file.to_string()).or_default();
        if draw() % 5 == 0 {
            entries.push(row.clone());
        }
        entries.push(row);
    }
    units
}
