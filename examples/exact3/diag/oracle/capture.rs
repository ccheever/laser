use std::io::Write;
fn blob(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for &x in bytes {
        if (32..=126).contains(&x) && x != 34 && x != 92 {
            s.push(x as char);
        } else {
            s.push_str(&format!("\\x{x:02x}"));
        }
    }
    s.push('"');
    s
}
fn vector(call: String) {
    writeln!(
        std::fs::OpenOptions::new()
            .append(true)
            .open(std::env::var("VECTORS").unwrap())
            .unwrap(),
        "{call}"
    )
    .unwrap();
}
