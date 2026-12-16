// Composed inputs independent of the harvested Rust tests.
use super::{css, pin};
use pin::Piece;

fn number(s: &str) {
    let empty = pin::parse_f64("").unwrap_err();
    let error = |e| if e == empty { (1, 0) } else { (2, 0) };
    for (single, (got, expected)) in [
        (
            k::num_parse_f64(s.as_bytes()),
            pin::parse_f64(s).map_or_else(error, |f| (0, f.to_bits())),
        ),
        (
            k::num_parse_f32(s.as_bytes()),
            pin::parse_f32(s).map_or_else(error, |f| (0, u64::from(f.to_bits()))),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let got = got.unwrap_or_else(|e| panic!("{s:?}: {e:?}"));
        assert_eq!(got.status, expected.0, "{s:?}");
        let nan = |bits: u64| {
            if single == 1 {
                bits <= u32::MAX as u64 && f32::from_bits(bits as u32).is_nan()
            } else {
                f64::from_bits(bits).is_nan()
            }
        };
        assert!(
            got.bits == expected.1 || (nan(got.bits) && nan(expected.1)),
            "{s:?}: {got:?} vs {expected:?}"
        );
    }
    css(s);
}

fn template(t: &str, n: u64, count: usize) {
    let flag = n & 1 == 0;
    let x = n as i64;
    let args: [&dyn Piece; 4] = [&n, &t, &flag, &x];
    let args = &args[..count];
    let words = [3, n, 0, t.len() as u64, 2, flag as u64, 4, n];
    let words = &words[..2 * count];
    let expected = pin::fill(t, args);
    let mut appended = "é".to_owned();
    pin::fill_into(&mut appended, t, args);

    let mut buf = [0u8; 512];
    let bytes = t.as_bytes();
    let piece = k::num_piece(&mut buf, 0, 0, t.len() as u64, bytes).unwrap();
    let mut string = String::new();
    t.push_to(&mut string);
    assert_eq!(piece.status, 0, "{t:?}");
    assert_eq!(&buf[..piece.end as usize], string.as_bytes(), "{t:?}");
    let w = k::num_fill(&mut buf, bytes, words, bytes).unwrap();
    assert_eq!(w.status, 0, "{t:?}");
    assert_eq!(
        &buf[..w.end as usize],
        expected.as_bytes(),
        "{t:?} {n} {count}"
    );
    buf[..2].copy_from_slice("é".as_bytes());
    let w = k::num_fill_into(&mut buf, 2, bytes, words, bytes).unwrap();
    assert_eq!(w.status, 0, "{t:?}");
    assert_eq!(
        &buf[..w.end as usize],
        appended.as_bytes(),
        "{t:?} {n} {count}"
    );

    let mut output = String::new();
    let mut rows = [k::NumAction::default(); 64];
    let plan = k::num_plan(bytes, count as u32, &mut rows).unwrap();
    assert_eq!(plan.status, 0, "{t:?}");
    for row in &rows[..plan.end as usize] {
        output.push_str(&t[row.start as usize..row.end as usize]);
        if row.slot != u32::MAX {
            args[row.slot as usize].push_to(&mut output);
        }
    }
    assert_eq!(output, expected, "{t:?} {n} {count}");
    assert_eq!(output.capacity(), expected.capacity(), "{t:?} {n} {count}");
    output.clear();
    let mut cursor = 0;
    let mut pending = args.iter();
    loop {
        let part = k::num_segment(&mut buf, bytes, cursor).unwrap();
        assert_eq!(part.status, 0, "{t:?}");
        output.push_str(std::str::from_utf8(&buf[..part.pos as usize]).unwrap());
        if !part.hole {
            break;
        }
        assert!(part.next > cursor, "{t:?}");
        cursor = part.next;
        if let Some(piece) = pending.next() {
            piece.push_to(&mut output);
        }
    }
    assert_eq!(output, expected, "{t:?} {n} {count}");
}

fn malformed(bytes: &[u8]) {
    assert!(std::str::from_utf8(bytes).is_err());
    let mut rows = [k::NumAction::default(); 2];
    let mut buf = [0; 16];
    assert!(!k::num_is_css_number(bytes).unwrap(), "{bytes:?}");
    for status in [
        k::num_plan(bytes, 0, &mut rows).unwrap().status,
        k::num_segment(&mut buf, bytes, 0).unwrap().status,
        k::num_piece(&mut buf, 0, 0, bytes.len() as u64, bytes)
            .unwrap()
            .status,
        k::num_fill(&mut buf, bytes, &[], &[]).unwrap().status,
        k::num_fill_into(&mut buf, 0, bytes, &[], &[])
            .unwrap()
            .status,
        k::num_parse_f32(bytes).unwrap().status,
        k::num_parse_f64(bytes).unwrap().status,
        k::num_css_f32(bytes).unwrap().status,
        k::num_css_f64(bytes).unwrap().status,
        k::num_css_percent(bytes).unwrap().status,
    ] {
        assert_eq!(status, 2, "{bytes:?}");
    }
}

fn float_pieces() -> usize {
    let mut cases = 0;
    for (d, f) in [
        (-0.0, -0.0),
        (f64::INFINITY, f32::INFINITY),
        (f64::NEG_INFINITY, f32::NEG_INFINITY),
        (f64::NAN, f32::NAN),
        (f64::from_bits(1), f32::from_bits(1)),
    ] {
        let args: [&dyn Piece; 2] = [&pin::Shortest(d), &pin::Shortest32(f)];
        let words = [5, d.to_bits(), 6, f.to_bits() as u64];
        let mut buf = [0; 512];
        for prefix in ["", "π"] {
            let mut expected = prefix.to_owned();
            pin::fill_into(&mut expected, "{}:{}", &args);
            buf[..prefix.len()].copy_from_slice(prefix.as_bytes());
            let w = if prefix.is_empty() {
                k::num_fill(&mut buf, b"{}:{}", &words, &[])
            } else {
                k::num_fill_into(&mut buf, prefix.len() as u32, b"{}:{}", &words, &[])
            }
            .unwrap();
            assert_eq!(w.status, 0, "{words:?}");
            assert_eq!(&buf[..w.end as usize], expected.as_bytes(), "{words:?}");
            cases += 1;
        }
    }
    cases
}

pub fn run() {
    let mut seed = 0x94ab15dc73u64;
    let mut draw = |limit: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 24) as usize % limit
    };
    let mut s = String::new();
    let mut t = String::new();
    let (mut decimals, mut templates, mut invalid, mut tags) = (0, 0, 0, 0);
    for i in 0..1_000_000 {
        s.clear();
        s.push_str(["", "", "-", "+", "++"][draw(5)]);
        let n = match i % 1024 {
            0 => 799,
            1 => 800,
            2 => 801,
            _ => draw(23),
        };
        let point = draw(n + 5);
        for j in 0..=n {
            if j == point {
                s.push('.');
            }
            if j < n {
                s.push((b'0' + draw(10) as u8) as char);
            }
        }
        if draw(3) == 0 {
            s.push_str(["e", "E+", "e-", "e++", "E"][draw(5)]);
            if draw(10) != 0 {
                s.push_str(&draw(400).to_string());
            }
        }
        if i % 32 == 0 {
            s.clear();
            s.push_str(
                [
                    "",
                    "-NaN",
                    "+inF",
                    "Infinity",
                    "1e9999999999",
                    "-0",
                    "5e-324",
                    "1e-45",
                ][draw(8)],
            );
        }
        if draw(5) == 0 {
            s.push_str(["\0", "\n", "\r", " ", "é", ".", "%", "e"][draw(8)]);
        }
        number(&s);
        s.push('%');
        number(&s);
        decimals += 2;
        t.clear();
        let tokens = [
            "{", "}", "{}", "{{", "}}", "\n", "\0", "é", "🚀", "\r", "{}{}", "a",
        ];
        for _ in 0..draw(22) {
            t.push_str(tokens[draw(tokens.len())]);
        }
        if i % 32 != 0 {
            t.push_str(&draw(1_000_000_000).to_string());
        }
        template(&t, draw(usize::MAX) as u64, draw(5));
        templates += 1;
        if i % 8 == 0 {
            // No hole before the invalid sequence, so even a single segment
            // must reject it. The suffix cannot repair a truncated code point.
            let mut bytes = draw(1_000_000_000).to_string().into_bytes();
            let invalid_sequences: &[&[u8]] = &[
                &[0xff],
                &[0x80],
                &[0xc0, 0xaf],
                &[0xc2],
                &[0xe2, 0x82],
                &[0xed, 0xa0, 0x80],
                &[0xf4, 0x90, 0x80, 0x80],
                &[0xf0, 0x80],
            ];
            bytes.extend_from_slice(invalid_sequences[draw(invalid_sequences.len())]);
            bytes.push(b'%');
            malformed(&bytes);
            invalid += 1;
        }
    }
    for tag in 0..=255 {
        let mut buf = [0; 64];
        let got = k::num_piece(&mut buf, 0, tag, 0, &[]).unwrap();
        assert_eq!(got.status, if tag < 7 { 0 } else { 2 }, "tag {tag}");
        tags += 1;
    }
    let debug_fields = debug_fields();
    let float_writes = float_pieces();
    println!("generated debug_fields={debug_fields} float_writes={float_writes} decimals={decimals} templates={templates} malformed={invalid} tags={tags}");
}

