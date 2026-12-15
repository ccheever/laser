fn main() {
    let mut before = false;
    for n in 0x7f..=0x10ffff {
        let Some(c) = char::from_u32(n) else { continue };
        let now = format!("{:?}", c.to_string()).starts_with("\"\\u{");
        if now != before {
            for b in n.to_le_bytes() {
                print!("\\x{b:02x}");
            }
            before = now;
        }
    }
}
