// Run with pinned rustc. Compress transitions, including unassigned scalars.
fn main() {
    let mut last = false;
    print!("const WIRE_DEBUG: Slice[u8]=b\"");
    for x in 0..=0x10ffff {
        if let Some(c) = char::from_u32(x) {
            let escaped = format!("{:?}", c.to_string()).starts_with("\"\\u{");
            if escaped != last {
                for b in &x.to_le_bytes()[..3] {
                    print!("\\x{b:02x}");
                }
                last = escaped;
            }
        }
    }
    println!("\"");
}
