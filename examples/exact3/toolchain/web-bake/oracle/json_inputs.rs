// Harvest public Display diagnostics from the same reader as the CLI.
fn main() {
    for (i, s) in [
        b"".as_slice(),
        b"[",
        b"{",
        b"\"a",
        b"{\"rust\":",
        b"{\"a\"x}",
        b"[1x",
        b"{\"a\":1x",
        b"truX",
        b"?",
        b"\"\\a\"",
        b"01",
        b"1e9999",
        b"\"\xff\"",
        b"\"\x01\"",
        b"{x",
        b"\"\\udc00\"",
        b"[1,]",
        b"[]x",
        b"\"\\ud800x\"",
        b"\n\n\t{",
    ]
    .iter()
    .enumerate()
    {
        let e = serde_json::from_reader::<_, serde_json::Value>(*s)
            .unwrap_err()
            .to_string();
        let lit = |data: &[u8]| {
            data.iter()
                .map(|b| format!("\\x{b:02x}"))
                .collect::<String>()
        };
        println!("pub fn test_wb_json_{i}() -> bool:\n\treturn wb_json_case(s: b\"{}\", expected: b\"{}\")",lit(s), lit(e.as_bytes()));
    }
}
