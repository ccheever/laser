pub(super) fn emit(op: i64, a: &[i64], b: &[i64]) {
    use std::fmt::Write;
    let mut line = format!("{}\t", op);
    for x in [op, a.len() as i64, b.len() as i64]
        .iter()
        .chain(a)
        .chain(b)
    {
        for byte in x.to_le_bytes() {
            write!(line, "{byte:02x}").unwrap();
        }
    }
    println!("gdrow {line}");
}
