// Emit the transitions of the Debug \u{...} predicate. Dedicated short
// escapes and the surrounding quotes are handled by the K formatter.
fn main() {
    let mut escaped = false;
    print!("const cp_escapes: Slice[u8]=b\"");
    for x in 0..=0x10ffff {
        let Some(c) = char::from_u32(x) else { continue };
        let next = format!("{:?}", c.to_string()).starts_with("\"\\u{");
        if next != escaped {
            for b in x.to_le_bytes() {
                print!("\\x{b:02x}");
            }
            escaped = next;
        }
    }
    println!("\"");
}
