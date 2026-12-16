#[allow(dead_code, unused_imports)]
mod k { include!("resident.rs"); }
use std::{hint::black_box, time::Instant};

fn sample(data: &[u8], f: impl Fn(u64, &[u8]) -> u64) -> (u128, u64) {
    let start = Instant::now();
    let mut value = 0;
    for _ in 0..10_000 {
        value = f(black_box(value), black_box(data));
    }
    (start.elapsed().as_nanos(), value)
}

fn main() {
    let data: [u8; 4096] = std::array::from_fn(|n| (n * 131) as u8);
    let rust = || sample(&data, digest);
    let laser = || sample(&data, |h, s| k::ses_resident_digest(h, s).unwrap());
    for i in 0..8 {
        let (r, k) = if i % 2 == 0 { (rust(), laser()) } else {
            let k = laser();
            (rust(), k)
        };
        assert_eq!(r.1, k.1);
        if i > 0 {
            println!("{{\"rust\":{},\"k\":{},\"digest\":{}}}", r.0, k.0, k.1);
        }
    }
}
