// Each transition flips the decision to print a Unicode escape in Rust's
// Debug formatter for a string. Inspect every scalar on the actual toolchain.
fn main() {
    let mut escaped = false;
    let mut count = 0;
    print!("const WEB_DRAW_ESCAPED: Slice[u8]=b\"");
    for ch in char::MIN..=char::MAX {
        let mut buf = [0; 4];
        let rendered = format!("{:?}", ch.encode_utf8(&mut buf));
        let next = rendered.starts_with("\"\\u{");
        if next != escaped {
            for b in (ch as u32).to_le_bytes() {
                print!("\\x{b:02x}");
            }
            escaped = next;
        }
        count += 1;
    }
    println!("\"");
    println!("{count}");
}
