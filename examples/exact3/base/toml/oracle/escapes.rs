// Transition points for the string Debug formatter used in serde's errors.
fn main() {
    let mut previous = false;
    for code in 0..=0x10ffff {
        if let Some(c) = char::from_u32(code) {
            let escaped = format!("{:?}", c.to_string()).starts_with("\"\\u{");
            if escaped != previous {
                for byte in code.to_le_bytes() {
                    print!("\\x{byte:02x}");
                }
                previous = escaped;
            }
        }
    }
}
