fn main() {
    let mut bytes = Vec::new();
    let mut escaped = false;
    for c in (0..=0x10FFFF).filter_map(char::from_u32) {
        let needs = c.escape_debug().count() > 1;
        if needs != escaped {
            bytes.extend((c as u32).to_le_bytes());
            escaped = needs;
        }
    }
    print!("const CLI_EMIT_ESCAPES: Slice[u8]=b\"");
    for b in bytes {
        print!("\\x{b:02x}");
    }
    println!("\"");
}
