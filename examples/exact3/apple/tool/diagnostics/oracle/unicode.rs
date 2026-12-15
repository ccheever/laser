// Data only. Boundaries toggle the Debug escape property.
// Double quotes, backslashes and ASCII controls have dedicated cases.
fn main() {
    let mut previous = false;
    print!("const AT_DIAGNOSTICS_ESCAPES: Slice[u8]=b\"");
    for i in 0x7f..=0x10ffff {
        let Some(ch) = char::from_u32(i) else {
            continue;
        };
        let escaped = ch.escape_debug().count() > 1;
        if previous != escaped {
            for b in &i.to_le_bytes()[..3] {
                print!("\\x{b:02x}");
            }
            previous = escaped;
        }
    }
    println!("\"");
}
