// The stock directory map in sorted order, as the harvest records it.
fn lo_directories(catalog: &Units) -> Vec<(&String, &String)> {
    let mut rows: Vec<_> = catalog.owner_by_directory.iter().collect();
    rows.sort_unstable();
    rows
}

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
    // Keep repeated directory tables out of the byte stream. Serialize a
    // table change with its first lookup so each reference has one meaning.
    static LAST: std::sync::Mutex<Option<(Vec<u64>, Vec<u8>)>> = std::sync::Mutex::new(None);
    let mut previous = LAST.lock().unwrap();
    let table = (keys, text);
    if previous.as_ref() == Some(&table) {
        lo_lookup_write(serde_json::json!([2, path, visits, entry]));
    } else {
        lo_lookup_write(serde_json::json!([
            0, path, table.0, table.1, visits, entry
        ]));
        *previous = Some(table);
    }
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
