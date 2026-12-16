// Catalogs that reach every step of the report: nested and root package
// directories, dependency cycles and unknown names, workspace rows, named
// timing files, identical commands, copied declarations and tight margins.
fn lo_report_sample(seed: u64) -> Units {
    let mut state = seed;
    let mut draw = move || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state ^ (state >> 29)
    };
    let mut units = lo_empty();
    units.selection_margin_ms = [1, 9, 25, 30000][draw() as usize % 4];
    let names = ["a", "b", "c", "d-e", "é"];
    let directories = ["a", "a/b", "c", "", "x/y", "a/b/c", "é", "loop/tables/recorded.jsonl"];
    for name in names {
        if draw() % 4 == 0 {
            continue;
        }
        let mut dependencies = std::collections::BTreeSet::new();
        for _ in 0..draw() % 4 {
            dependencies.insert(["a", "b", "c", "d-e", "é", "ext"][draw() as usize % 6].to_string());
        }
        let package = super::Package {
            directory: directories[draw() as usize % directories.len()].into(),
            member: draw() % 2 == 0,
            edition: String::new(),
            targets: Vec::new(),
            dependencies,
            closure: Default::default(),
            workspace_keys: Default::default(),
        };
        units.packages.insert(name.into(), package);
        if draw() % 2 == 0 {
            units.inputs.insert(name.into(), Default::default());
        }
    }
    let paths = [
        "a", "a/b", "a/b/c", "c", ".", "x", "x/y/z", "x/y", "a-b", "é/ü", "",
        "loop/tables/recorded.jsonl", "loop/src/hourly/replay-ceilings.toml",
        "loop/tables/replay-ceilings.toml", "Cargo.lock", "Cargo.toml", "owners.toml",
        "pieces.toml", "copied/k.toml", "loop/tables/units.toml", "loop/tables/units/u.toml",
    ];
    let checks = ["t", "u", "cargo test -p a", "v w"];
    let files = ["copied/k.toml", "copied/m.toml"];
    let ats = ["copy[0]", "copy[1]", "copy[0].x", "a.b", ""];
    for i in 0..draw() % 9 {
        let copied = draw() % 4 == 0;
        let file = files[draw() as usize % 2];
        let at = ats[draw() as usize % ats.len()];
        let mut u = super::Unit {
            id: if copied { format!("{file}#{at}") } else { format!("row-{i}") },
            source: copied.then(|| file.to_string()),
            check: checks[draw() as usize % checks.len()].into(),
            prepare: [None, None, Some("p".to_string())][draw() as usize % 3].clone(),
            package: [None, Some("missing"), Some("a"), Some("b"), Some("c"), Some("é")][draw() as usize % 6]
                .map(str::to_string),
            gate: [None, Some(false), Some(true), Some(true)][draw() as usize % 4],
            block_on_dependency_change: draw() % 3 == 0,
            whole_tables: draw() % 7 == 0,
            ..Default::default()
        };
        let price = [0, 1, 4, 7, 3001, 12000][draw() as usize % 6];
        match draw() % 3 {
            0 => u.measured_ms = Some(price),
            1 => u.budget_ms = Some(price),
            _ => {
                u.measured_ms = Some(price);
                u.budget_ms = Some(draw() % 9);
            }
        }
        for _ in 0..draw() % 5 {
            u.paths.push(paths[draw() as usize % paths.len()].into());
        }
        units.units.push(u);
    }
    // A twin with the same command and measurement differs only in budget
    // presence: absent against Some(0) is a command sum refusal.
    if !units.units.is_empty() && draw() % 3 == 0 {
        let mut twin = units.units[draw() as usize % units.units.len()].clone();
        twin.id = format!("twin-{}", units.units.len());
        twin.source = None;
        twin.gate = Some(true);
        twin.measured_ms = twin.measured_ms.or(Some(5));
        twin.budget_ms = if twin.budget_ms.is_some() { None } else { Some(0) };
        units.units.push(twin);
    }
    for _ in 0..draw() % 5 {
        let file = files[draw() as usize % 2];
        let at = ats[draw() as usize % ats.len()];
        let mut table = toml::Table::new();
        let n = units.units.len();
        if n != 0 && draw() % 4 != 0 {
            let u = &units.units[draw() as usize % n];
            for (key, value) in ["check", "package", "prepare"].into_iter().zip(u.copy_signature()) {
                if let Some(s) = value {
                    table.insert(key.into(), toml::Value::String(s.into()));
                }
            }
        } else {
            table.insert("check".into(), toml::Value::Integer(1));
        }
        units.copy_rows.entry(file.to_string()).or_default().push((at.to_string(), toml::Value::Table(table)));
    }
    units
}
