pub(crate) fn xtc_observe(input: serde_json::Value) {
    use std::io::Write;
    if let Some(path) = std::env::var_os("XTC_ROTATION_INPUTS") {
        let mut file = std::fs::OpenOptions::new().append(true).open(path).unwrap();
        let name = std::thread::current().name().unwrap_or_default().to_owned();
        let line = serde_json::json!([name, input]);
        file.write_all(format!("{line}\n").as_bytes()).unwrap();
    }
}
