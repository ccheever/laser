// The Rust lexer consumes &str. Test the byte boundary before constructing it.
fn main() {
    let mut tokens = [0; 11];
    tokens[0] = 9;
    let mut rows = [0; 12];
    let mut dst = [];
    let mut refused = 0;
    let mut n = 0;
    for i in 0..1_000_000u32 {
        let [a, b, c, _] = i.to_le_bytes();
        let data = [
            a,
            b,
            c,
            0xc2 + (c % 50),
            0x80 + (b % 64),
            0x80 + (a % 64),
            0x80 + (c % 64),
        ];
        let s = match i % 5 {
            0 => &data[..1],
            1 => &data[..2],
            2 => &data[..3],
            3 => &data[3..],
            _ => &data[..],
        };
        let invalid = std::str::from_utf8(s).is_err();
        let r = syntax_ffi::cs_decl_parse(300, &tokens, s, &[], &mut rows, &mut dst).unwrap();
        assert_eq!((r.status, r.value), (u32::from(invalid), 0), "{s:?}");
        let q = syntax_ffi::cs_decl_query(&tokens, s, &[], 0, 0, 0, false, false, false).unwrap();
        let expected = if invalid { u32::MAX } else { 0 };
        assert_eq!((q.status, q.value), (expected, expected), "{s:?}");
        assert_eq!(
            syntax_ffi::cs_decl_clause(&tokens, s, b"queue", false).unwrap(),
            expected,
            "{s:?}"
        );
        assert_eq!(
            syntax_ffi::cs_decl_clause(&tokens, b"queue", s, false).unwrap(),
            expected,
            "{s:?}"
        );
        refused += usize::from(invalid);
        n += 1;
    }
    println!("Byte inputs {n} invalid {refused}");
}
