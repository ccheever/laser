include!(env!("DT_RNG"));
use std::{hint::black_box, time::Instant};

fn main() {
    let k = std::env::args().nth(1).unwrap() == "k";
    let seed = black_box(0xb78a78b6e4a6c819);
    let count = black_box(1_000_000);
    let start = Instant::now();
    let result = if k {
        ffi::dt_bench(seed, count).unwrap()
    } else {
        let mut r = rng::Rng::new(seed);
        let mut acc = 0;
        for i in 0..count {
            acc ^= r.below(seed.wrapping_add(i as u64));
        }
        acc
    };
    println!("{} {}", black_box(result), start.elapsed().as_nanos());
}
