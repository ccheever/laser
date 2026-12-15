// Compare the committed transition table with the pinned toolchain on every scalar.
fn main() {
    let mut escaped = false;
    let mut boundaries = String::new();
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let current = format!("{:?}", c.to_string()).starts_with("\"\\u{");
        if current != escaped {
            for byte in (c as u32).to_le_bytes().iter().take(3) {
                boundaries.push_str(&format!("\\x{byte:02x}"));
            }
            escaped = current;
        }
    }
    println!("const WEB_EVENTS_ESCAPED: Slice[u8]=b\"{boundaries}\"");
}
