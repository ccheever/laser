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
