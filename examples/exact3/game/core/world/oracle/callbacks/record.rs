fn record(op: u32, a: u32, b: u32, c: u32, result: u64) {
    use std::io::Write;
    let mut trace = std::fs::OpenOptions::new().create(true).append(true)
        .open("callbacks.txt").unwrap();
    writeln!(trace, "{op} {a} {b} {c} {result}").unwrap();
}
