use super::*;
use std::{hint::black_box, time::Instant};
fn sample(f: impl Fn(u32) -> u32) -> (u128, u64) {
    let begin = Instant::now();
    let mut sum = 0u64;
    for i in 0..1_000_000u32 {
        sum += u64::from(black_box(f(black_box(i.wrapping_mul(1664525)))));
    }
    (begin.elapsed().as_nanos(), sum)
}
#[test]
fn usage_baseline() {
    let rust = || sample(|bits| convert::buffer_usage(BufferUsage(bits)).bits().0[0]);
    let laser = || sample(|bits| k::wg_buffer_usage(bits).unwrap());
    if let Ok(arm) = std::env::var("WG_ARM") {
        for _ in 0..11 {
            black_box(if arm == "rust" { rust() } else { laser() });
        }
        return;
    }
    for i in 0..11 {
        let (r, l) = if i % 2 == 0 {
            (rust(), laser())
        } else {
            let l = laser();
            (rust(), l)
        };
        assert_eq!(r.1, l.1);
        println!("PAIR {i},{},{},{}", r.0, l.0, r.1);
    }
}
