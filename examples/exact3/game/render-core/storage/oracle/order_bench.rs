#![allow(dead_code, unused_imports)]
use std::hint::black_box;
use std::time::Instant;
pub struct Renderer;
mod records {
    pub struct Store;
}
mod spatial {
    pub struct Spatial;
}
mod adapted;
mod mirror;
mod rc_native {
    include!("abi/storage.rs");
}
mod batched;
mod integrated;
mod section;
mod shipping;

fn main() {
    let arms: [fn() -> u64; 5] = [
        shipping::measure,
        batched::measure,
        section::measure,
        integrated::measure,
        shipping::measure,
    ];
    eprintln!(
        "List+Chunks (shipping,batched,section,integrated) = {} {} {} {}. Entry = {}",
        shipping::memory(),
        batched::memory(),
        section::memory(),
        integrated::memory(),
        size_of::<shipping::Entry>()
    );
    let expected = arms[0]();
    println!("round,first,shipping_ns,batched_ns,k_ns,integrated_ns,control_ns,checksum");
    for r in 0..24 {
        let mut times = [0; 5];
        for j in 0..5 {
            let arm = (r + j) % 5;
            let start = Instant::now();
            let value = black_box(arms[arm])();
            times[arm] = start.elapsed().as_nanos();
            assert_eq!(value, expected);
        }
        if r >= 3 {
            println!(
                "{},{},{},{},{},{},{},{}",
                r - 3,
                r % 5,
                times[0],
                times[1],
                times[2],
                times[3],
                times[4],
                expected
            );
        }
    }
}
