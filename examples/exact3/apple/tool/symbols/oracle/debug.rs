// Rust's formatter escapes grapheme extensions differently at string start.
fn main() {
    let mut prev = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let first = format!("{c:?}").contains("\\u{");
        let later = format!("{:?}",format!("a{c}")).contains("\\u{");
        let mask = u8::from(first) | u8::from(later)<<1;
        if mask != prev {
            println!("{} {mask}",c as u32);
            prev=mask;
        }
    }
}
