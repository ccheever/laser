#[allow(dead_code)]
#[path = "processor.rs.inc"]
mod processor;
use std::{hint::black_box, time::Instant};

fn main() {
    let from = vec![[300_000, 10], [1_800_000, 5]];
    let to = vec![[300_000, 13], [1_800_000, 14]];
    let mut q = [2, 0, 300_000, 10, 1_800_000, 5, 300_000, 13, 1_800_000, 14];
    let expected = processor::mean_khz(&from, &to).unwrap().to_bits();
    let mut batch = |k| {
        let start = Instant::now();
        for _ in 0..100_000 {
            let bits = if k {
                assert_eq!(bridge::gv_processor_mean(black_box(&mut q)).unwrap(), 1);
                q[1]
            } else {
                processor::mean_khz(black_box(&from), black_box(&to)).unwrap().to_bits()
            };
            assert_eq!(black_box(bits), expected);
        }
        start.elapsed().as_nanos()
    };
    if let Some(which) = std::env::args().nth(1) {
        batch(which == "k");
        return;
    }
    batch(false);
    batch(true);
    println!("mean_khz,100000 calls per batch,ns");
    println!("first,rust,k,rust_control");
    for i in 0..11 {
        let k = i % 2 == 1;
        let (a, b) = (batch(k), batch(!k));
        let (r, l) = if k { (b, a) } else { (a, b) };
        println!("{},{r},{l},{}", if k { "k" } else { "rust" }, batch(false));
    }
    println!("input payload bytes 64 per side, K header and result 16, no heap growth in either batch");
}
