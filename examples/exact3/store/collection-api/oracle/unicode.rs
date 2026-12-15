// Only the non-ASCII part of the debug string classification lives in ROM.
fn main() {
    let mut previous = false;
    let mut ranges = String::new();
    for c in (128..=0x10ffff).filter_map(char::from_u32) {
        let escaped = c.escape_debug().count() > 1;
        if escaped != previous {
            for b in (c as u32).to_le_bytes() {
                ranges.push_str(&format!("\\x{b:02x}"));
            }
            previous = escaped;
        }
    }
    println!("const CA_UNICODE: Slice[u8]=b\"{ranges}\"");
}
