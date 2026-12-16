// The Debug impl for &str escapes some grapheme extenders even after
// printable scalars. Use the pinned formatter for every scalar value.
fn main() {
    let mut prev = false;
    print!("// Boundaries where Rust string Debug switches Unicode escaping.\nconst AU_ESC: Slice[u8]=b\"");
    for n in 0..=0x10ffff {
        if let Some(c) = char::from_u32(n) {
            let s = c.to_string();
            let escaped = format!("{s:?}").starts_with("\"\\u{");
            if escaped != prev {
                for byte in &n.to_le_bytes()[..3] {
                    print!("\\x{byte:02x}");
                }
                prev = escaped;
            }
        }
    }
    println!("\"");
}
