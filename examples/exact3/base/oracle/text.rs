include!("utf8.rs");
fn main() {
    let check_utf8 = |bytes: &[u8]| {
        let s=[&[0xc3,0xa9][..],bytes].concat();
        let (code,first)=utf8_result(&s);
        assert_eq!(base_validate(&s).unwrap(),code,"{s:?}");
        assert_eq!(base_scalar(&s,2).unwrap(),first,"{s:?}");
    };
    for lead in 0..=255 {
        check_utf8(&[lead]);
        for second in 0..=255 {
            check_utf8(&[lead,second]);
            check_utf8(&[lead,second,0x80,0x80]);
        }
    }
    for s in utf8_edges() {check_utf8(&s);}
    println!("131328 lead and second byte combinations plus {} boundary cases",utf8_edges().len());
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
        for (actual,pred) in [
            (base_alphabetic(x),char::is_alphabetic as fn(char)->bool),
            (base_numeric(x),char::is_numeric),
            (base_alphanumeric(x),char::is_alphanumeric),
            (base_control(x),char::is_control),
            (base_uppercase(x),char::is_uppercase),
            (base_lowercase(x),char::is_lowercase),
        ] {
            assert_eq!(actual.unwrap(),ch.is_some_and(pred),"{x:x}");
        }
        for upper in [false,true] {
            let mut want=[u32::MAX;3];
            let mut actual=want;
            let len = ch.map_or(-2,|c| {
                let seq=if upper { c.to_uppercase().collect::<String>() }
                        else { c.to_lowercase().collect::<String>() };
                for (i,c) in seq.chars().enumerate() { want[i]=c as u32; }
                seq.chars().count() as i64
            });
            assert_eq!(base_char_case(x,upper,&mut actual).unwrap(),len);
            assert_eq!(actual,want);
            if len>0 {
                let mut short=[17;3];
                assert_eq!(base_char_case(x,upper,&mut short[..len as usize-1]).unwrap(),-1);
                assert_eq!(short,[17;3]);
            }
        }
        if end > 0 {
            let mut short = [17; 5];
            assert_eq!(
                base_encode_scalar(x, 1, &mut short[..end as usize - 1]).unwrap(),
                -1
            );
            assert_eq!(short, [17; 5]);
        }
    }
    println!("all Unicode 18 predicates, char mappings, scalar writes and short buffers");
    // Extend the decoder differential through every first byte, damaged
    // prefixes and valid mixed-width scalar sequences.
    let mut corpus=Seed(0x43985213);
    let mut count=0;
    for i in 0..1_000_000 {
        let x=corpus.next();
        let c=char::from_u32((x%0x110000) as u32).unwrap_or('Σ');
        let mut s=format!("A{c}Σ'ß").into_bytes();
        if i%3==0 {s.truncate(1+i%s.len());}
        if i%2==1 && s.len()>1 {s[1]=(i/2) as u8;}
        check_utf8(&s);
        if let Ok(valid)=std::str::from_utf8(&s) {check(valid);}
        else {assert_eq!(base_case(&s,false,&mut [0;32]).unwrap(),-2,"{s:?}");}
        count+=1;
    }
    println!("{count} generated UTF-8 validator, scalar and case traces");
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
