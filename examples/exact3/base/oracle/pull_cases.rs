// serde_json::Error does not expose its private ErrorCode. Pin its exact
// Display labels and recover the slice cursor from byte-counted columns.
fn json_error(s: &[u8], e: &serde_json::Error) -> (u32, usize) {
    let labels = [
        "EOF while parsing a list",
        "EOF while parsing an object",
        "EOF while parsing a string",
        "EOF while parsing a value",
        "expected `:`",
        "expected `,` or `]`",
        "expected `,` or `}`",
        "expected ident",
        "expected value",
        "invalid escape",
        "invalid number",
        "number out of range",
        "invalid unicode code point",
        "control character (\\u0000-\\u001F) found while parsing a string",
        "key must be a string",
        "lone leading surrogate in hex escape",
        "trailing comma",
        "trailing characters",
        "unexpected end of hex escape",
        "recursion limit exceeded",
    ];
    let msg = e.to_string();
    let code = labels
        .iter()
        .position(|x| msg.split(" at line ").next() == Some(*x))
        .unwrap_or_else(|| panic!("{msg}")) as u32
        + 16;
    assert_eq!(code <= 19, e.is_eof());
    let off = s
        .iter()
        .enumerate()
        .filter(|(_, b)| **b == 10)
        .take(e.line() - 1)
        .last()
        .map_or(0, |(i, _)| i + 1);
    (code, off + e.column())
}

fn number_answer(n: &serde_json::Number) -> (u32, u64) {
    if let Some(x) = n.as_u64() {
        (9, x)
    } else if let Some(x) = n.as_i64() {
        (10, x as u64)
    } else {
        (11, n.as_f64().unwrap().to_bits())
    }
}

fn power_bytes() -> Vec<u8> {
    (0..=308)
        .flat_map(|e| format!("1e{e}").parse::<f64>().unwrap().to_le_bytes())
        .collect()
}

fn numeric_cases() -> Vec<Vec<u8>> {
    let mut cases: Vec<Vec<u8>> = [
        "0",
        "-0",
        "-1",
        "1",
        "-9223372036854775808",
        "-9223372036854775809",
        "18446744073709551615",
        "18446744073709551616",
        "18446744073709551616.9e-1",
        "0.000000000000000000000001",
        "-0.0e+0",
        "1e-308",
        "1e-309",
        "1e-632",
        "5e-324",
        "1.7976931348623157e308",
        "1e309",
        "9e308",
        "-1e-2147483648",
        "1e21474836470",
        "0e2147483648",
        "1e2147483647",
        "1.0e3",
        "1.2E+20",
        "01",
        "-",
        "-x",
        "1.",
        "1.x",
        "1e",
        "1e+",
        "1e-]",
        "-.5",
        "1.234567890123456789012345e-123",
    ]
    .iter()
    .map(|s| s.as_bytes().to_vec())
    .collect();
    cases.push(format!("1{}e-999", "0".repeat(999)).into_bytes());
    cases
}
