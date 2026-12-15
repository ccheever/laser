fn lo_lookup_inputs() -> Vec<(Units, Unit, Vec<&'static str>)> {
    let mut cases = Vec::new();
    for dirs in [
        vec![],
        vec![""],
        vec!["a"],
        vec!["a", "a/b", "a/b/c", "game", "Lé", "x"],
        vec![
            "", "a", "a/b", "a/b/c", "a/b/", "b", "a/b/d", "Lé", "x", "/", "//", "//b",
        ],
        vec![
            "a", "b", "c", "d", "f", "g", "t", "w", "ne", "no", "z", "x", "Z", "y", "we",
        ],
    ] {
        let mut catalog = budget::lo_empty();
        for (i, d) in dirs.iter().enumerate() {
            catalog
                .owner_by_directory
                .insert(d.to_string(), format!("p{i}"));
        }
        let mut unit = Unit::default();
        unit.source = dirs.first().map(|s| s.to_string());
        unit.paths = dirs.iter().skip(1).map(|s| s.to_string()).collect();
        if dirs.len() == 6 {
            unit.paths.insert(1, "loop/tables/units".to_owned());
        }
        cases.push((
            catalog,
            unit,
            vec![
                "",
                "a",
                "b",
                "f",
                "x",
                "z",
                "Z",
                "we",
                "no",
                "u",
                "z/",
                "ab",
                "/",
                "//b/f",
                "a/b/",
                "a/b//d",
                "a/b/c",
                "a/b/d/hello",
                "a/b/x",
                "Lé",
                "Lé/f",
                "L",
                "game/game",
                "./a",
                "///",
                "loop/tables/units",
                "loop/tables/units/a.toml",
            ],
        ));
    }
    cases
}
