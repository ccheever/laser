use crate::delta::{orig_push_str, orig_rgba_to_argb};
use std::hint::black_box;
mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}
fn roll(x: &mut u32) -> u32 {
    *x ^= *x << 13;
    *x ^= *x >> 17;
    *x ^= *x << 5;
    *x
}
#[test]
fn ah_generated() {
    let mode = std::env::var("AH_MODE").unwrap();
    if mode == "capture" {
        return;
    }
    let path = std::env::var("AH_RESULTS").unwrap();
    let mut expected = Vec::with_capacity(256);
    let mut dst = [0u8; 256];
    if mode == "bench" {
        let s = "text field 🂡\nPress Enter to continue";
        let mut samples = String::new();
        for _ in 0..9 {
            let start = std::time::Instant::now();
            for _ in 0..200000 {
                expected.clear();
                orig_push_str(black_box(&mut expected), black_box(s));
                black_box(&expected);
            }
            let rust = start.elapsed().as_nanos();
            let start = std::time::Instant::now();
            for _ in 0..200000 {
                black_box(
                    k::ah_delta_string(black_box(s.as_bytes()), black_box(&mut dst)).unwrap(),
                );
            }
            samples += &format!("{rust} {} {}\n", start.elapsed().as_nanos(), s.len());
        }
        std::fs::write(path, samples).unwrap();
        return;
    }
    let mut seed = 0x5ebd1341;
    let mut text = String::new();
    let mut counts = [0usize; 3];
    for i in 0..1_000_000 {
        let color = roll(&mut seed);
        assert_eq!(
            orig_rgba_to_argb(color),
            k::ah_delta_rgba_to_argb(color).unwrap(),
            "{i} rgba {color}"
        );
        text.clear();
        for _ in 0..roll(&mut seed) % 37 {
            let scalar = roll(&mut seed);
            text.push(match scalar % 8 {
                0 => '\0',
                1 => '\n',
                2 => '\r',
                3 => '\u{10ffff}',
                4 => '\u{0301}',
                5 => (scalar as u8) as char,
                _ => char::from_u32(scalar % 0x110000).unwrap_or('λ'),
            });
        }
        expected.clear();
        orig_push_str(&mut expected, &text);
        let n = k::ah_delta_string(text.as_bytes(), &mut dst).unwrap();
        assert_eq!(expected, &dst[..n as usize], "{i} {text:?}");
        counts[0] += 1;
        counts[1] += text.is_empty() as usize;
        counts[2] += text.contains('\0') as usize;
    }
    std::fs::write(
        path,
        format!(
            "string {} {} {}\nrgba {}\n",
            counts[0], counts[1], counts[2], counts[0]
        ),
    )
    .unwrap();
}
