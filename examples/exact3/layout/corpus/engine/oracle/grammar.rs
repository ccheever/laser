pub fn lc_grammar() -> [usize; 4] {
    use exact_layout::WhiteSpace::*;
    let parts = [
        "",
        "\r\n",
        "x",
        "\t",
        "\r",
        "\n",
        "\u{000b}",
        "\u{000c}",
        "\u{0085}",
        "\u{2028}",
        "\u{2029}",
        "\u{200e}",
        "\u{200f}",
        "\u{061c}",
        "\u{ad}",
        "\0",
        " ",
        "é",
        "𐐷",
        "\u{10ffff}",
    ];
    let mut random = 882101u64;
    let mut next = || {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        random as usize
    };
    let mut counts = [0usize; 4];
    for i in 0..1_000_000usize {
        let m = [Normal, Nowrap, Pre, PreWrap, PreLine, BreakSpaces][next() % 6];
        let offset = if i % 97 == 0 {
            u32::MAX as usize
        } else {
            next() % 256
        };
        let mut s = Vec::new();
        for _ in 0..(next() % 15) {
            s.extend(parts[next() % parts.len()].as_bytes());
        }
        if i % 7 == 0 {
            s.push((i / 7) as u8);
        }
        if i % 30013 == 0 {
            s.extend(vec![9; 4096]);
        }
        let mut buf = vec![0; s.len() * 3];
        let n =
            crate::lc::lc_lines_legacy_candidates(&s, offset as u64, m as u32, &mut buf).unwrap();
        let p = next() % (s.len() + 2);
        let id = [0x2010, 32, 10, 0xffff_ffff, 120, 0xad, 0x85, 9, 0x200f][next() % 9];
        let base = p / 2;
        let got =
            crate::lc::lc_lines_holds(&s, base as u64, &[id as u64, (p - base) as u64]).unwrap();
        if let Ok(text) = std::str::from_utf8(&s) {
            let a = legacy::candidates(text, offset, m)
                .into_iter()
                .flat_map(|(r, c)| [r.start as u64, r.end as u64, c as u64])
                .collect::<Vec<_>>();
            assert_eq!(n, a.len() as i64 / 3, "{i} {s:?} {m:?}");
            assert_eq!(&buf[..a.len()], a, "{i} {s:?} {m:?}");
            let para = Paragraph {
                text: text.into(),
                ..Default::default()
            };
            assert_eq!(
                para.holds(base, &[(id, p - base)]),
                got,
                "{i} {s:?} {id} {p}"
            );
            counts[0] += 1;
        } else {
            assert_eq!((n, got), (-2, false), "{i} {s:?}");
            counts[1] += 1;
        }
        counts[2 + got as usize] += 1;
    }
    counts
}
