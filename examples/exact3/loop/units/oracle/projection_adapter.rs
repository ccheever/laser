fn lo_projection_plan(words: &[u64], text: &str) -> (u64, Vec<usize>, Vec<usize>) {
    let mut cells = vec![0; 3 + words.len() / 2];
    let actual =
        super::lo_port::ffi::lo_units_projection(words, text.as_bytes(), &mut cells).unwrap();
    assert_eq!(actual, cells.len() as u64);
    let ordinals = |values: &[u64]| values.iter().map(|&v| v as usize).collect();
    let split = 3 + cells[1] as usize;
    (
        cells[0],
        ordinals(&cells[3..split]),
        ordinals(&cells[split..3 + cells[2] as usize]),
    )
}

fn lo_projection<'a>(units: &'a Units) -> (Paths<'a>, Range<usize>) {
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("projection") {
        return (Paths::default(), 0..0);
    }
    let input = lo_projection_keys(units);
    let (keys, text) = lo_index_pack(units, &input);
    let (_checks, ordinary, named) = lo_projection_plan(&keys, &text);
    count_selection!(units.work.path_checks(_checks));
    let selected: Vec<_> = ordinary.into_iter().map(|i| input[i]).collect();
    let mut paths = lo_index(units, &selected);
    let all = 0..paths.names.len();
    for i in named {
        let path = input[i].0;
        let at = paths.names.len();
        paths.prefixes.insert(path, at..at + 1);
        paths.names.push(path);
    }
    (paths, all)
}

#[cfg(test)]
pub(super) fn lo_projection_contract() {
    let mut units = lo_empty();
    units.units.push(super::Unit {
        paths: vec![".".into(), "loop/tables/recorded.jsonl".into(), "a".into()],
        ..Default::default()
    });
    let (paths, all) = lo_projection(&units);
    assert_eq!(all, 0..1);
    assert_eq!(paths.names, ["a", "loop/tables/recorded.jsonl"]);
}
