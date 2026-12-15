fn observe(op: &str, number: u64, a: &str, b: &str, c: &str, custom: &[&str]) {
    use std::io::Write;
    fn hex(s: &str) -> String {
        s.bytes().map(|b| format!("{b:02x}")).collect()
    }
    let Some(path) = std::env::var_os("SANITIZE_TRACE") else {
        return;
    };
    let schemes = custom
        .iter()
        .map(|s| format!("{}:", hex(s)))
        .collect::<String>();
    let thread = std::thread::current();
    let test = thread.name().unwrap_or("-");
    let line = format!(
        "{test}\t{op}\t{number}\t{}\t{}\t{}\t{schemes}\n",
        hex(a),
        hex(b),
        hex(c)
    );
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _hold = LOCK.lock().unwrap();
    let mut trace = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    trace.write_all(line.as_bytes()).unwrap();
}
