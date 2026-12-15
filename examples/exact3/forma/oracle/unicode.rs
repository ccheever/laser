fn main() {
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        if ch.is_whitespace() { println!("{}", ch as u32); }
    }
}
