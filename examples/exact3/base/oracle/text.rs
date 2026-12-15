fn main() {
    let mut g = Seed(0x12345678);
    for i in 0..4096 {
        let a = g.bytes(i % 257);
        let b = if i % 2 == 0 {
            a[..i % (a.len() + 1)].to_vec()
        } else {
            g.bytes(i % 17)
        };
        assert_eq!(base_compare(&a, &b).unwrap(), a.cmp(&b) as i32);
    }
    println!("4096 comparisons");
    for i in 0..4096 {
        let a = g.bytes(i % 127);
        let sep = g.next() as u8;
        let width = i % 7;
        let pat = &a[..width.min(a.len())];
        let start = i % 5;
        let expected = a.get(start..).and_then(|s| {
            if pat.is_empty() {
                Some(0)
            } else {
                s.windows(pat.len()).position(|w| w == pat)
            }
        });
        assert_eq!(
            base_find(&a, pat, start as u32).unwrap(),
            expected.map_or(-1, |j| (start + j) as i64)
        );
        let mut ends = vec![0; a.len() + 1];
        let n = base_split(&a, sep, &mut ends).unwrap() as usize;
        let mut p = 0;
        let fields: Vec<_> = ends[..n]
            .iter()
            .map(|&e| {
                let part = &a[p..e as usize];
                p = e as usize + 1;
                part
            })
            .collect();
        assert_eq!(fields, a.split(|&c| c == sep).collect::<Vec<_>>());
        assert_eq!(base_split(&a, sep, &mut ends[..n - 1]).unwrap(), -1);
        let mut b = a.clone();
        base_ascii(&mut b, i % 2 == 0).unwrap();
        assert_eq!(
            b,
            if i % 2 == 0 {
                a.to_ascii_uppercase()
            } else {
                a.to_ascii_lowercase()
            }
        );
        let status = std::str::from_utf8(&a).map_or_else(
            |e| e.valid_up_to() as u64 | ((e.error_len().unwrap_or(0) as u64) << 32),
            |s| s.len() as u64,
        );
        assert_eq!(base_validate(&a).unwrap(), status);
        if status != a.len() as u64 {
            assert_eq!(base_case(&a, false, &mut b).unwrap(), -2);
        }
    }
    let check = |s: &str| {
        for (i, c) in s.char_indices() {
            assert_eq!(
                base_scalar(s.as_bytes(), i as u32).unwrap(),
                ((i + c.len_utf8()) as u64) << 32 | c as u64
            );
        }
        for (upper, want) in [(true, s.to_uppercase()), (false, s.to_lowercase())] {
            let mut got = vec![0; want.len()];
            assert_eq!(
                base_case(s.as_bytes(), upper, &mut got).unwrap(),
                want.len() as i64
            );
            assert_eq!(got, want.as_bytes());
            if !want.is_empty() {
                got.pop();
                assert_eq!(base_case(s.as_bytes(), upper, &mut got).unwrap(), -1);
            }
        }
    };
    check("AΣ. A'Σ'B Σßİ\0");
    let mut s = String::new();
    for c in char::MIN..=char::MAX {
        s.push(c);
        if s.len() > 2048 {
            check(&s);
            s.clear();
        }
    }
    check(&s);
    println!("4096 byte traces, every Unicode scalar and sigma context");
    for x in 0..=0x110000 {
        let mut expected = [17; 5];
        let mut dst = expected;
        let ch = char::from_u32(x);
        let end = ch.map_or(-2, |c| 1 + c.encode_utf8(&mut expected[1..]).len() as i64);
        assert_eq!(base_encode_scalar(x, 1, &mut dst).unwrap(), end);
        assert_eq!(dst, expected);
        assert_eq!(
            base_whitespace(x).unwrap(),
            ch.is_some_and(char::is_whitespace)
        );
        if end > 0 {
            let mut short = [17; 5];
            assert_eq!(
                base_encode_scalar(x, 1, &mut short[..end as usize - 1]).unwrap(),
                -1
            );
            assert_eq!(short, [17; 5]);
        }
    }
    println!("all scalar writes, short buffers and Unicode whitespace");
    let a = g.bytes(256);
    let mut b = a.clone();
    b[255] ^= 1;
    bench(
        "compare256",
        50000,
        || base_compare(bb(&a), bb(&b)).unwrap(),
        || bb(&a).cmp(bb(&b)) as i32,
    );
}
