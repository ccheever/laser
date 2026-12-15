pub fn record(op: u32, args: &[u32], fields: &[&str], answer: &str) {
    use std::io::Write;
    let Ok(file) = std::env::var("WEB_SHAPES_TRACE") else {
        return;
    };
    let mut raw = String::new();
    let mut ends = vec![0];
    for field in fields {
        raw.push_str(field);
        ends.push(raw.len());
    }
    fn hex(s: &str) -> String {
        s.bytes().map(|b| format!("{b:02x}")).collect()
    }
    let line = format!(
        "{}\t{op}\t{}\t{}\t{}\t{}\n",
        std::thread::current().name().unwrap_or("-"),
        args.iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(","),
        ends.iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(","),
        hex(&raw),
        hex(answer)
    );
    static TRACE: std::sync::OnceLock<std::sync::Mutex<std::fs::File>> = std::sync::OnceLock::new();
    let mut f = TRACE.get_or_init(|| std::sync::Mutex::new(
        std::fs::OpenOptions::new().append(true).open(file).unwrap()
    )).lock().unwrap();
    f.write_all(line.as_bytes()).unwrap();
}
