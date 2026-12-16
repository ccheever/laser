// Print the boundaries of Rust str Debug's Unicode escapes. This is a
// data oracle only. The committed K table is usable without rustc.
fn main() {
    let mut escaped = false;
    print!("\tlet boundaries=b\"");
    for n in 0..=0x10ffffu32 {
        let Some(c) = char::from_u32(n) else { continue };
        let next = format!("{:?}", c.to_string()).starts_with("\"\\u{");
        if next != escaped {
            for b in &n.to_le_bytes()[..3] {
                print!("\\x{b:02x}");
            }
            escaped = next;
        }
    }
    println!("\"");
}
