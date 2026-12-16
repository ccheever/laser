fn lo_events<'a>(units: &'a Units, paths: Paths<'a>, all: Range<usize>) -> Cases<'a> {
    use super::lo_port::ffi;
    let (rows, keys, owners, text) =
        lo_event_inputs(units, &paths, |i, gate, keys, text, owners| {
            if ffi::lo_units_event_kind(gate, keys, text.as_bytes()).unwrap() == 2 {
                for pkg in units.selection_packages(&units.units[i]) {
                    for span in paths.owners.get(pkg).into_iter().flatten() {
                        owners.push(lo_event_key(span.start, span.end));
                    }
                }
            }
        });
    let count = paths.names.len();
    let offset = 6 + 2 * count;
    let mut cells = vec![0; offset + keys.len() + 2 * owners.len()];
    let need = ffi::lo_units_endpoints(
        all.end as u32,
        count as u32,
        &rows,
        &keys,
        &owners,
        text.as_bytes(),
        &mut cells,
    )
    .unwrap();
    assert_eq!(need as usize, cells.len());
    count_selection!(units.work.steps(cells[0]));
    count_selection!(units.work.path_checks(cells[1]));
    #[cfg(any(test, debug_assertions))]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("endpoints") {
        return Cases {
            names: paths.names,
            events: vec![Vec::new(); count + 1],
        };
    }
    let events = cells[3..5 + count]
        .windows(2)
        .map(|p| {
            cells[offset + p[0] as usize..offset + p[1] as usize]
                .iter()
                .map(|&word| ((word >> 1) as usize, word & 1 != 0))
                .collect()
        })
        .collect();
    Cases {
        names: paths.names,
        events,
    }
}

#[cfg(test)]
pub(super) fn lo_events_contract() {
    let mut units = lo_empty();
    units.units.push(super::Unit {
        paths: vec![".".into(), "a".into(), "loop/tables/recorded.jsonl".into()],
        gate: Some(true),
        ..Default::default()
    });
    let mut paths = Paths::default();
    paths.names = vec!["a", "loop/tables/recorded.jsonl"];
    paths.prefixes.insert("a", 0..1);
    paths.prefixes.insert("loop/tables/recorded.jsonl", 1..2);
    let cases = lo_events(&units, paths, 0..1);
    assert_eq!(
        cases.events,
        vec![
            vec![(0, true)],
            vec![(0, false), (0, true)],
            vec![(0, false)]
        ]
    );
}
