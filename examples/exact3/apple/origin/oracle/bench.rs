use std::{hint::black_box, time::Instant};
include!("abi/ao.rs");

#[inline(never)]
fn reference(x: f64, y: f64) -> u64 {
    boot_clock(x, y).map(f64::to_bits).unwrap_or(u64::MAX)
}

#[inline(never)]
fn port(x: f64, y: f64) -> u64 {
    ao_boot(x, y).unwrap()
}

fn sample(f: fn(f64, f64) -> u64) -> (u128, u64) {
    let start = Instant::now();
    let mut sum = 0u64;
    for i in 0..500_000 {
        let v = f(black_box(1000.), black_box(f64::from(i) / 8.));
        sum = sum.rotate_left(1) ^ v;
    }
    (start.elapsed().as_nanos(), black_box(sum))
}

fn main() {
    for i in 0..500_000 {
        let y = f64::from(i) / 8.;
        assert_eq!(reference(1000., y), port(1000., y));
    }
    for i in 0..23 {
        let (r, k) = if i % 2 == 0 {
            (sample(reference), sample(port))
        } else {
            let k = sample(port);
            (sample(reference), k)
        };
        let control = sample(reference);
        assert_eq!(r.1, k.1);
        assert_eq!(r.1, control.1);
        if i >= 2 {
            println!("{} {} {}", r.0, k.0, control.0);
        }
    }
}