// Compare the actual field flags and both halves of the width/precision
// boundary, including the shortest-to-fixed change at explicit precision 0.
pub fn debug_fields() -> usize {
    let mut n = 0;
    let mut state = 0xc802a5fe4017f5u64;
    for i in 0..1024 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let (d, f) = match i {
            0 => (-0.0, -0.0),
            1 => (f64::INFINITY, f32::INFINITY),
            2 => (f64::NEG_INFINITY, f32::NEG_INFINITY),
            3 => (f64::NAN, f32::NAN),
            4 => (f64::from_bits(1), f32::from_bits(1)),
            5 => (f64::MAX, f32::MAX),
            _ => (f64::from_bits(state), f32::from_bits(state as u32)),
        };
        let w = (state % 35) as usize;
        let p = [0, 1, 2, 3, 17, 32, 1073, 1074, 1075, 1100][i % 10];
        let count = state as usize;
        let wide = d.to_bits();
        let narrow = f.to_bits() as u64;
        let mut buf = [0; 2048];
        for (mode, bits, flags, width, prec, align, fill, want) in [
            (
                0,
                wide,
                1,
                w,
                p as u32,
                2,
                '🎯',
                format!("{:🎯^+w$.p$?}", pin::Shortest(d)),
            ),
            (
                1,
                narrow,
                9,
                w,
                p as u32,
                1,
                ' ',
                format!("{:+0w$.p$?}", pin::Shortest32(f)),
            ),
            (
                2,
                wide,
                4,
                w,
                p as u32,
                0,
                'λ',
                format!("{:λ<#w$.p$?}", pin::Exponent(d)),
            ),
            (
                3,
                wide,
                45,
                w,
                u32::MAX,
                1,
                ' ',
                format!("{:+#0w$X?}", pin::Fixed(d, count)),
            ),
            (
                3,
                wide,
                16,
                w,
                p as u32,
                2,
                '-',
                format!("{:-^w$.p$x?}", pin::Fixed(d, count)),
            ),
            (
                4,
                wide,
                1,
                w,
                p as u32,
                1,
                ' ',
                format!("{:+w$.p$?}", pin::ShortestDebug(d)),
            ),
        ] {
            let got = k::num_debug(
                &mut buf,
                bits,
                mode,
                count as u64,
                flags,
                width as u32,
                prec,
                align,
                fill as u32,
            )
            .unwrap();
            assert_eq!(got.status, 0, "{mode} {bits:x} {flags} {width} {prec}");
            assert_eq!(
                std::str::from_utf8(&buf[..got.end as usize]).unwrap(),
                want,
                "{mode} {bits:x} {flags} {width} {prec}"
            );
            n += 1;
        }
    }
    n
}
