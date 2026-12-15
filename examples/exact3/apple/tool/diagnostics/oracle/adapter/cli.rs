// Project the K leaf table into the Rust API's native scalar values.
// Command inputs are UTF-8 loans. K quotes, parses and selects them.
#[doc(hidden)]
pub fn diag_leaves(wire: &[u8], terminal: bool) -> Vec<serde_json::Value> {
    use serde_json::Value;
    let mut bytes = vec![0; wire.len()];
    let mut buf = vec![0; wire.len()];
    let mut tape = vec![0; 4 * (wire.len() + 1)];
    let mut rows = vec![0; wire.len() + 1];
    let count = diag_k::at_cli_read(wire, terminal, &mut buf, &mut tape, &mut rows, &mut bytes)
        .unwrap() as usize;
    assert!(count > 0 && count <= rows.len());
    let mut start = 0;
    rows[..count]
        .iter()
        .map(|row| {
            let end = *row as u32 as usize;
            let field = &bytes[start..end];
            start = end;
            match row >> 32 {
                1 => Value::String(String::from_utf8(field.to_vec()).unwrap()),
                2 => Value::Null,
                3 => Value::from(field[0]),
                4 => Value::Bool(true),
                5 => Value::Bool(false),
                _ => unreachable!(),
            }
        })
        .collect()
}
#[doc(hidden)]
pub fn diag_cli(mode: u32, argv: &[String]) -> Vec<serde_json::Value> {
    let mut flat = Vec::new();
    let mut ends = Vec::new();
    for part in argv {
        flat.extend(part.as_bytes());
        ends.push(u32::try_from(flat.len()).unwrap());
    }
    let mut buf = vec![0; 32 + flat.len() + 4 * ends.len()];
    loop {
        let n = diag_k::at_cli_args(&flat, &ends, mode == 32, &mut buf).unwrap();
        assert_ne!(n, 0);
        if n != u32::MAX {
            return diag_leaves(&diag_bytes(mode, &buf[..n as usize]), false);
        }
        buf.resize(buf.len().checked_mul(2).unwrap(), 0);
    }
}
