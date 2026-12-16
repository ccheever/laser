// Direct comparison against stock exact_layout, independent of the overlay.
use exact_layout::*;
use text_k as k;
mod pack;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 32) as u32
    }
    fn scalar(&mut self) -> char {
        let c = self.next();
        let alphabet = [
            '\0',
            '\n',
            '\t',
            '\r',
            '"',
            '\\',
            '\x7f',
            '\u{80}',
            '\u{9f}',
            '\u{ad}',
            '\u{300}',
            '\u{feff}',
            '\u{200d}',
            '\u{202e}',
            '\u{d7ff}',
            '\u{e000}',
            '\u{ffff}',
            '\u{10ffff}',
            'é',
            '中',
            'क',
            'ก',
            'א',
            '𐀀',
            '🦀',
            'a',
            ' ',
        ];
        match c % 5 {
            0 => char::from_u32(self.next() % 0x110000).unwrap_or('𐀀'),
            1 => char::from((self.next() % 128) as u8),
            _ => alphabet[self.next() as usize % alphabet.len()],
        }
    }
    fn bits(&mut self) -> u32 {
        let values = [
            0,
            0x80000000,
            1,
            0x7f800000,
            0xff800000,
            0x7f800001,
            0x7fc00000,
            0x7f7fffff,
            0xbf800000,
            0x41800000,
            self.next(),
        ];
        values[self.next() as usize % values.len()]
    }
}
fn wide(x: &[u32]) -> u64 {
    x[0] as u64 | (x[1] as u64) << 32
}
fn fp(x: u32, y: f32) -> bool {
    x == y.to_bits()
}

fn bytes(data: &[u8], owned: bool) -> bool {
    let mut store = [0; 64];
    let mut tag = [0; 3];
    let ok = k::la_text_from(data, &mut store, owned, &mut tag).unwrap();
    let mut out = [0; 256];
    let n = k::la_text_call(&[12], data, &mut [], &mut out).unwrap() as usize;
    let Ok(s) = std::str::from_utf8(data) else {
        assert!(!ok && n == 0, "invalid input accepted {data:?}");
        return false;
    };
    let p = if owned {
        ShapeParagraph::from(s.to_owned())
    } else {
        ShapeParagraph::from(s)
    };
    assert!(
        ok && wide(&tag) == p.hash() && tag[2] as usize == s.len() && &store[..s.len()] == data,
        "from {data:?}"
    );
    let expected = format!("{p:?}");
    assert_eq!(&out[..n], expected.as_bytes(), "debug {data:?}");
    assert_eq!(
        k::la_text_call(&[12], data, &mut [], &mut out[..expected.len() - 1]).unwrap(),
        0,
        "short {data:?}"
    );
    true
}

