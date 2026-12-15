mod k {
    include!(concat!(env!("S"), "/abi/rigid.rs"));
}
fn main() {
    // Exercise the public radix ABI in the same library as the digest.
    for field in ["+123", "0123", "+12g", "++12", "ffff"] {
        let expected = u32::from_str_radix(field, 16).unwrap_or(65536);
        assert_eq!(k::base_hex4(field.as_bytes(), 0).unwrap(), expected, "{field}");
    }
    let mut text = [0u8; 19];
    assert_eq!(k::rg_digest_line(&mut text[..18]).unwrap(), 0);
    let size = k::rg_digest_line(&mut text).unwrap();
    print!("{}", std::str::from_utf8(&text[..size as usize]).unwrap());
}
