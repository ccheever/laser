use exact_linux::Held;
use std::{hint::black_box, time::Instant};
#[path = "linux.rs"]
mod k;

fn sample(f: fn(u32) -> u32) -> (u128, u64) {
    let start = Instant::now();
    let mut sum = 0u64;
    for i in 0..1_000_000 {
        sum += u64::from(f(black_box(i & 127)));
    }
    (start.elapsed().as_nanos(), sum)
}

fn main() {
    for i in 0..12 {
        let rust = || sample(|c| u32::from(Held::bit(c).unwrap_or(0)));
        let laser = || sample(|c| k::lx_bit(c).unwrap());
        let (a,b) = if i % 2 == 0 { (rust(), laser()) } else {
            let b = laser();
            (rust(), b)
        };
        assert_eq!(a.1, b.1);
        if i >= 2 {
            println!("{} {} {}", a.0, b.0, a.1);
        }
    }
}