fn shape(s: &str, rng: &mut Rng) {
    let len = s.len() as u32;
    let level = rng.next() as u8;
    let size = rng.bits();
    let em = f32::from_bits(rng.bits());
    let mut req = ShapeRequest {
        paragraph: s,
        shared: None,
        target: 0..s.len(),
        context: 0..s.len(),
        font: FontId(8).at_size(f32::from_bits(size)),
        features: FeatureSetId(0),
        level: BidiLevel(level),
        script: Script(0),
        lang: Lang(0),
    };
    let run = DeterministicShaper { em }.shape(&req);
    let mut args = vec![
        8,
        0,
        len,
        0,
        len,
        8,
        size,
        0,
        level.into(),
        0,
        0,
        0,
        0,
        em.to_bits(),
    ];
    let mut out = [0; 128];
    let mut flags = [1; 48];
    let n = k::la_text_call(&args, s.as_bytes(), &mut out, &mut flags).unwrap() as usize;
    let mut window = args.clone();
    window.extend([64, 0]);
    let mut reply = [0; 128];
    let mut maps = [1; 48];
    let posted =
        k::la_text_shape_window(&mut window, s.as_bytes(), &mut reply, &mut maps).unwrap() as usize;
    assert_eq!(posted, n, "window {args:?} {s:?}");
    assert_eq!(&reply[..posted], &out[..n]);
    assert_eq!(maps, flags);
    assert_eq!(window[1], window[2]);
    let count = run.glyphs.len();
    assert_eq!(
        (n, out[0], out[1], out[2] as usize),
        (3 + 5 * count, run.font.0, size, count),
        "shape {args:?} {s:?}"
    );
    assert!(
        flags[..count * 2].iter().all(|&x| x == 0),
        "flags {args:?} {s:?}"
    );
    args[0] = 6;
    args[13] = 8;
    args.push(size);
    for (g, w) in run.glyphs.iter().zip(out[3..n].chunks_exact(5)) {
        assert!(
            w[0] == g.id
                && fp(w[1], g.advance)
                && fp(w[2], g.x_offset)
                && fp(w[3], g.y_offset)
                && w[4] == g.cluster,
            "glyph {args:?} {s:?} {w:?} {g:?}"
        );
        args.extend([
            g.id,
            g.advance.to_bits(),
            g.x_offset.to_bits(),
            g.y_offset.to_bits(),
            g.cluster,
        ]);
    }
    assert_eq!(
        k::la_text_call(&args, s.as_bytes(), &mut out, &mut flags).unwrap(),
        2
    );
    assert_eq!(out[0] != 0, req.accepts(&run), "accept {s:?} {args:?}");
    let endpoints = [0, len as u64, 0, len as u64];
    assert_eq!(
        k::la_text_validate(6, &endpoints, &args[1..], s.as_bytes(), &mut [0; 2]).unwrap(),
        req.accepts(&run)
    );
    args.truncate(13);
    args[0] = 5;
    args[1] = rng.next() % (len + 2);
    args[2] = rng.next() % (len + 2);
    req.target = args[1] as usize..args[2] as usize;
    assert_eq!(
        k::la_text_call(&args, s.as_bytes(), &mut out, &mut flags).unwrap(),
        1
    );
    assert_eq!(out[0] != 0, req.is_valid(), "valid {s:?} {args:?}");
    let mut fields = [0; 14];
    fields[..12].copy_from_slice(&args[1..]);
    let endpoints = [args[1].into(), args[2].into(), 0, len as u64];
    assert_eq!(
        k::la_text_validate(5, &endpoints, &fields, s.as_bytes(), &mut [0; 2]).unwrap(),
        req.is_valid()
    );
    let glyph = Glyph {
        id: 1,
        cluster: rng.next() % (len + 2),
        advance: em,
        x_offset: f32::from_bits(rng.bits()),
        y_offset: f32::from_bits(rng.bits()),
    };
    let prev = rng.next() % (len + 2);
    args[0] = 7;
    args.extend([
        1,
        prev,
        1,
        em.to_bits(),
        glyph.x_offset.to_bits(),
        glyph.y_offset.to_bits(),
        glyph.cluster,
    ]);
    assert_eq!(
        k::la_text_call(&args, s.as_bytes(), &mut out, &mut flags).unwrap(),
        1
    );
    assert_eq!(
        out[0] != 0,
        req.accepts_glyph(&glyph, Some(prev)),
        "cluster {s:?} {args:?}"
    );
}

fn line(rng: &mut Rng) {
    let start = rng.next() as usize;
    let end = start
        + if start % 2 == 0 {
            rng.next() as usize
        } else {
            1
        };
    let row = LineRecord {
        bytes: start..end,
        source: end..start,
        forced: start % 3 == 0,
        glyphs: vec![LineGlyph {
            glyph: Glyph {
                id: rng.next(),
                cluster: rng.next(),
                advance: f32::from_bits(rng.bits()),
                x_offset: f32::from_bits(rng.bits()),
                y_offset: f32::from_bits(rng.bits()),
            },
            face: 3,
            source: start..end,
            position: LayoutPoint {
                x: LayoutUnit::from_raw(-2),
                y: LayoutUnit::from_raw(3),
            },
        }],
        ..Default::default()
    };
    let rows = [row];
    let mut data = pack::pack(&rows);
    let mut state = [0; 22];
    state[5] = 1;
    let got = k::la_text_hash(1, &mut state, &data).unwrap();
    assert_eq!(got, LinesHash::of(&rows).finish(), "line {rows:?}");
    let mut other = rows.clone();
    if rng.next() % 2 == 0 {
        other[0].source.end ^= 1usize << (rng.next() % 64);
    }
    assert_eq!(
        k::la_text_equal(&data, &pack::pack(&other)).unwrap(),
        rows == other
    );
    let mut h = LinesHash::default();
    let mut cursor = [0; 8];
    k::la_text_hash(0, &mut cursor, &[]).unwrap();
    let mut left = [0, 1, 2, 3, usize::MAX][rng.next() as usize % 5];
    let remaining = k::la_text_credit(3, &mut cursor, &data, left as u64).unwrap();
    assert_eq!(cursor[6] != 0, h.add_part(&rows[0], &mut left));
    assert_eq!(remaining, left as u64);
    assert_eq!(k::la_text_hash(4, &mut cursor, &[]).unwrap(), h.finish());
    let mut store = [0; 128];
    assert!(
        k::la_text_offer(&mut store, &data, 1, got, false, &mut state).unwrap(),
        "offer {data:?}"
    );
    data[16 + rng.next() as usize % 3] = u32::MAX;
    assert!(
        !k::la_text_offer(&mut store, &data, 1, got, false, &mut state).unwrap(),
        "malformed {data:?}"
    );
}

