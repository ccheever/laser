use std::hint::black_box;
use std::time::Instant;
mod k {
    include!(concat!(env!("K_ABI"), "/lower.rs"));
}
fn sample(f: fn() -> u64) -> (u128, u64) {
    let start = Instant::now();
    let mut sum = 0u64;
    let call = black_box(f);
    for _ in 0..1_000_000 {
        sum = sum.wrapping_add(black_box(call()));
    }
    (start.elapsed().as_nanos(), sum)
}
fn main() {
    let r = contract_lower::compiler_identity;
    let k = || k::cl_compiler_identity().unwrap();
    assert_eq!(r(), k());
    println!("identity_1M,pair,rust_ns,k_ns,checksum");
    for i in 0..12 {
        let (a, b) = if i % 2 == 0 {
            (sample(r), sample(k))
        } else {
            let b = sample(k);
            (sample(r), b)
        };
        assert_eq!(a.1, b.1);
        println!("identity_1M,{i},{},{},{}", a.0, b.0, a.1);
    }
}
