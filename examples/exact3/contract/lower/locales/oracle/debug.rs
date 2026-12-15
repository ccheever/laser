// Extract just the Unicode property used for Rust string Debug escapes.
fn main() {
    let mut previous = false;
    let mut scalars = 0u32;
    print!("const CL_LOCALES_ESCAPE: Slice[u8]=b\"");
    for i in 0..=0x10ffff {
        let Some(c) = char::from_u32(i) else { continue };
        scalars += 1;
        let escape = format!("{:?}", c.to_string()).starts_with("\"\\u{");
        if escape != previous {
            for b in i.to_le_bytes() {
                print!("\\x{b:02x}");
            }
            previous = escape;
        }
    }
    println!("\"");
    println!("{scalars}");
}
