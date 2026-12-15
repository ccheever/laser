fn main() {
    let mut seed = Seed(602903);
    for c in 0..=256 {
        assert_eq!(
            base_nibble(c).unwrap(),
            char::from_u32(c).unwrap().to_digit(16).unwrap_or(16)
        );
        for upper in [false, true] {
            let digit = char::from_digit(c, 16).unwrap_or('\0');
            assert_eq!(
                base_hex_digit(c, upper).unwrap(),
                if upper {
                    digit.to_ascii_uppercase()
                } else {
                    digit
                } as u8
            );
        }
    }
    for x in 0..=65535 {
        let s = format!("_{x:04X}");
        assert_eq!(base_hex4(s.as_bytes(), 1).unwrap(), x);
    }
    let alphabet=b"0123456789abcdefABCDEF+- xgG?!.:_/\"";
    let mut total=0;
    let mut accepted_plus=0;
    for &a in alphabet { for &b in alphabet { for &c in alphabet { for &d in alphabet {
        let s=[a,b,c,d];
        let want=u32::from_str_radix(std::str::from_utf8(&s).unwrap(),16).unwrap_or(65536);
        let strict=if a==b'+' {65536} else {want};
        assert_eq!(base_hex4(&s,0).unwrap(),want,"{s:?}");
        assert_eq!(base_hex4_strict(&s,0).unwrap(),strict,"{s:?}");
        total+=1;
        accepted_plus+=usize::from(want!=strict);
    }}}}
    println!("{total} four-byte fields, {accepted_plus} valid plus forms");
    for i in 0..4096 {
        let x = seed.next();
        let width = i % 26;
        let at = i % 7;
        let hex = i & 2 != 0;
        let upper = i & 1 != 0;
        let s = if !hex {
            format!("{x:0width$}")
        } else if upper {
            format!("{x:0width$X}")
        } else {
            format!("{x:0width$x}")
        };
        let mut out = [170; 25];
        let mut expected = out;
        let end = at + s.len();
        let want = if end > out.len() {
            -1
        } else {
            expected[at..end].copy_from_slice(s.as_bytes());
            end as i64
        };
        assert_eq!(
            base_padded(x, hex, upper, width as u32, at as u32, &mut out).unwrap(),
            want
        );
        assert_eq!(out, expected);
    }
    println!("257 digit inputs, all 65536 hex quads and 4096 padded writes");
}
