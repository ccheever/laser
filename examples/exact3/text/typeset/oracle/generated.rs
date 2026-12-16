// Exercise the live foreign objects, including the result of every rewind.
// The five base-16 letters encode a permutation of the input number.
use super::*;
use exact_text::lines::Line;
use port::Typesetter as _;
use stock::Typesetter as _;

fn same(a: &[Line], b: &[Line], seed: u32, text: &str) {
    // The engine may return either NaN payload. Normalize only for comparison.
    if a != b {
        let normalized = |lines: &[Line]| {
            let mut copy = lines.to_vec();
            for g in copy.iter_mut().flat_map(|l| &mut l.glyphs) {
                let g = &mut g.glyph;
                for x in [&mut g.advance, &mut g.x_offset, &mut g.y_offset] {
                    if x.is_nan() {
                        *x = 0.;
                    }
                }
            }
            copy
        };
        assert_eq!(normalized(a), normalized(b), "seed {seed}, text {text:?}");
    }
    for (x, y) in a.iter().zip(b) {
        for (x, y) in x.glyphs.iter().zip(&y.glyphs) {
            let bits = |g: &Glyph| {
                [g.advance, g.x_offset, g.y_offset].map(|x| {
                    if x.is_nan() {
                        f32::NAN.to_bits()
                    } else {
                        x.to_bits()
                    }
                })
            };
            assert_eq!(bits(&x.glyph), bits(&y.glyph), "seed {seed}, text {text:?}");
        }
    }
}

const SPECIAL: [u32; 8] = [
    0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc01234, 1, 0x80000001, 0x7f7fffff,
];

fn offsets() {
    use laser_typeset as k;
    let engine = k::typeset_new(1).unwrap();
    let prepare = k::typeset_paragraph(&engine, 1, 1, 0).unwrap();
    let ready = k::typeset_prepared(&prepare, 1, 0, 0, 0).unwrap();
    let idle = k::typeset_started(&ready, 1).unwrap();
    let mut checked = 0;
    for kind in [1, 2] {
        for bits in SPECIAL.into_iter().chain([0x3f000000, 0xbfb00000]) {
            let x = f32::from_bits(bits);
            for flags in 0..4 {
                let mut t = TextStyle::default();
                let p = t.properties_mut();
                p.indent = TextIndent {
                    amount: if kind == 1 {
                        LengthValue::Px(x)
                    } else {
                        LengthValue::Percent(x)
                    },
                    hanging: flags & 1 != 0,
                    each_line: flags & 2 != 0,
                };
                let style = k::TypesetIndent {
                    kind,
                    bits,
                    hanging: p.indent.hanging,
                    each_line: p.indent.each_line,
                };
                for w in [i32::MIN, -65, 0, 301, i32::MAX] {
                    let want = if p.indent == TextIndent::default() {
                        Some(123)
                    } else {
                        p.resolve_indent(Some(LayoutUnit::from_raw(w)), None)
                            .ok()
                            .map(|v| v.raw())
                    };
                    let got = k::typeset_offer(&idle, 1, w, 123, style).unwrap();
                    assert_eq!(
                        (got.action, got.reason, got.indent),
                        if let Some(raw) = want {
                            (2, 0, raw)
                        } else {
                            (6, 1, 123)
                        },
                        "kind {kind} bits {bits:x} flags {flags} width {w}"
                    );
                    checked += 1;
                }
            }
        }
    }
    println!("{checked} indent guard comparisons");
}

pub fn run() {
    offsets();
    let mut a = stock::EngineTypesetter::new(DeterministicShaper::default());
    let mut b = port::EngineTypesetter::new(DeterministicShaper::default());
    let mut seed = 0x8ac14907u32;
    let mut checked = 0;
    let mut changed = 0;
    for trial in 0..1_000_000u32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut text = String::with_capacity(16);
        for shift in [0, 4, 8, 12, 16] {
            text.push((b'a' + ((seed >> shift) & 15) as u8) as char);
        }
        text.push_str(
            [
                "\tb", " \n", "é", "\u{ad}", " אב", "🌅", "\u{200e}", "\u{301}",
            ][(seed >> 29) as usize],
        );
        let i = Items::plain(&text);
        let mut t = [TextStyle::default()];
        t[0].white_space = [
            WhiteSpace::Pre,
            WhiteSpace::PreWrap,
            WhiteSpace::Normal,
            WhiteSpace::Nowrap,
            WhiteSpace::BreakSpaces,
            WhiteSpace::PreLine,
        ][trial as usize % 6];
        let mut s = Settings {
            width: LayoutUnit::from_raw(512 + ((seed >> 16) % 8192) as i32),
            direction: if seed & 64 == 0 {
                Direction::Rtl
            } else {
                Direction::Ltr
            },
            ..Default::default()
        };
        let mut v = stock::lines(&mut a, &i, &t, &s, None).unwrap();
        same(
            &v,
            &port::lines(&mut b, &i, &t, &s, None).unwrap(),
            seed,
            &text,
        );
        let mut left = a.paragraph(&i, &t, &s).unwrap();
        let mut right = b.paragraph(&i, &t, &s).unwrap();
        s.width = LayoutUnit::from_raw(1024 + (seed % 65536) as i32);
        left.rewind(&s);
        right.rewind(&s);
        same(
            &stock::rest(&mut *left, None).unwrap(),
            &port::rest(&mut *right, None).unwrap(),
            seed,
            &text,
        );
        let f = whitespace::phase_one(&i, &t);
        let line = &mut v[0];
        match (seed >> 20) % 5 {
            0 => line.forced = !line.forced,
            1 => line.source.end += 1,
            2 | 3 => {
                let mut g = line.glyphs[0].clone();
                let bits = if trial & 8 == 0 {
                    SPECIAL[trial as usize & 7]
                } else {
                    seed
                };
                g.glyph.advance = f32::from_bits(bits);
                line.glyphs.insert(0, g);
                changed += 1;
            }
            _ => {}
        }
        assert_eq!(
            stock::law(&v, &f, &t, s.direction),
            port::law(&v, &f, &t, s.direction),
            "seed {seed}, text {text:?}"
        );
        checked += 1;
    }
    println!("{checked} generated inputs each for lines, paragraph, next_line, rewind, rest and law, {changed} altered glyph advances");
}
