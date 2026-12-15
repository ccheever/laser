// One input for each public serde_json cause, plus the audited escapes.
fn main() {
    let nested = "[".repeat(128);
    let inputs: &[&[u8]] = &[
        b"[",
        b"{",
        b"\"",
        b"",
        br#"{"x" 1}"#,
        b"[1 2]",
        br#"{"x":1 "y":2}"#,
        b"fax",
        b"\xef\xbb\xbf",
        br#""\u+123""#,
        b"01",
        b"1e999",
        b"\"\xff\"",
        b"\"\x01\"",
        b"{1:2}",
        br#""\udc00""#,
        b"[1,]",
        b"true x",
        br#""\ud800""#,
        nested.as_bytes(),
        br#""\u-123""#,
    ];
    for input in inputs {
        let error = serde_json::from_slice::<serde_json::Value>(input).unwrap_err();
        let cause = error.to_string();
        let label = cause.split(" at line ").next().unwrap();
        let offset = input
            .iter()
            .enumerate()
            .filter(|(_, b)| **b == 10)
            .take(error.line() - 1)
            .last()
            .map_or(0, |(i, _)| i + 1)
            + error.column();
        let hex: String = input.iter().map(|b| format!("{b:02x}")).collect();
        println!("json_error\t{hex}\t{offset}\t{label}");
    }
}
