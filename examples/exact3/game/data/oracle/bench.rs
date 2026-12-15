mod k {
    include!(concat!(env!("S"), "/abi/gd.rs"));
}
use std::{hint::black_box, time::Instant};
fn rust(data: &[u8]) -> u64 {
    let mut h = exact_game_data::Hasher::new();
    h.raw(data);
    h.finish()
}
fn laser(data: &[u8]) -> u64 {
    k::gd_digest(data).unwrap()
}
fn sample(f: fn(&[u8]) -> u64, data: &[u8]) -> (u64, u128) {
    let start = Instant::now();
    let out = black_box(f(black_box(data)));
    (out, start.elapsed().as_nanos())
}
fn main() {
    let data: Vec<_> = (0..(16u32 << 20))
        .map(|x| (x.wrapping_mul(0x9e3779b9) >> 24) as u8)
        .collect();
    println!("digest-16MiB first rust_ns k_ns digest");
    for flip in [false, true, false] {
        let (a, b) = if flip {
            let b = sample(laser, &data);
            (sample(rust, &data), b)
        } else {
            (sample(rust, &data), sample(laser, &data))
        };
        assert_eq!(a.0, b.0);
        println!(
            "digest-16MiB {} {} {} {:016x}",
            if flip { "K" } else { "Rust" },
            a.1,
            b.1,
            a.0
        );
    }
}
