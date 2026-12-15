use exact_store_web::native as web;
use std::{hint::black_box, time::Instant};

include!(env!("SW_INPUT"));
include!(env!("SW_BINDINGS"));

fn sample(mut f: impl FnMut() -> u32, want: u32) -> u128 {
    let start = Instant::now();
    for _ in 0..8 {
        assert_eq!(black_box(f()), want);
    }
    start.elapsed().as_nanos()
}

fn main() {
    let data = random(1 << 20);
    let rust = || web::crc32(&[black_box(&data)]);
    let laser = || sw_crc_eight(0, black_box(&data)).unwrap();
    let want = rust();
    sample(rust, want);
    sample(laser, want);
    println!("crc32_1MiB_x8,round,rust_ns,k_ns,rust_repeat_ns");
    for i in 0..9 {
        let (r, k) = if i % 2 == 0 {
            (sample(rust, want), sample(laser, want))
        } else {
            let k = sample(laser, want);
            (sample(rust, want), k)
        };
        println!("crc32_1MiB_x8,{i},{r},{k},{}", sample(rust, want));
    }
}