// Exercise each float input independently, including a signaling NaN.
// Keep the request valid when changing one glyph component.
fn float_matrix() -> usize {
    let patterns = [
        0, 0x80000000, 1, 0x80000001, 0x7f800000, 0xff800000, 0x7fc12345, 0x7f800001, 0xffc00001,
        0x41800000,
    ];
    let mut cases = 0;
    for bits in patterns {
        let value = f32::from_bits(bits);
        let font = FontId(3).at_size(value);
        let pair = k::la_text_defaults(4, 3, bits.into()).unwrap();
        assert_eq!((pair >> 32, pair as u32), (3, font.size().to_bits()));
        assert_eq!(
            k::la_text_defaults(7, 3, bits.into()).unwrap() as u32,
            font.size().to_bits()
        );
        let mut d = [0; 16];
        let mut shaper = DeterministicShaper { em: value };
        let m = shaper.metrics(font);
        assert_eq!(
            k::la_text_call(&[3, bits, 3], b"", &mut d, &mut []).unwrap(),
            13
        );
        // A folded product may canonicalize NaNs. runtime_metrics.rs
        // separately checks all seven fields bit for bit on runtime inputs.
        let expected = [
            m.ascent,
            m.descent,
            m.line_gap,
            m.x_height,
            m.alphabetic_baseline,
            m.ideographic_baseline,
            m.hanging_baseline,
        ];
        for (&actual, want) in d[..7].iter().zip(expected) {
            assert!(
                fp(actual, want) || (want.is_nan() && f32::from_bits(actual).is_nan()),
                "metric bits {bits:x}"
            );
        }
        let style = FontStyle {
            font: FontId(3),
            size: value,
            ..Default::default()
        };
        let expected = shaper.fallback("a", &style, Lang(0));
        assert_eq!(
            k::la_text_call(&[4, 3, bits, 0, 1], b"a", &mut d, &mut []).unwrap(),
            5
        );
        assert_eq!(
            &d[..5],
            &[1, 0, 1, expected[0].1.0, expected[0].1.size().to_bits()]
        );
        let req = ShapeRequest {
            paragraph: "a",
            shared: None,
            target: 0..1,
            context: 0..1,
            font: FontId(3),
            features: FeatureSetId(0),
            level: BidiLevel(0),
            script: Script(0),
            lang: Lang(0),
        };
        let mut run = shaper.shape(&req);
        let mut words = [0; 19];
        words[4] = 3;
        words[5] = bits;
        let mut sized = req.clone();
        sized.font = font;
        assert_eq!(
            k::la_text_validate(5, &[0, 1, 0, 1], &words, b"a", &mut [0; 2]).unwrap(),
            sized.is_valid()
        );
        words[5] = req.font.size().to_bits();
        words[12] = 3;
        words[13] = words[5];
        for field in 0..3 {
            let mut xyz = [0; 3];
            xyz[field] = bits;
            let [advance, x_offset, y_offset] = xyz.map(f32::from_bits);
            let glyph = Glyph {
                id: 1,
                cluster: 0,
                advance,
                x_offset,
                y_offset,
            };
            run.glyphs[0] = glyph;
            words[14] = 1;
            words[15..18].copy_from_slice(&xyz);
            assert_eq!(
                k::la_text_validate(6, &[0, 1, 0, 1], &words, b"a", &mut [0; 2]).unwrap(),
                req.accepts(&run)
            );
            let row = LineRecord {
                glyphs: vec![LineGlyph {
                    glyph,
                    face: 1,
                    source: 0..1,
                    position: LayoutPoint::default(),
                }],
                ..Default::default()
            };
            let rows = [row];
            let data = pack::pack(&rows);
            let mut state = [0; 8];
            state[5] = 1;
            assert_eq!(
                k::la_text_hash(1, &mut state, &data).unwrap(),
                LinesHash::of(&rows).finish()
            );
            let mut changed = rows.clone();
            let g = &mut changed[0].glyphs[0].glyph;
            let opposite = f32::from_bits(bits ^ 0x80000000);
            match field {
                0 => g.advance = opposite,
                1 => g.x_offset = opposite,
                _ => g.y_offset = opposite,
            }
            assert_eq!(
                k::la_text_equal(&data, &pack::pack(&changed)).unwrap(),
                rows == changed
            );
            cases += 1;
        }
    }
    cases
}

