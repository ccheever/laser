// Exercise the actual K range lookup and byte writer, including ASCII exceptions.
fn main() {
    let mut count = 0u32;
    let mut dst = [0u8; 128];
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let mut src = [0u8; 4];
        let name = c.encode_utf8(&mut src);
        let expected = format!("invalid local module {name:?}, expected local/<lowercase-slug>");
        let status = schema_k::ms_slug(name.as_bytes(), &mut dst).unwrap();
        assert_eq!(status, -3 - i64::try_from(expected.len()).unwrap(), "U+{:04X}", c as u32);
        assert_eq!(&dst[..expected.len()], expected.as_bytes(), "U+{:04X}", c as u32);
        count += 1;
    }
    println!("{count}");
}
