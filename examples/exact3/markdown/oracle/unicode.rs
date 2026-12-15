fn main() {
    let mut last = false;
    print!("// Alternating Unicode alphanumeric boundaries from Rust char::is_alphanumeric.\nconst MD_ALPHA: Slice[u8]=b\"");
    for n in 0x80..=0x10ffff {
        let yes = char::from_u32(n).is_some_and(char::is_alphanumeric);
        if yes != last {
            for b in n.to_le_bytes() {
                print!("\\x{b:02x}")
            }
        }
        last = yes;
    }
    println!("\"");
}
