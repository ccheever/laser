// Confirm every scalar transition in the syntax dependency against this rustc.
fn main() {
    let source = include_str!("../vendor/syntax/debug_ranges.lsrk");
    let bytes = source
        .split_once("=b\"")
        .unwrap()
        .1
        .trim_end()
        .strip_suffix('"')
        .unwrap();
    let mut previous = false;
    let mut expected = String::new();
    for cp in 0u32..=0x10ffff {
        let Some(ch) = char::from_u32(cp) else {
            continue;
        };
        let escaped = format!("{:?}", ch.to_string()).starts_with("\"\\u{");
        if escaped != previous {
            for b in cp.to_le_bytes() {
                expected.push_str(&format!("\\x{b:02x}"));
            }
            previous = escaped;
        }
    }
    assert_eq!(expected, bytes);
}
