// Rebuild the scalar classification from the pinned standard library.
// The adapter has no access to this generator.
fn main() {
    let mut start = None;
    let mut count = 0;
    print!(r#"const OS_ESCAPED: Slice[u8]=b""#);
    for code in 0..=0x110000u32 {
        let quoted = char::from_u32(code).is_some_and(|c| {
            count += 1;
            format!("{:?}", c.to_string()).starts_with("\"\\u{")
        });
        if quoted {
            start.get_or_insert(code);
        } else if let Some(first) = start.take() {
            for b in first
                .to_le_bytes()
                .into_iter()
                .chain((code - 1).to_le_bytes())
            {
                print!("\\x{b:02x}");
            }
        }
    }
    assert_eq!(count, 1_112_064);
    println!("\"");
}
