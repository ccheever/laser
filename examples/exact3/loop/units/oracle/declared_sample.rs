fn lo_declared_sample(seed: &mut u64, index: usize) -> (Units, &'static str, bool) {
    const PATHS: &[&str] = &[
        "Cargo.lock",
        "Cargo.toml",
        "pieces.toml",
        "owners.toml",
        "loop/tables/units.toml",
        "loop/tables/units/a.toml",
        "loop/tables/units/b/c.toml",
        "loop/tables/units/.toml",
        "copied/a.toml",
        "copied/b/a.toml",
        "copy.toml",
        "copied/not.tomlx",
        "copied",
        "copied/",
        "copied/.toml",
        "copied/a.tomL",
        "a",
        "a/b",
        "ab",
        "a/b/c",
        "a//b",
        "",
        "a/",
        "d",
        "b",
        "é",
        "é/α",
        "é/α/b",
        ".",
        "./a",
        "setup.md",
        "loop/tables/replay-ceilings.toml",
        "loop/tables/recorded.jsonl",
        "loop/src/hourly/replay-ceilings.toml",
        "loop/src/hourly/recorded.jsonl",
        "loop/src/hourly/replay-ceilings.toml/",
        "loop/tables/recorded.jsonl.bak",
    ];
    let mut next = || {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (*seed >> 32) as usize
    };
    let mut catalog = budget::lo_empty();
    let path = PATHS[index % PATHS.len()];
    let prose = next() % 3 == 0;
    // The owner lookup log identifies a match by name, so each directory
    // gets a distinct package name.
    let base = next();
    for (k, dir) in ["", "a", "a/b", "é"].into_iter().enumerate() {
        if next() % 3 == 0 {
            catalog
                .owner_by_directory
                .insert(dir.to_string(), format!("p{}", (base + k) % 4));
        }
    }
    for _ in 0..next() % 5 {
        let mut unit = Unit::default();
        if next() % 3 != 0 {
            unit.package = Some(format!("p{}", next() % 4));
        }
        if next() % 2 != 0 {
            unit.source = Some(PATHS[next() % PATHS.len()].into());
        }
        for _ in 0..next() % 5 {
            unit.paths.push(PATHS[next() % PATHS.len()].into());
        }
        catalog.units.push(unit);
    }
    (catalog, path, prose)
}
