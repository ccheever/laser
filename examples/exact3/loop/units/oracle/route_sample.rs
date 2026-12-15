struct LoRow {
    gate: bool,
    source: bool,
    exempt: bool,
    prepare: bool,
    paths: Vec<String>,
    package: Option<String>,
    failure: u32,
}

fn lo_route_inputs() -> Vec<LoRow> {
    let mut rows = Vec::new();
    for exempt in [true, false] {
        for (gate, source) in [(false, true), (true, false), (true, true)] {
            for (paths, package) in [
                ("", None),
                ("game", None),
                ("game", Some("gpu")),
                ("", Some("game/a")),
                ("game gpu", Some("")),
                ("game", Some("Cargo.lock")),
                ("", Some("other")),
                ("game other", None),
                ("other game", None),
                ("apple/world android/shell", None),
                ("game/a/../b", None),
                ("Cargo.lock", None),
                ("game Cargo.lock", None),
                ("rust-toolchain game", None),
                ("game rust-toolchain.toml", None),
                ("game package.json", None),
                ("game bun.lock", None),
                ("game Bun.lock", None),
                ("game Cargo.toml", None),
                ("game package.jsonx", None),
                ("gpu/a game/b bun.lock", Some("android/shell")),
            ] {
                for prepare in [true, false] {
                    let allowed = gate && source && paths == "game" && package.is_none();
                    for failure in 0..=5 {
                        if failure == 1 || failure > 0 && !allowed {
                            continue;
                        }
                        rows.push(LoRow {
                            gate,
                            source,
                            exempt,
                            prepare,
                            paths: paths.split_whitespace().map(String::from).collect(),
                            package: package.map(String::from),
                            failure,
                        });
                    }
                }
            }
        }
    }
    rows
}
