fn main() {
    let mut prior = false;
    let mut count = 0;
    println!("// Boundaries of runs which Rust str Debug writes as Unicode escapes.");
    print!("const GD_ESCAPE: Slice[u8]=b\"");
    for i in 1..=0x10ffff {
        let Some(c) = char::from_u32(i) else { continue };
        let mut buf = [0; 4];
        let s = c.encode_utf8(&mut buf);
        let yes = format!("{s:?}").starts_with("\"\\u{");
        if yes != prior {
            for x in i.to_le_bytes() {
                print!("\\x{x:02x}");
            }
            count += 1;
        }
        prior = yes;
    }
    println!("\"");
    eprintln!("{count}");
}
