fn lo_declared_log(
    catalog: &Units,
    path: &str,
    looked: bool,
    owner: Option<&str>,
    prose: Option<bool>,
    result: bool,
) {
    use std::io::Write;
    let Some(file) = std::env::var_os("LOOP_DECLARED_OBSERVATIONS") else {
        return;
    };
    let (keys, packages, split, text) = lo_declaration_data(catalog);
    let row = (
        path, looked, owner, prose, keys, packages, split, text, result,
    );
    let mut out = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(file)
        .unwrap();
    writeln!(out, "{}", serde_json::to_string(&row).unwrap()).unwrap();
}

#[test]
fn lo_declared_cases() {
    let mut seed = 0xa723f071;
    for i in 0..444 {
        let (catalog, path, prose) = lo_declared_sample(&mut seed, i);
        let _ = catalog.undeclared(path, &|_| prose);
    }
    let mut catalog = budget::lo_empty();
    catalog.units.push(Unit {
        package: Some("pkg".into()),
        source: Some("file".into()),
        paths: vec![".".into(), "lib".into()],
        ..Default::default()
    });
    catalog.owner_by_directory.insert("p".into(), "pkg".into());
    for path in [
        "./a",
        "file",
        "files",
        "lib/a",
        "p/file",
        "library",
        "copied/row.toml",
        "a.md",
    ] {
        let _ = catalog.undeclared(path, &|s| s.ends_with(".md"));
    }
    catalog.units[0].paths = vec![String::new()];
    let _ = catalog.undeclared("unlisted", &|_| false);
    // Without an owner no package matches, not even an empty name.
    let mut catalog = budget::lo_empty();
    catalog.units.push(Unit { package: Some(String::new()), ..Default::default() });
    let _ = catalog.undeclared("z", &|_| false);
}
