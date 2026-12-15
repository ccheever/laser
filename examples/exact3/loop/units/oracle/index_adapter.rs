fn lo_index<'a>(units: &Units, keys: &[LoKey<'a>]) -> Paths<'a> {
    use super::lo_port::ffi;
    let mut paths = Paths::default();
    #[cfg(any(test, debug_assertions))]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("ranges") {
        return paths;
    }
    let (words, text) = lo_index_pack(units, keys);
    let mut cells = vec![0; 3 + keys.len() * 8];
    let size = ffi::lo_units_ranges(&words, text.as_bytes(), &mut cells).unwrap();
    assert_eq!(size as usize, cells.len());
    count_selection!(units.work.steps(cells[2]));
    for row in cells[3..3 + 6 * cells[0] as usize].chunks_exact(6) {
        let name = keys[row[0] as usize].0;
        let start = row[1] as usize;
        paths.prefixes.insert(name, start..row[2] as usize);
        if row[4] & 8 != 0 {
            paths.names.push(name);
        }
        if row[5] != 0 {
            let owner = keys[row[3] as usize - 1].1.unwrap();
            paths
                .owners
                .entry(owner)
                .or_default()
                .push(start..row[5] as usize);
        }
    }
    assert_eq!(paths.names.len(), cells[1] as usize);
    paths
}

#[cfg(test)]
pub(super) fn lo_index_contract() {
    let mut units = lo_empty();
    units.inputs.insert("pkg".into(), Default::default());
    let keys = [
        ("a-b", None),
        ("a", Some("pkg")),
        ("a/b", None),
        ("a/c", Some("nested")),
        ("a/c/d", None),
        ("copied/a.toml", None),
    ];
    let paths = lo_index(&units, &keys);
    assert_eq!(paths.names, ["a", "a/b", "a/c/d", "a-b"]);
    assert_eq!(paths.owners["pkg"], [0..2]);
    assert_eq!(paths.owners["nested"], [2..3]);
    assert_eq!(paths.prefixes["a"], 0..3);
    assert_eq!(paths.prefixes["copied/a.toml"], 4..4);
}
