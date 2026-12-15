// Rust string Debug escapes a leading combining mark differently.
fn main() {
    for (key, prefix) in [("FIRST", ""), ("REST", "x")] {
        let mut previous = false;
        print!("const SS_DEBUG_{key}: Slice[u8]=b\"");
        for x in 0..=0x110000u32 {
            let escaped = char::from_u32(x).is_some_and(|c| {
                format!("{:?}", format!("{prefix}{c}")).contains("\\u{")
            });
            if escaped != previous {
                for byte in &x.to_le_bytes()[..3] {
                    print!("\\x{byte:02x}");
                }
                previous = escaped;
            }
        }
        println!("\"");
    }
}
