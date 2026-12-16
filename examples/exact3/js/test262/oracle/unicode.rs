// Rust's Debug on a string uses a distinct escape policy for combining marks.
fn main() {
    let mut active = false;
    print!("const T262_ESC: Slice[u8]=b\"");
    for x in 0..=0x110000 {
        let escape =
            char::from_u32(x).is_some_and(|c| format!("{:?}", c.to_string()).starts_with("\"\\u{"));
        if active != escape {
            for b in &x.to_le_bytes()[..3] {
                print!("\\x{b:02x}");
            }
            active = escape;
        }
    }
    println!("\"");
}
