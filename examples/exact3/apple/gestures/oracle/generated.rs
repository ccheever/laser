// Same generated stream goes to the pinned and adapted C entry points.
// A fresh owner for every input also checks release after a refusal.
use gestures::*;
use std::io::{BufWriter, Read, Write};
fn next(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}
fn compose(i: usize, seed: &mut u32) -> Vec<u8> {
    let n = next(seed);
    let tag = (i / 16) as u8;
    let mut text = match i % 16 {
        0 => format!("tap(taps={})", n % 5),
        1 => format!(
            "detents(translate, 0, {}, {}, resistance=0.2, scroll=yield)",
            n % 300,
            n % 300 + 300
        ),
        2 => format!(
            "photo-transform(min-scale=0.{}, max-scale={}.0)",
            n % 10,
            n % 9 + 1
        ),
        3 => format!(
            "pan(\naxis={}, min-distance={})",
            ["x", "y", "both", ""][n as usize % 4],
            n % 30
        ),
        4 => format!("long-press(duration={}ms) + tap(taps=2)", n % 10000),
        5 => format!(
            "{}({})",
            "(".repeat((n % 17) as usize),
            ")".repeat((n % 19) as usize)
        ),
        6 => format!(
            "tap(taps=2)\n{}\0",
            char::from_u32(n % 0x110000).unwrap_or('λ')
        ),
        7 => format!("list-{}🙂組/αβ\n{}", n, n % 9),
        8 => String::new(),
        9 => "a".repeat(
            [
                1, 2, 3, 4, 63, 64, 127, 128, 255, 256, 1023, 1024, 1025, 4096,
            ][(n as usize >> 12) % 14],
        ),
        10 => format!("detents(height, {}, +1.0e-03, -0.0)", n),
        _ => format!("tap(taps=2) {n}"),
    }
    .into_bytes();
    if i % 16 >= 11 {
        let pos = (next(seed) as usize) % (text.len() + 1);
        let extra: &[u8] = match i % 16 {
            11 => &[tag],
            12 => &[0xed, tag, 0x80],
            13 => &[0xf4, tag, 0xbf, 0xbf],
            14 => &[0xc0, tag],
            _ => &[tag, 0xff],
        };
        text.splice(pos..pos, extra.iter().copied());
    }
    text
}
#[cfg(adapted)]
mod k {
    include!(env!("GESTURE_BINDINGS"));
}
fn main() {
    let mut seed = 0x69a41b2d;
    let args = std::env::args().collect::<Vec<_>>();
    if args[1] == "floats" {
        gestures::float_probe();
        return;
    }
    let count = args[1].parse::<usize>().unwrap();
    let mut answers = BufWriter::new(std::io::stdout());
    let mut valid = 0;
    let mut accepted = 0;
    let mut seen = [false; 256];
    let mut reference = &[][..];
    let bytes;
    if let Some(path) = args.get(2) {
        bytes = std::fs::read(path).unwrap();
        reference = &bytes[..];
        assert_eq!(bytes.len(), count * 4);
    }
    for i in 0..count {
        let input = compose(i, &mut seed);
        for &b in &input {
            seen[b as usize] = true;
        }
        let split = match i % 5 {
            0 => 0,
            1 => input.len() as u32,
            2 => u32::MAX,
            _ => next(&mut seed) % (input.len() as u32 + 2),
        };
        #[cfg(not(adapted))]
        let _ = split;
        let utf = std::str::from_utf8(&input);
        valid += usize::from(utf.is_ok());
        #[cfg(adapted)]
        {
            // The list-ID projection of the pinned snapshot visitor.
            let expected = utf.map_or(-1, |s| {
                s.get(..(split as usize).min(s.len())).unwrap_or(s).len() as i64
            });
            let mut staged = vec![0; input.len()];
            let range = k::apple_gesture_stage_text(&input, split, &mut staged).unwrap();
            if expected < 0 {
                assert_eq!(range, u64::MAX, "accepted case {i} bytes {input:?}");
            } else {
                assert_eq!(
                    range,
                    (((input.len() as i64 - expected) as u64) << 32) | expected as u64,
                    "case {i} split {split} bytes {input:?}"
                );
                assert_eq!(staged, input, "changed case {i}");
            }
            assert_eq!(
                k::apple_gesture_split(&input, split).unwrap(),
                expected,
                "case {i} split {split} bytes {input:?}"
            );
            assert_eq!(
                k::apple_gesture_register_dsl(&input).unwrap(),
                utf.is_ok(),
                "case {i} bytes {input:?}"
            );
        }
        let result = unsafe {
            let a = exact_gesture_session_create();
            let r = exact_gesture_register_dsl(a, i as u64, input.as_ptr(), input.len());
            exact_gesture_session_free(a);
            r
        };
        accepted += usize::from(result != 0);
        if args.len() > 2 {
            let mut word = [0; 4];
            reference.read_exact(&mut word).unwrap();
            assert_eq!(result, u32::from_le_bytes(word), "case {i} bytes {input:?}");
        } else {
            answers.write_all(&result.to_le_bytes()).unwrap();
        }
    }
    if args.len() > 2 {
        println!("{{\"registration\":{count},\"snapshot_split\":{count},\"valid_utf8\":{valid},\"registered\":{accepted},\"byte_values\":{}}}",seen.iter().filter(|&&b|b).count());
    }
}
