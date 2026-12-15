fn main() {
    let mut bytes = Vec::new();
    let mut start = None;
    for i in 0..=0x110000 {
        let escape = char::from_u32(i).is_some_and(|c| format!("{c:?}").starts_with("'\\u{"));
        if escape {
            start.get_or_insert(i);
        } else if let Some(lo) = start.take() {
            bytes.extend(lo.to_le_bytes());
            bytes.extend(i.to_le_bytes());
        }
    }
    print!("const AT_HAPTICS_ESCAPES: Slice[u8]=b\"");
    for x in bytes {
        print!("\\x{x:02x}");
    }
    println!("\"");
}
