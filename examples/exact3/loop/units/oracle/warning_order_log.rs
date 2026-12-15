fn lo_warning_log(items: &[(String, String)]) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LOOP_WARNING_OBSERVATIONS") else {
        return;
    };
    let (keys, text) = lo_warning_data(items);
    let tagged = items
        .iter()
        .enumerate()
        .map(|(i, (key, _))| (key.clone(), i.to_string()))
        .collect();
    let expected: Vec<usize> = lo_stock_messages(tagged)
        .iter()
        .map(|v| v.parse().unwrap())
        .collect();
    let line = serde_json::to_string(&(keys, text, expected)).unwrap();
    let mut out = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    writeln!(out, "{line}").unwrap();
}

#[test]
fn lo_warning_cases() {
    let mut seed = 0x2a70d1ebd;
    for n in 0..=65 {
        for _ in 0..2 {
            lo_warning_log(&lo_warning_sample(&mut seed, n));
        }
    }
}
