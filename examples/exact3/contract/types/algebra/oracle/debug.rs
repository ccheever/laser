// Regenerate the change points for Rust str's Unicode escape decision.
fn main() {
    let mut last = false;
    for u in 0..=0x10ffff {
        if let Some(c) = char::from_u32(u) {
            let now = format!("{:?}", c.to_string()).starts_with("\"\\u{");
            if now != last {
                print!("{u} ");
                last = now;
            }
        }
    }
}
