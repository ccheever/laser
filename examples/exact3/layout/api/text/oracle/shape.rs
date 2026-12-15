use exact_layout::*;

fn emit(v: &[u32], text: &[u8], result: &[u32]) {
    println!("[{:?},{:?},{:?}]", v, text, result);
}
fn key(i: &ShapeInput) -> Vec<u32> {
    vec![
        u32::try_from(i.target.start).expect("index exceeds K range"),
        u32::try_from(i.target.end).expect("index exceeds K range"),
        u32::try_from(i.context.start).expect("index exceeds K range"),
        u32::try_from(i.context.end).expect("index exceeds K range"),
        i.font.0,
        i.font.size().to_bits(),
        i.features.0,
        i.level.0.into(),
        i.script.0,
        i.lang.0,
        i.metric_revision as _,
        (i.metric_revision >> 32) as _,
    ]
}
fn glyph(g: &Glyph) -> [u32; 5] {
    [
        g.id,
        g.advance.to_bits(),
        g.x_offset.to_bits(),
        g.y_offset.to_bits(),
        g.cluster,
    ]
}
fn halves(n: u64) -> [u32; 2] {
    [n as _, (n >> 32) as _]
}

pub fn cases() {
    for x in [
        0,
        1,
        7,
        8,
        65535,
        0xfffbffff,
        0xfffc0000,
        0xfffdffff,
        0xfffe0000,
        0xfffffeff,
        0xffffff00,
        u32::MAX,
    ] {
        for italic in [false, true] {
            let f = FontId(x);
            let a = f.generic_spec();
            let b = f.custom_stack_spec();
            emit(
                &[1, x, italic as _],
                &[],
                &[
                    f.0,
                    f.size().to_bits(),
                    FontId::generic(x as _, italic).0,
                    FontId::custom_stack(x as _, italic).0,
                    a.is_some() as _,
                    a.unwrap_or_default().0.into(),
                    a.unwrap_or_default().1 as _,
                    b.is_some() as _,
                    b.unwrap_or_default().0.into(),
                    b.unwrap_or_default().1 as _,
                ],
            );
        }
    }
    for text in ["", "a", "a\0\n", "aé€🦀Z", "אב", "中文", "🎯\u{10ffff}"] {
        let p = ShapeParagraph::from(text);
        let h = halves(p.hash());
        emit(&[2], text.as_bytes(), &[1, h[0], h[1]]);
        for em in [0., -0., 16., 12.31, -7.5] {
            let mut s = DeterministicShaper { em };
            let m = s.metrics(FontId(9));
            let c = s.capabilities();
            emit(
                &[3, em.to_bits(), 9],
                &[],
                &[
                    m.ascent.to_bits(),
                    m.descent.to_bits(),
                    m.line_gap.to_bits(),
                    m.x_height.to_bits(),
                    m.alphabetic_baseline.to_bits(),
                    m.ideographic_baseline.to_bits(),
                    m.hanging_baseline.to_bits(),
                    c.range_in_context as _,
                    c.unsafe_to_break as _,
                    c.unsafe_to_concat as _,
                    s.fallback_is_edit_local() as _,
                    s.word_boundaries(text, Lang(1)).is_some() as _,
                    DeterministicShaper::default().em.to_bits(),
                ],
            );
            let style = FontStyle {
                font: FontId(83),
                size: em,
                ..Default::default()
            };
            let start = text.chars().next().map_or(0, char::len_utf8);
            let f = s.fallback_window(text, start..text.len(), &style, Lang(0));
            let mut expected = vec![u32::try_from(f.len()).expect("index exceeds K range")];
            for (r, face) in f {
                expected.extend([
                    u32::try_from(r.start).expect("index exceeds K range"),
                    u32::try_from(r.end).expect("index exceeds K range"),
                    face.0,
                    face.size().to_bits(),
                ])
            }
            emit(
                &[
                    4,
                    83,
                    em.to_bits(),
                    u32::try_from(start).expect("index exceeds K range"),
                    u32::try_from(text.len()).expect("index exceeds K range"),
                ],
                text.as_bytes(),
                &expected,
            );
        }
    }
    for bad in [
        &[0xc0, 0x80][..],
        &[0xed, 0xa0, 0x80],
        &[0xf4, 0x90, 0x80, 0x80],
        &[0xe0],
        &[0x80],
    ] {
        assert!(std::str::from_utf8(bad).is_err());
        emit(&[2], bad, &[0, 0, 0]);
    }
    let text = "aé€🦀Z";
    let p = ShapeParagraph::from(text);
    let mut s = DeterministicShaper { em: 11.5 };
    let base = ShapeInput {
        paragraph: p.clone(),
        target: 1..10,
        context: 0..11,
        font: FontId(2),
        features: FeatureSetId(7),
        level: BidiLevel(0),
        script: Script(3),
        lang: Lang(4),
        metric_revision: 8,
    };
    for k in 0..15 {
        let mut b = base.clone();
        match k {
            0 => b.target.start += 1,
            1 => b.target.end -= 1,
            2 => b.context.start += 1,
            3 => b.context.end -= 1,
            4 => b.font = FontId(0),
            5 => b.font = b.font.at_size(18.),
            6 => b.features.0 += 1,
            7 => b.level.0 = 1,
            8 => b.script.0 -= 1,
            9 => b.lang.0 = 0,
            10 => b.metric_revision = 1 << 48,
            11 => b.paragraph = ShapeParagraph::from("other"),
            12 => b.paragraph = ShapeParagraph::from(text),
            13 => b.paragraph = ShapeParagraph::from(""),
            _ => (),
        }
        let mut v = vec![9];
        v.extend(key(&base));
        v.extend(key(&b));
        v.push(u32::try_from(text.len()).expect("index exceeds K range"));
        v.extend(halves(p.hash()));
        v.extend(halves(b.paragraph.hash()));
        emit(
            &v,
            format!("{text}{}", b.paragraph.as_str()).as_bytes(),
            &[base.cmp(&b) as i32 as u32],
        );
    }
    for level in [0, 1, 2, 255] {
        let mut input = base.clone();
        input.level = BidiLevel(level);
        for k in 0..16 {
            let mut i = input.clone();
            match k {
                1 => i.target = 0..0,
                2 => i.target = 2..3,
                3 => i.context = 2..11,
                4 => i.target = 10..1,
                5 => i.context = 0..9,
                6 => i.context = 0..12,
                7 => i.target = 1..4,
                8 => i.font = i.font.at_size(-1.),
                9 => i.font = i.font.at_size(f32::NAN),
                10 => i.font = i.font.at_size(f32::INFINITY),
                11 => i.font = i.font.at_size(-0.),
                12 => i.context = 0..10,
                13 => i.target = 0..11,
                14 => i.context = 1..10,
                15 => i.target = 11..11,
                _ => (),
            }
            let req = i.request();
            let cmd = |op| {
                let mut v = vec![op];
                v.extend(key(&i));
                v
            };
            emit(&cmd(5), text.as_bytes(), &[req.is_valid() as _]);
            if !req.is_valid() {
                continue;
            }
            let run = s.shape(&req);
            let mut v = cmd(8);
            v.push(s.em.to_bits());
            let mut expected = vec![
                run.font.0,
                run.font.size().to_bits(),
                u32::try_from(run.glyphs.len()).expect("index exceeds K range"),
            ];
            for g in &run.glyphs {
                expected.extend(glyph(g));
            }
            assert_eq!(run.unsafe_to_break, Some(vec![false; run.glyphs.len()]));
            assert_eq!(run.unsafe_to_concat, run.unsafe_to_break);
            emit(&v, text.as_bytes(), &expected);
            if k != 0 && k != 11 {
                continue;
            }
            for fault in 0..12 {
                let mut r = run.clone();
                let g = &mut r.glyphs[0];
                match fault {
                    1 => r.font = FontId(72).at_size(req.font.size()),
                    2 => r.font = r.font.at_size(0.),
                    3 => g.advance = f32::NAN,
                    4 => g.x_offset = f32::NEG_INFINITY,
                    5 => g.y_offset = f32::INFINITY,
                    6 => g.cluster = 0,
                    7 => g.cluster = 2,
                    8 => g.cluster = 10,
                    9 => r.glyphs.reverse(),
                    10 => r.glyphs[0].cluster = r.glyphs[1].cluster,
                    11 => r.font = r.font.at_size(-0.),
                    _ => (),
                }
                let mut v = cmd(6);
                v.extend([r.font.0, r.font.size().to_bits()]);
                for g in &r.glyphs {
                    v.extend(glyph(g));
                }
                emit(
                    &v,
                    text.as_bytes(),
                    &[
                        req.accepts(&r) as _,
                        (req.font.size().to_bits() == r.font.size().to_bits()) as _,
                    ],
                );
                let mut v = cmd(7);
                v.extend([1, 3]);
                v.extend(glyph(&r.glyphs[0]));
                emit(
                    &v,
                    text.as_bytes(),
                    &[req.accepts_glyph(&r.glyphs[0], Some(3)) as _],
                );
            }
        }
    }
}

pub fn debug_cases() {
    for s in [
        "",
        "a",
        "a\0\n",
        "aé€🦀Z",
        "אב",
        "中文",
        "🎯\u{10ffff}",
        "'\r\n\t\"\\\u{301}\u{202e}\u{1}",
    ] {
        let p = ShapeParagraph::from(s);
        let debug = format!("{p:?}");
        emit(
            &[12],
            s.as_bytes(),
            &debug.bytes().map(u32::from).collect::<Vec<_>>(),
        );
        let mut copy = p.clone();
        let mut original = p.clone();
        for ch in ['A', 'é', '🎯', '\0'] {
            let hash = copy.hash();
            copy.push(ch);
            assert!(!copy.ptr_eq(&p));
            assert_eq!(original, p);
            emit(
                &[10, hash as _, (hash >> 32) as _, ch as _],
                &[],
                &halves(copy.hash()),
            );
        }
        original.push('!');
        assert_eq!(p, s);
    }
}
