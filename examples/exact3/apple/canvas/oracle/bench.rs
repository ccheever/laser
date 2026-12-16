#[path="abi/unit.rs"]
mod k;
use std::{hint::black_box, time::Instant};

fn main() {
    let k_run = std::env::args().nth(1).unwrap() == "k";
    let start = Instant::now();
    let mut sum = 0u64;
    for i in 0..1_000_000u64 {
        let (w,h,c,p) = black_box((i%70000, i%3500, i, 1<<30));
        let status = if k_run {
            k::apple_canvas_backing(w,h,c,p).unwrap()
        } else {
            exact_canvas_backing_limit(w,h,c,p)
        };
        sum += black_box(status) as u64;
    }
    println!("{} {}", start.elapsed().as_nanos(), sum);
}
