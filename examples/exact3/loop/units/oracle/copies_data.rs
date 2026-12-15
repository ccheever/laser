fn lo_copy_data(units: &Units) -> (Vec<u64>, Vec<u64>, Vec<u64>, String) {
    let (prices, mut text) = lo_rows(units);
    let mut put = |value: Option<&str>| {
        let Some(s) = value else { return u64::MAX };
        let key = (text.len() as u64) << 32 | s.len() as u64;
        text.push_str(s);
        key
    };
    let mut keys = Vec::new();
    for u in &units.units {
        let gate = match u.gate {
            None => 0,
            Some(false) => 1,
            Some(true) => 2,
        };
        keys.extend([
            put(Some(&u.id)),
            put(u.source.as_deref()),
            put(u.package.as_deref()),
            gate | ((u.whole_tables as u64) << 2),
        ]);
    }
    let mut declarations = Vec::new();
    for (file, rows) in &units.copy_rows {
        for (at, row) in rows {
            declarations.extend([put(Some(file)), put(Some(at))]);
            for key in ["check", "package", "prepare"] {
                declarations.push(put(row.get(key).and_then(toml::Value::as_str)));
            }
        }
    }
    (prices, keys, declarations, text)
}
