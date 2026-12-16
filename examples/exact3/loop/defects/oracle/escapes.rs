// Derive changes of the Debug string escaping predicate at this rustc pin.
fn main() {
    let mut spaces = vec![0u8; 0x110000];
    let mut previous = false;
    let mut bytes = Vec::new();
    let mut scratch = [0; 4];
    for x in 0u32..=0x10ffff {
        let Some(c) = char::from_u32(x) else { continue };
        spaces[x as usize] = c.is_whitespace() as u8;
        let s = c.encode_utf8(&mut scratch);
        let debug = format!("{s:?}");
        let escaped = debug[1..].starts_with("\\u{");
        if escaped {
            assert_eq!(debug, format!("\"\\u{{{x:x}}}\""));
        } else if !matches!(c, '\0' | '\n' | '\t' | '\r' | '\\' | '"') {
            assert_eq!(debug, format!("\"{s}\""));
        }
        if escaped != previous {
            bytes.extend_from_slice(&x.to_le_bytes());
            previous = escaped;
        }
    }
    if let Some(path) = std::env::args_os().nth(1) {
        std::fs::write(path, spaces).unwrap();
    }
    print!("// Built with oracle/escapes.rs at the pinned Rust version.\nconst LO_DEFECTS_ESCAPES: Slice[u8]=b\"");
    for b in bytes {
        print!("\\x{b:02x}");
    }
    println!("\"");
}
