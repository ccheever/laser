use std::io::Write;
fn literal(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for c in bytes {
        s.push_str(&format!("\\x{c:02x}"))
    }
    s.push('"');
    s
}
fn emit(kind: &str, data: &[u8], answer: &[u8]) {
    let mut file = std::io::stdout().lock();
    writeln!(file, "{kind}\t{}\t{}", literal(data), literal(answer)).unwrap();
}
