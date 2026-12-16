use exact_num as pin;
use std::io::Read;

fn replay() {
    let bytes = std::fs::read("cases.bin").unwrap();
    let mut input = bytes.as_slice();
    let mut count = 0;
    while !input.is_empty() {
        let mut h = [0u8; 28];
        input.read_exact(&mut h).unwrap();
        let kind = u32::from_le_bytes(h[..4].try_into().unwrap());
        let param = u32::from_le_bytes(h[4..8].try_into().unwrap());
        let a = u64::from_le_bytes(h[8..16].try_into().unwrap());
        let b = u64::from_le_bytes(h[16..24].try_into().unwrap());
        let len = u32::from_le_bytes(h[24..].try_into().unwrap()) as usize;
        let (text, rest) = input.split_at(len);
        assert!(
            k::num_case(kind, param, a, b, text).unwrap(),
            "vector {count} kind {kind} {a:x} {b:x}"
        );
        if kind == 0 && param != 0 {
            let status = param;
            let s = std::str::from_utf8(text).unwrap();
            let err = pin::parse_f32(s).unwrap_err();
            for (style, expected) in [err.to_string(), format!("{err:?}")]
                .into_iter()
                .enumerate()
            {
                let mut dst = [0; 64];
                let w = k::num_error(&mut dst, status, style as u32, 0, u32::MAX, 0, 32).unwrap();
                assert_eq!(w.status, 0);
                assert_eq!(&dst[..w.end as usize], expected.as_bytes());
            }
        }

        input = rest;
        count += 1;
    }
    println!("{count} K oracle records passed");
}

fn css(s: &str) {
    assert_eq!(
        k::num_is_css_number(s.as_bytes()).unwrap(),
        pin::is_css_number(s),
        "{s:?}"
    );
    for (v, expect) in [
        (
            k::num_css_f64(s.as_bytes()).unwrap(),
            pin::css_f64(s).map(f64::to_bits),
        ),
        (
            k::num_css_f32(s.as_bytes()).unwrap(),
            pin::css_f32(s).map(|x| x.to_bits() as u64),
        ),
        (
            k::num_css_percent(s.as_bytes()).unwrap(),
            pin::css_percent(s).map(f64::to_bits),
        ),
    ] {
        assert_eq!(
            (v.status, v.bits),
            expect.map_or((2, 0), |bits| (0, bits)),
            "{s:?}"
        );
    }
}

mod generated;

fn main() {
    generated::run();
    replay();
    let (mut css_tuples, mut basis_points, mut dates, mut names_checked, mut debug) =
        (0, 0, 0, 0, 0);
    let mut seed = 0x355122817u64;
    let alphabet = b"09.8eE+-x1 ";
    for i in 0..10000 {
        let mut s = String::new();
        for _ in 0..i % 16 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            s.push(alphabet[(seed >> 32) as usize % alphabet.len()] as char);
        }
        for text in [&s, &format!("{s}%")] {
            css(text);
            css_tuples += 1;
        }
        for f in [f32::from_bits(seed as u32), (seed as i32) as f32 / 100.] {
            let p = k::num_roundtrip_basis_points(f.to_bits()).unwrap();
            assert_eq!(p.present.then_some(p.value), pin::roundtrip_basis_points(f));
            basis_points += 1;
        }
    }
    for s in ["", "x"] {
        let err = pin::parse_f64(s).unwrap_err();
        for (style, expected) in [
            (0, format!("{err:>30}")),
            (1, format!("{err:?}")),
            (2, format!("{err:#?}")),
        ] {
            let mut dst = [0; 64];
            let w = k::num_error(
                &mut dst,
                if s.is_empty() { 1 } else { 2 },
                style,
                30,
                u32::MAX,
                1,
                32,
            )
            .unwrap();
            assert_eq!(&dst[..w.end as usize], expected.as_bytes());
        }
    }
    for day in (-800000..=1000).chain([i64::MAX, i64::MIN, i64::MAX - 719468, i64::MAX - 719467]) {
        let got = k::num_civil(day).unwrap();
        assert_eq!((got.year, got.month, got.day), pin::date::civil(day));
        dates += 1;
    }
    let mut buf = [0; 12];
    for (names, writer) in [
        (
            &pin::date::MONTHS[..],
            k::num_month as fn(&mut [u8], u32) -> Result<k::NumWrite, k::LaserError>,
        ),
        (&pin::date::WEEKDAYS[..], k::num_weekday),
    ] {
        for (i, name) in names.iter().enumerate() {
            let w = writer(&mut buf, i as u32).unwrap();
            assert_eq!(&buf[..w.end as usize], name.as_bytes());
            names_checked += 1;
        }
        assert_eq!(writer(&mut buf, names.len() as u32).unwrap().status, 2);
    }
    for v in [1e-4, 1e-5, 0.1, 1e16, 1e30, -0.0, f64::MAX, f64::NAN] {
        let f = v as f32;
        macro_rules! debug {
            ($wrapper:expr) => {
                [format!("{:?}", $wrapper), format!("{:#?}", $wrapper)]
            };
        }
        for (mode, expected) in [
            debug!(pin::Shortest(v)),
            debug!(pin::Shortest32(f)),
            debug!(pin::Exponent(v)),
            debug!(pin::Fixed(v, 7)),
            debug!(pin::ShortestDebug(v)),
        ]
        .into_iter()
        .enumerate()
        {
            for (pretty, s) in expected.into_iter().enumerate() {
                let mut buf = [0; 128];
                let bits = if mode == 1 {
                    f.to_bits() as u64
                } else {
                    v.to_bits()
                };
                let w = k::num_debug(
                    &mut buf,
                    bits,
                    mode as u32,
                    7,
                    4 * pretty as u32,
                    0,
                    u32::MAX,
                    1,
                    32,
                )
                .unwrap();
                assert_eq!(&buf[..w.end as usize], s.as_bytes(), "{s}");
                debug += 1;
            }
        }
    }
    let (template_writes, utf8) = templates(seed);
    println!("native_counts css_tuples={css_tuples} basis_points={basis_points} dates={dates} names={names_checked} debug={debug} template_writes={template_writes} utf8={utf8}");
}

