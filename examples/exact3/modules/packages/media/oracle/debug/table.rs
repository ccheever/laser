// Run with the pinned Rust compiler. Use the emitted endpoints in debug.lsrk.
// Adjacent code points with the same escape rule share one interval.
fn main() {
    let mut inside = false;
    for x in 0..=0x110000u32 {
        let escaped = char::from_u32(x).is_some_and(|c| {
            let s = c.to_string();
            format!("{s:?}").starts_with("\"\\u{")
        });
        if escaped != inside {
            for b in &x.to_le_bytes()[..3] {
                print!("\\x{b:02x}");
            }
            inside = escaped;
        }
    }
}
