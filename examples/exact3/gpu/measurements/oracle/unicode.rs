// Changes in the pinned standard library's Debug Unicode escape property.
fn main() {
    let mut last = false;
    print!("const GM_ESCAPES: Slice[u8]=b\"");
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let escape = format!("{:?}", c.to_string()).starts_with("\"\\u{");
        if escape != last {
            for b in (c as u32).to_le_bytes() {
                print!("\\x{b:02x}");
            }
            last = escape;
        }
    }
    println!("\"");
}
