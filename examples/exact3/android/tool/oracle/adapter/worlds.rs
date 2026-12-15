fn at_read_worlds(text: &str, app_json: &Path) -> Result<Option<WorldSpec>> {
    let mut data = vec![0; text.len()];
    let mut spans = [0; 3];
    let status = crate::ffi::at_app_worlds(text.as_bytes(), &mut data, &mut spans).unwrap();
    match status {
        0 => return Ok(None),
        1 => {
            let [start, stem, end] = spans.map(|i| i as usize);
            let string = |i: usize| std::str::from_utf8(&data[i..end]).unwrap().to_owned();
            return Ok(Some(WorldSpec {
                package: string(start),
                stem: string(stem),
            }));
        }
        6 => return Err("app.json `worlds.world` must not be empty".into()),
        _ => (),
    }
    // Display the offending Rust value using the original diagnostic format.
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("parse {}: {e}", app_json.display()))?;
    let worlds = &value["worlds"];
    let package = || worlds["world"].as_str().unwrap().trim();
    Err(match status{
        2=>format!("app.json `worlds` must be a JSON object mapping \"world\" to a package name, got {worlds}"),
        3=>format!("Android embedded apps support at most one surface named \"world\" (rules/DEFERRED.md); found worlds keys {:?}",worlds.as_object().unwrap().keys().collect::<Vec<_>>()),
        4=>format!("unsupported Android worlds key {:?}; Android embedded apps require sole surface key \"world\"",worlds.as_object().unwrap().keys().next().unwrap()),
        5=>format!("app.json `worlds.world` must be a package name string, got {}",worlds["world"]),
        7=>format!("invalid world package name {:?}; use an ASCII Cargo package name",package()),
        8=>format!("world package {:?} produces an invalid shader/world stem \"\"",package()),
        _=>unreachable!(),
    })
}
