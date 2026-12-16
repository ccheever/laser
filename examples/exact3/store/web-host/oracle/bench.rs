#[path = "store/web-host/src/debt.rs"]
mod debt;
#[path = "store/web-host/src/pool.rs"]
mod pool;
include!("abi/host.rs");
use std::{hint::black_box, time::Instant};
fn sample(k: bool) -> (u64, u128) {
    let start = Instant::now();
    let mut sum = 0;
    for n in 0..1_000_000 {
        let size = black_box(n * 317);
        sum += if k {
            ffi::wh_rate(size).unwrap()
        } else {
            debt::rate(size)
        };
    }
    (black_box(sum), start.elapsed().as_nanos())
}
fn main() {
    for i in 0..7 {
        let first = sample(i % 2 == 1);
        let last = sample(i % 2 == 0);
        assert_eq!(first.0, last.0);
        let (r, k) = if i % 2 == 1 {
            (last, first)
        } else {
            (first, last)
        };
        println!("{} {} {}", r.0, r.1, k.1);
    }
}
