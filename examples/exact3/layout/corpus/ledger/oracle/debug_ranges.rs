// Regenerate the debug-class transitions with the pinned Rust compiler.
// A one-scalar string uses the same escape rules as a longer string.
fn main() {
    let mut previous = false;
    print!(r#"const LC_LEDGER_QUOTED: Slice[u8]=b""#);
    for c in (128..=0x10ffff).filter_map(char::from_u32) {
        let quoted = format!("{:?}", c.to_string()).starts_with("\"\\u{");
        if quoted != previous {
            for b in &(c as u32).to_le_bytes()[..3] {
                print!("\\x{b:02x}");
            }
            previous = quoted;
        }
    }
    println!("\"");
}