// Pick a different position in an otherwise equal lexicographic key.
// Include equal content with independent allocations and a shared clone.
fn order(s: &str, rng: &mut Rng, case: u32) {
    let a = ShapeInput {
        paragraph: ShapeParagraph::from(s),
        target: 0..s.len(),
        context: 0..s.len(),
        font: FontId(rng.next()).at_size(f32::from_bits(rng.bits())),
        features: FeatureSetId(rng.next()),
        level: BidiLevel(rng.next() as u8),
        script: Script(rng.next()),
        lang: Lang(rng.next()),
        metric_revision: (rng.next() as u64) << 32 | rng.next() as u64,
    };
    let mut b = a.clone();
    match case % 15 {
        0 => b.target.start = usize::MAX,
        1 => b.target.end += 1usize << 32,
        2 => b.context.start += 1usize << 32,
        3 => b.context.end = usize::MAX,
        4 => b.font = FontId(rng.next()),
        5 => b.font = a.font.at_size(f32::from_bits(rng.bits())),
        6 => b.features = FeatureSetId(rng.next()),
        7 => b.level = BidiLevel(rng.next() as u8),
        8 => b.script = Script(rng.next()),
        9 => b.lang = Lang(rng.next()),
        10 => b.metric_revision ^= 1u64 << 50,
        11 => b.metric_revision ^= 1,
        12 => b.paragraph.push(rng.scalar()),
        13 => b.paragraph = ShapeParagraph::from(s.to_string()),
        _ => (),
    }
    let (a, b) = if case % 2 == 0 { (&a, &b) } else { (&b, &a) };
    let mut ranges = [0; 8];
    let mut words = [0; 24];
    for (i, key) in [a, b].into_iter().enumerate() {
        ranges[4 * i..][..4].copy_from_slice(&[
            key.target.start as u64,
            key.target.end as u64,
            key.context.start as u64,
            key.context.end as u64,
        ]);
        words[12 * i + 4..][..8].copy_from_slice(&[
            key.font.0,
            key.font.size().to_bits(),
            key.features.0,
            key.level.0.into(),
            key.script.0,
            key.lang.0,
            key.metric_revision as u32,
            (key.metric_revision >> 32) as u32,
        ]);
    }
    let actual = k::la_text_order_request(
        if case % 2 == 0 { 9 } else { 17 },
        &ranges,
        &words,
        a.paragraph.as_bytes(),
        b.paragraph.as_bytes(),
        a.paragraph.hash(),
        b.paragraph.hash(),
    )
    .unwrap();
    assert_eq!(actual.cmp(&0), a.cmp(b), "ordering {case}");
}

fn main() {
    let mut keys = Rng(20261216);
    let float_cases = float_matrix();
    let seed = 20261215;
    let mut rng = Rng(seed);
    let (mut scalars, mut surrogates, mut generated, mut invalid) = (0, 0, 0, 0);
    for x in 0..=0x10ffff {
        let mut buf = [0; 4];
        let mut dst = [0; 5];
        let ok = k::la_text_append(&mut buf, 0, 0, x % 2 != 0, x, &mut dst).unwrap();
        if let Some(ch) = char::from_u32(x) {
            let mut raw = [0; 4];
            let s = ch.encode_utf8(&mut raw);
            let mut p = ShapeParagraph::default();
            p.push(ch);
            assert!(
                ok && wide(&dst[2..]) == p.hash()
                    && dst[1] as usize == s.len()
                    && &buf[..s.len()] == s.as_bytes(),
                "append {x:x}"
            );
            assert!(bytes(s.as_bytes(), x % 2 == 0));
            scalars += 1;
        } else {
            assert!(!ok, "surrogate {x:x}");
            surrogates += 1;
        }
    }
    let mut s = String::new();
    let broken: &[&[u8]] = &[
        b"\x80",
        b"\xc0\x80",
        b"\xe0\x80\x80",
        b"\xf0\x80\x80\x80",
        b"\xed\xa0\x80",
        b"\xf4\x90\x80\x80",
        b"\xc2",
        b"\xe2\x82",
        b"\xf0\x90\x80",
        b"\xff",
        b"\xf5\x80\x80\x80",
    ];
    for i in 0..1_200_000 {
        s.clear();
        for _ in 0..rng.next() % 13 {
            s.push(rng.scalar());
        }
        assert!(bytes(s.as_bytes(), i % 2 == 0));
        assert!(bytes(s.as_bytes(), i % 2 != 0));
        order(&s, &mut keys, i);
        shape(&s, &mut rng);
        line(&mut rng);
        generated += 1;
        let mut raw = s.as_bytes().to_vec();
        raw.extend(broken[rng.next() as usize % broken.len()]);
        assert!(!bytes(&raw, i % 2 == 0));
        if !bytes(&raw, i % 2 == 1) {
            invalid += 1;
        }
    }
    assert_eq!(invalid, generated);
    println!(
        "{{\"seed\":{seed},\"ordering_seed\":20261216,\"ordering_cases\":{generated},\"float_cases\":{float_cases},\"scalars\":{scalars},\"surrogates\":{surrogates},\"generated_text_shape_line\":{generated},\"invalid_utf8\":{invalid}}}"
    );
}
