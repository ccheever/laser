use crate::{ah_text_marshal::bits, measure::CachedMeasure, AndroidMeasure, FixedMeasure};
use exact_engine_api::{Measurement, StyledPlatform};
use exact_scene::text::{AxisOffer, Paragraph, ResolvedStyle, TextRun};
use std::hint::black_box;

pub(crate) mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}

thread_local! {
    static KEYS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

pub(crate) fn check_key(text: &[u8], styles: &[u32], offer: u32, width: u32, want: &[u8]) {
    let mut dst = vec![0; want.len()];
    let n =
        k::ah_measure_measure_paragraph(text, styles, offer, width, &mut dst, &mut [0]).unwrap();
    assert_eq!(
        (n, &dst[..]),
        (want.len() as i64, want),
        "{text:?} {styles:?} {offer} {width}"
    );
    KEYS.with(|n| n.set(n.get() + 1));
}
#[test]
fn ah_generated() {
    let mode = std::env::var("AH_MODE").unwrap();
    if mode == "capture" {
        return;
    }
    if mode == "bench" {
        bench();
        return;
    }
    let mut seed = 0xfe720ba1u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let mut valid = 0;
    let mut invalid = 0;
    let cache = CachedMeasure::new(FixedMeasure);
    let mut result = [0; 3];
    let mut input = String::new();
    for i in 0..1_000_000 {
        input.clear();
        let x = next();
        for j in 0..(x >> 28) {
            let ch = match (i + j) % 9 {
                0 => '\0',
                1 => '\r',
                2 => '\n',
                3 => '🌱',
                4 => '\u{301}',
                5 => '\u{10ffff}',
                _ => char::from_u32(next() % 0x110000).unwrap_or('a'),
            };
            input.push(ch);
        }
        let size = (next() as i32 % 2048) as f32 / 16.;
        let line = (next() as i32 % 8192) as f32 / 32.;
        let width = match i % 10 {
            0 => 0.,
            1 => -0.,
            2 => f32::INFINITY,
            3 => f32::NAN,
            4 => f32::from_bits(1),
            _ => (next() as i32 % 8192) as f32 / 8.,
        };
        let want = bits(FixedMeasure.measure(&input, size, 400, line, false, width));
        let check = |bytes: &[u8], r: &mut [u32; 3]| {
            k::ah_measure_fixed(
                bytes,
                size.to_bits(),
                line.to_bits(),
                width.to_bits(),
                cfg!(target_arch = "aarch64"),
                r,
            )
            .unwrap()
        };
        assert!(check(input.as_bytes(), &mut result));
        assert_eq!(want, result, "{i} {input:?} {size} {line} {width}");
        let mut bad = input.as_bytes().to_owned();
        bad.push((i >> 2) as u8);
        assert_eq!(
            check(&bad, &mut result),
            std::str::from_utf8(&bad).is_ok(),
            "{i} {bad:?}"
        );
        if std::str::from_utf8(&bad).is_err() {
            invalid += 1;
        } else {
            valid += 1;
        }
        let mut s = ResolvedStyle::initial();
        s.font_size = size;
        s.font_weight = x as u16;
        s.font_family = (x >> 16) as u16;
        s.font_variant_numeric = (i & 1) as u8;
        s.line_height = Some(line);
        let runs = [
            TextRun::new(input.as_str(), s),
            TextRun::new("x🦋", ResolvedStyle::initial()),
            TextRun::new("", s),
        ];
        let r = Measurement {
            runs: &runs[..i as usize % 4],
            paragraph: Paragraph::initial(ResolvedStyle::initial()),
            width: match i % 7 {
                0 => AxisOffer::MinContent,
                1 => AxisOffer::MaxContent,
                _ => AxisOffer::Definite(width),
            },
            height: AxisOffer::MaxContent,
            exclusions: &[],
            atoms: Default::default(),
        };
        black_box(cache.measure(&r));
    }
    let keys = KEYS.with(|n| n.get());
    assert_eq!(keys, valid + invalid);
    std::fs::write(
        std::env::var("AH_RESULTS").unwrap(),
        format!(
            "fixed {} {valid} {invalid}\nparagraph {keys}\n",
            valid + invalid
        ),
    )
    .unwrap();
}
fn bench() {
    let mut report = String::new();
    for pair in 0..10 {
        let mut times = [0; 2];
        let mut sums = [0u64; 2];
        for turn in 0..2 {
            let arm = (pair + turn) % 2;
            let start = std::time::Instant::now();
            let mut answer = [0; 3];
            for i in 0..100_000 {
                let s = black_box("Draft 🌱 words\nabc");
                let w = black_box((i % 130) as f32);
                if arm == 0 {
                    answer = bits(FixedMeasure.measure(s, 16., 400, 0., false, w))
                } else {
                    assert!(k::ah_measure_fixed(
                        s.as_bytes(),
                        16f32.to_bits(),
                        0,
                        w.to_bits(),
                        cfg!(target_arch = "aarch64"),
                        &mut answer
                    )
                    .unwrap());
                }
                sums[arm] += black_box(answer)[1] as u64;
            }
            times[arm] = start.elapsed().as_nanos();
        }
        assert_eq!(sums[0], sums[1]);
        if pair != 0 {
            report += &format!("measure\t{pair}\t{}\t{}\t{}\n", times[0], times[1], sums[0]);
        }
    }
    std::fs::write(std::env::var("AH_RESULTS").unwrap(), report).unwrap();
}
