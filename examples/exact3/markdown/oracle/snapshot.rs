mod raw {
    include!(concat!(env!("D"), "/k/md.rs"));
}
fn main() {
    let mut dst = [0; 16];
    let mut buf = [0; 4];
    let (mut tested, mut mismatches) = (0, 0);
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let s = c.encode_utf8(&mut buf);
        assert_eq!(raw::base_validate(s.as_bytes()).unwrap(), s.len() as u64);
        for upper in [false, true] {
            let n = raw::base_case(s.as_bytes(), upper, &mut dst).unwrap();
            let expected = if upper {
                s.to_uppercase()
            } else {
                s.to_lowercase()
            };
            if &dst[..n as usize] != expected.as_bytes() {
                if mismatches < 4 {
                    eprintln!("U+{:04X} upper={upper} expected={expected:?}", c as u32);
                }
                mismatches += 1;
            }
        }
        tested += 1;
    }
    assert_eq!(mismatches, 0);
    println!("matched validation and both case mappings on {tested} scalars");
}
