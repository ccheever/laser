mod at_views;
fn at_fields_trace(entry: &str) {
    use std::io::Write;
    if let Some(path) = std::env::var_os("FIELDS_TRACE") {
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        file.write_all(format!("{entry}\n").as_bytes()).unwrap();
    }
}
