// Reconstruct each character's expected spelling from the active rustc.
// Compare the compiled tables through the same ABI the adapter uses.
include!(env!("WEB_ABI"));
fn main() {
    let mut total = 0;
    let mut dst = [0; 32];
    let mut buf = [0; 4];
    for scalar in (0..=0x10ffff).filter_map(char::from_u32) {
        let cp = u32::from(scalar);
        assert_eq!(
            ffi::base_whitespace(cp).unwrap(),
            scalar.is_whitespace(),
            "{cp:x}"
        );
        assert_eq!(
            ffi::base_control(cp).unwrap(),
            scalar.is_control(),
            "{cp:x}"
        );
        let text = scalar.encode_utf8(&mut buf);
        let len = ffi::gw_part(&mut dst, 0, true, text.as_bytes(), &[]).unwrap();
        assert_eq!(
            &dst[..len as usize],
            format!("{text:?}").as_bytes(),
            "{cp:x}"
        );
        total += 1;
    }
    assert_eq!(total, 0x110000 - 0x800);
    println!("{total} Unicode scalars matched");
}
