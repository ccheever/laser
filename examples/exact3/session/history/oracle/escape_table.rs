// Generated from Rust's own quoted str formatting on the pinned compiler.
use std::fmt::Write;
fn main() {
    let mut table = String::new();
    let mut previous = false;
    for scalar in 0..=0x10ffff {
        let Some(ch) = char::from_u32(scalar) else {
            continue;
        };
        let escaped = format!("{:?}", ch.to_string()).starts_with("\"\\u{");
        if escaped != previous {
            for byte in scalar.to_le_bytes() {
                write!(table, "\\x{byte:02x}").unwrap();
            }
            previous = escaped;
        }
    }
    println!("// Unicode escape transitions from oracle/escape_table.rs");
    println!("const SES_HISTORY_ESCAPES: Slice[u8]=b\"{table}\"");
}
