fn main() {
    let mut escaping = false;
    for x in 128..=0x110000 {
        let next = char::from_u32(x).is_some_and(|c| c.escape_debug().count() > 1);
        if next != escaping {
            for b in &x.to_le_bytes()[..3] {
                print!("\\x{b:02x}");
            }
            escaping = next;
        }
    }
}
