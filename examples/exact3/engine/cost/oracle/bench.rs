use std::{hint::black_box, time::Instant};
include!(env!("EC_BINDINGS"));
fn sample(k: bool, input: &[u64]) -> (u128, u64) {
    let start = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..10000 {
        let mut xs = black_box(input).to_vec();
        let m = if k {
            ffi::ec_median(&mut xs).unwrap()
        } else {
            exact_engine_cost::median(xs)
        };
        checksum = checksum.wrapping_add(black_box(m));
    }
    (start.elapsed().as_nanos(), checksum)
}
fn main() {
    let values: Vec<_> = (1..=9u64)
        .map(|x| x.wrapping_mul(6364136223846793005))
        .collect();
    println!("median9 10000 iterations, 72 payload bytes per call per arm, no K heap");
    println!("round,rust_ns,k_ns,rust_control_ns,checksum");
    for i in 0..10 {
        let a = sample(i % 2 == 1, &values);
        let b = sample(i % 2 == 0, &values);
        let c = sample(false, &values);
        let (r, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
        assert_eq!(r.1, k.1);
        assert_eq!(c.1, k.1);
        if i > 0 {
            println!("{i},{},{},{},{}", r.0, k.0, c.0, r.1);
        }
    }
}
