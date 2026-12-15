// Range boundaries for characters escaped in Rust string Debug.
fn main() {
    let mut escaped = false;
    for n in 0..=0x10ffff {
        if let Some(ch) = char::from_u32(n) {
            let next = ch != '\'' && ch.escape_debug().count() != 1;
            if next != escaped {
                for b in n.to_le_bytes() { print!("\\x{b:02x}"); }
                escaped = next;
            }
        }
    }
}
