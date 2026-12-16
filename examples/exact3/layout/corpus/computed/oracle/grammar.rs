fn caught(f: impl FnOnce() -> String + std::panic::UnwindSafe) -> Result<String, String> {
    std::panic::catch_unwind(f).map_err(|v| {
        v.downcast_ref::<String>()
            .cloned()
            .or_else(|| v.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap()
    })
}
pub fn lc_grammar() -> [usize; 9] {
    use crate::{adapter, lc};
    let parts = [
        "",
        "x",
        " ",
        "(0px)",
        "-.5",
        "1.",
        "0.000005",
        "123.0%",
        "1.0é",
        "12.5fr",
        "13em",
        "e+10",
        "\u{3000}",
        "(,\r\n)",
        "\u{b}",
        "\u{a0}",
        "1.1e-999",
        "-2e999",
        "(minmax(",
        "-0",
        "∞",
        "\0",
        "1..1",
        "5px",
        "normal",
        "dense",
        "none",
        "0.33333333333333333333",
        "1E7",
        "-",
        "\u{200b}",
        "\u{0085}",
    ];
    let tracks = [
        "",
        " ",
        "2px",
        "minmax(2px, 30%)",
        "repeat(2, x)",
        "é",
        "auto",
        "func(()())",
    ];
    let counts = [
        "0",
        "1",
        "2",
        "3",
        "10",
        "+03",
        "-1",
        " 4",
        "02",
        "auto-fill",
        "auto-fit",
        "auto",
        "18446744073709551616",
        "",
        "x",
        "4",
    ];
    let mut random = 0x7db421d9a6ca4a05u64;
    let mut next = || {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        random as usize
    };
    let mut stats = [0; 9];
    let mut values = vec![None; names().len()];
    assert_eq!(adapter::names(), names());
    let silent = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        if !matches!(
            p.payload_as_str(),
            Some("balanced repeat()" | "repeat(count, tracks)")
        ) {
            silent(p);
        }
    }));
    for i in 0..1_000_000usize {
        let mut a = (0..next() % 6)
            .map(|_| parts[next() % 32])
            .collect::<String>();
        let mut b = a.clone();
        match next() % 5 {
            0 => b.push_str(parts[next() % 32]),
            1 => b = b.replace(',', " ").replace('(', "\t"),
            2 => {
                let v = next() as i32;
                a = format!("{v}px");
                b = format!("{}px", v as i64 + (next() % 12000) as i64);
            }
            3 => b = parts[next() % 32].to_owned(),
            _ => (),
        }
        if i % 51011 == 0 {
            a.push_str(&"1".repeat(5000));
        }
        let pa = crate::property::Property::Order(i as i32);
        let pb = crate::property::Property::Order(-(i as i32));
        let entries = [
            (a.as_str(), &pa),
            (b.as_str(), &pb),
            ("Ω", &pa),
            (a.as_str(), &pb),
        ];
        assert_eq!(
            adapter::declarations(&entries),
            crate::observe::original_index(&entries),
            "declarations {i} {a:?} {b:?}"
        );
        let ok = agree(&a, &b);
        assert_eq!(ok, adapter::agree(&a, &b), "agree {i} {a:?} {b:?}");
        assert_eq!(
            ok,
            adapter::agree_parts(&a, &b, 13),
            "paged agree {i} {a:?} {b:?}"
        );
        stats[ok as usize] += 1;
        let j = next() % ROWS.len();
        let expected = if ok {
            String::new()
        } else {
            format!("page box {i} {}: engine {a}, browser {b}", ROWS[j].0)
        };
        assert_eq!(
            adapter::difference("page", i, j, &a, &b),
            expected,
            "disagreement {i} {a:?} {b:?}"
        );
        let mut s = String::new();
        for _ in 0..next() % 4 {
            s += parts[next() % 32];
            s += &format!("repeat({}, {})", counts[next() % 16], tracks[next() % 8]);
        }
        if i % 27013 == 0 {
            s = format!("repeat(2, {}x{})", "(".repeat(4096), ")".repeat(4096))
        }
        match next() % 17 {
            0 => s.push_str("repeat("),
            1 => s.push_str("repeat(2)"),
            2 => s.push_str("repeat(2, x"),
            _ => (),
        }
        let expected = caught(|| expand_repeats(&s));
        let actual = caught(|| adapter::expand(&s));
        assert_eq!(actual, expected, "expand {i} {s:?}");
        let windowed = caught(|| adapter::expand_parts(&s, 11));
        assert_eq!(windowed, expected, "paged expand {i} {s:?}");
        stats[2 + expected.is_ok() as usize] += 1;
        let j = if i % 3 == 0 {
            49 + i % 2
        } else {
            next() % ROWS.len()
        };
        values[j] = match i % 11 {
            0 => None,
            1 => Some("normal".into()),
            2 => Some("dense".into()),
            _ => Some(s.clone()),
        };
        for k in 72..76 {
            values[k] = [None, Some("none".into()), Some("solid".into())][next() % 3].clone();
        }
        let original = caught(|| browser(&values)[j].clone());
        let observed = caught(|| adapter::browser_value(&values, j));
        let batch = caught(|| adapter::browser(&values)[j].clone());
        assert_eq!(batch, original, "batch {i} row {j} {values:?}");
        assert_eq!(observed, original, "browser {i} row {j} {values:?}");
        stats[4 + original.is_ok() as usize] += 1;
        values[j] = None;
        let raw = next() as i32;
        assert_eq!(
            adapter::measurement(raw as u32, false),
            border(LayoutUnit::from_raw(raw)),
            "border {i} {raw}"
        );
        let f = f32::from_bits(next() as u32);
        assert_eq!(
            adapter::measurement(f.to_bits(), true),
            length(LengthValue::Percent(f)),
            "percent {i} {f:?}"
        );
        stats[6] += 1;
        let mut bytes = s.as_bytes().to_vec();
        bytes.push(i as u8);
        if std::str::from_utf8(&bytes).is_err() {
            assert!(
                !lc::lc_computed_agree(&bytes, &bytes).unwrap(),
                "invalid {i} {bytes:?}"
            );
            assert_eq!(
                lc::lc_computed_expand_repeats(&bytes, &mut []).unwrap(),
                -5,
                "invalid {i} {bytes:?}"
            );
            stats[7] += 1;
        } else {
            stats[8] += 1;
        }
    }
    stats
}

