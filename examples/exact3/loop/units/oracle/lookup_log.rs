fn lo_lookup_write(value: serde_json::Value) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LOOP_LOOKUP_OBSERVATIONS") else {
        return;
    };
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    writeln!(file, "{value}").unwrap();
}

fn lo_owner_log(catalog: &Units, path: &str, result: Option<&str>, visits: u64) {
    let rows = lo_directories(catalog);
    let (keys, text) = lo_spans(rows.iter().map(|r| r.0));
    let entry = result.map_or(0, |name| {
        let mut ids = rows.iter().enumerate().filter(|(_, r)| r.1 == name);
        let id = ids.next().unwrap().0;
        assert!(ids.next().is_none());
        id + 1
    });
    lo_lookup_write(serde_json::json!([0, path, keys, text, visits, entry]));
}

fn lo_read_log(unit: &Unit, path: &str, answer: bool) {
    let (keys, text) = lo_spans(&unit.paths);
    lo_lookup_write(serde_json::json!([
        1,
        path,
        keys,
        text,
        unit.whole_tables,
        unit.source,
        answer
    ]));
}

#[test]
fn lo_lookup_cases() {
    for (catalog, mut unit, paths) in lo_lookup_inputs() {
        for path in paths {
            let _ = catalog.owner(path);
            let _ = unit.reads_unit_file(path);
            unit.whole_tables = !unit.whole_tables;
            let _ = unit.reads_unit_file(path);
        }
    }
}
