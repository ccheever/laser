fn lo_owner<'a>(catalog: &'a Units, path: &str) -> (Option<&'a str>, u64) {
    use lo_port::ffi;
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("owner") {
        return (None, 0);
    }
    let rows = lo_directories(catalog);
    let (keys, text) = lo_spans(rows.iter().map(|r| r.0));
    let mut slots = vec![0; keys.len() * 2 + 1];
    let size = ffi::lo_units_dirs(&keys, &text, &mut slots).unwrap();
    assert_eq!(size, slots.len() as u64);
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("dirs") {
        slots.fill(0);
    }
    assert!(path.len() <= (u32::MAX - 2) as usize);
    let answer = ffi::lo_units_owner(path.as_bytes(), &text, &keys, &slots).unwrap();
    let result = (answer as u32)
        .checked_sub(1)
        .map(|i| rows[i as usize].1.as_str());
    (result, answer >> 32)
}

fn lo_reads_file(unit: &Unit, path: &str) -> bool {
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("reads_file") {
        return false;
    }
    let (keys, text) = lo_spans(&unit.paths);
    lo_port::ffi::lo_units_reads_file(
        path.as_bytes(),
        unit.whole_tables,
        unit.source.is_some(),
        unit.source.as_deref().unwrap_or("").as_bytes(),
        &keys,
        &text,
    )
    .unwrap()
}

#[cfg(test)]
fn lo_lookup_contract() {
    let mut catalog = budget::lo_empty();
    catalog
        .owner_by_directory
        .insert("".into(), "workspace".into());
    catalog.owner_by_directory.insert("a".into(), "pkg".into());
    let start = catalog.work.counts().path_checks;
    assert_eq!(catalog.owner("a/b/c"), Some("pkg"));
    assert_eq!(catalog.work.counts().path_checks - start, 3);
    let unit = Unit {
        source: Some("file".into()),
        ..Unit::default()
    };
    assert!(unit.reads_unit_file("file"));
    assert!(!unit.reads_unit_file("file/sub"));
}