pub fn lc_style_numbers() -> [usize; 4] {
    let mut random = 0x5ded38a90dbb903fu64;
    let mut next = || {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        random
    };
    let mut stats = [0; 4];
    let mut b = BoxStyle::default();
    let mut t = TextStyle::default();
    let mut dst = [0; 256];
    for _ in 0..1_000_000 {
        let w = f32::from_bits(next() as u32);
        let h = f32::from_bits(next() as u32);
        t.font.size = h;
        t.properties_mut().line_height_number = Some(w);
        t.line_height = Some(LayoutUnit::from_raw(-18));
        let expected = ROWS[60].1(&b, &t);
        let field = [1, (-18i32) as u32, 1, w.to_bits(), h.to_bits()];
        let n = crate::lc::lc_computed_field(60, &field, &[], &mut [], &mut dst).unwrap();
        assert_eq!(
            expected.as_bytes(),
            &dst[..usize::try_from(n).unwrap()],
            "line height {w:?} at {h:?}"
        );
        let r = AspectRatio::new(w, h);
        let debug = format!("{r:?}");
        b.aspect_ratio = Some(r);
        let original = caught(|| ROWS[48].1(&b, &t));
        let n = crate::lc::lc_computed_field(48, &[], debug.as_bytes(), &mut [], &mut dst).unwrap();
        let actual = match n {
            -8 => Err("index out of bounds: the len is 0 but the index is 0".to_owned()),
            -9 => Err("index out of bounds: the len is 1 but the index is 1".to_owned()),
            _ => Ok(std::str::from_utf8(&dst[..usize::try_from(n).unwrap()])
                .unwrap()
                .to_owned()),
        };
        assert_eq!(original, actual, "{debug}");
        stats[original.is_ok() as usize] += 1;
    }
    for i in 0..20_000 {
        let coeff = if i < 10000 {
            next() as i32 as i64
        } else {
            next() as i64
        };
        let s = format!("{}e{}", coeff, (next() % 45) as i32 - 20);
        let p = s.parse::<AuthoredPercentage>().unwrap();
        let [lo, hi, e] = parts(p);
        let original = caught(|| decimal(p)).ok();
        let n = crate::lc::lc_computed_decimal(lo, hi, e as i32, &mut dst).unwrap();
        let actual = if n == -7 {
            None
        } else {
            Some(
                std::str::from_utf8(&dst[..usize::try_from(n).unwrap()])
                    .unwrap()
                    .to_owned(),
            )
        };
        assert_eq!(original, actual, "{s} {p:?}");
        stats[2 + original.is_some() as usize] += 1;
    }
    stats
}

// Compare more than 2^32 output bytes with Rust using one repeated period.
// The reference is two complete tracks. Only the final track has no space.
pub fn stream_size() -> u64 {
    let tracks = "x".repeat(65535);
    let reference = expand_repeats(&format!("repeat(2, {tracks})"));
    let period = &reference.as_bytes()[..tracks.len() + 1];
    let last = &reference.as_bytes()[period.len()..];
    let count = 65538;
    let input = format!("repeat({count}, {tracks})");
    let mut dst = vec![0; period.len()];
    let mut state = [0; 9];
    let mut total = 0u64;
    for i in 0..count {
        let start = state[0] as usize;
        let size = crate::lc::lc_computed_expand_part(
            input.len() as u64,
            &input.as_bytes()[start..],
            &mut state,
            &mut dst,
        )
        .unwrap();
        let data = &dst[..usize::try_from(size).unwrap()];
        assert!(
            data == if i + 1 == count { last } else { period },
            "repeat period {i}"
        );
        total += data.len() as u64;
    }
    assert!(total > u32::MAX as u64 && state[1] == 3);
    total
}
