// The transition points at which Rust's str Debug changes to or from
// Unicode escapes. Quotes, backslashes and short escapes are handled in K.
use std::fmt::Write;

fn main() {
    let mut previous = false;
    let mut data = String::new();
    for c in char::MIN..=char::MAX {
        let mut bytes = [0; 4];
        let text = c.encode_utf8(&mut bytes);
        let escaped = format!("{text:?}").starts_with("\"\\u{");
        if previous != escaped {
            for b in (c as u32).to_le_bytes() {
                write!(data, "\\x{b:02x}").unwrap();
            }
            previous = escaped;
        }
    }
    println!("const DEL_DEBUG_RANGES: Slice[u8]=b\"{data}\"");
}