fn templates(mut seed: u64) -> (usize, usize) {
    let (mut writes, mut utf8) = (0, 0);
    let alphabet = ['{', '}', '{', '}', 'x', '💬', 'λ', '\0'];
    for i in 0..5000 {
        let mut t = String::new();
        for _ in 0..i % 37 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            t.push(alphabet[(seed >> 32) as usize % alphabet.len()]);
        }
        let code = char::from_u32((seed % 0x110000) as u32).unwrap_or('é');
        let flag = seed & 1 == 0;
        let integer = seed as i64;
        let n = pin::Shortest(f64::from_bits(seed));
        let single = pin::Shortest32(f32::from_bits(seed as u32));
        let s = "🦀ü";
        let args: [&dyn pin::Piece; 7] = [&s, &code, &flag, &integer, &seed, &n, &single];
        let words = [
            0,
            s.len() as u64,
            1,
            code as u64,
            2,
            flag as u64,
            4,
            seed,
            3,
            seed,
            5,
            seed,
            6,
            seed as u32 as u64,
        ];
        if i % 2 == 0 {
            t.push_str(" {}{}{}{}{}{}{}");
        }
        let expect = pin::fill(&t, &args);
        let mut appended = "α".to_string();
        pin::fill_into(&mut appended, &t, &args);
        assert_eq!(appended, format!("α{expect}"));
        for prefix in ["", "α"] {
            let wanted = format!("{prefix}{expect}");
            let len = wanted.len();
            for cap in [len.saturating_sub(1).max(prefix.len()), len, len + 3] {
                let mut dst = vec![0xaa; cap + 1];
                dst[..prefix.len()].copy_from_slice(prefix.as_bytes());
                let w = if prefix.is_empty() {
                    k::num_fill(&mut dst[..cap], t.as_bytes(), &words, s.as_bytes())
                } else {
                    k::num_fill_into(
                        &mut dst[..cap],
                        prefix.len() as u32,
                        t.as_bytes(),
                        &words,
                        s.as_bytes(),
                    )
                }
                .unwrap();
                assert_eq!(dst[cap], 0xaa);
                assert_eq!(w.needed, len as u64);
                assert_eq!(w.status, (cap < len) as u32);
                let end = if cap < len { prefix.len() } else { len };
                assert_eq!((w.end, w.left), (end as u32, (cap - end) as u32));
                assert_eq!(&dst[..end], &wanted.as_bytes()[..end]);
                assert!(dst[len.min(cap)..].iter().all(|b| *b == 0xaa));
                writes += 1;
            }
        }
    }
    let mut dst = [0u8; 16];
    for (tag, v) in [
        (0, 2),
        (0, 1 << 32),
        (1, 0x110000),
        (2, 2),
        (6, 1 << 32),
        (7, 0),
    ] {
        assert_eq!(k::num_piece(&mut dst, 0, tag, v, &[]).unwrap().status, 2);
    }
    for i in 0..=u16::MAX {
        let bytes = i.to_le_bytes();
        let valid = std::str::from_utf8(&bytes).is_ok();
        assert_eq!(
            k::num_piece(&mut dst, 0, 0, 2, &bytes).unwrap().status == 0,
            valid
        );
        utf8 += 1;
        assert_eq!(
            k::num_fill(&mut dst, &bytes, &[], &[]).unwrap().status == 0,
            valid
        );
        utf8 += 1;
    }
    (writes, utf8)
}
