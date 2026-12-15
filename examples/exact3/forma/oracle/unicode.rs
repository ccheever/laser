fn main() {
    let mut count = 0;
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        count += 1;
        if ch.is_whitespace() { println!("{}", ch as u32); }
    }
    println!("{count}");
}
