#![allow(dead_code, unused_imports)]
mod k {
    include!("abi/catalogue.rs");
}
#[path = "vocab.rs"]
mod vocab;
use std::{hint::black_box, time::Instant};

#[inline(never)]
fn rust(bits: u64) -> bool {
    vocab::f64_fract_is_zero(f64::from_bits(bits))
}
#[inline(never)]
fn laser(bits: u64) -> bool {
    k::cp_f64_fract_is_zero(bits).unwrap()
}

fn sample(values: &[u64], f: fn(u64) -> bool) -> (u128, usize) {
    let start = Instant::now();
    let mut count = 0;
    for _ in 0..32 {
        for &bits in black_box(values) {
            count += black_box(f)(bits) as usize
        }
    }
    (start.elapsed().as_nanos(), black_box(count))
}

fn main() {
    let mut seed = 0x789abc0123_u64;
    let values: Vec<_> = (0..32768)
        .map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            seed
        })
        .collect();
    let (_, expected) = sample(&values, rust);
    assert_eq!(sample(&values, laser).1, expected);
    println!("pair\trust_ns\tk_ns\trust_control_ns\tcount");
    for i in 0..11 {
        let (r, l) = if i % 2 == 0 {
            (sample(&values, rust), sample(&values, laser))
        } else {
            let k = sample(&values, laser);
            (sample(&values, rust), k)
        };
        let control = sample(&values, rust);
        assert_eq!((r.1, l.1, control.1), (expected, expected, expected));
        println!("{i}\t{}\t{}\t{}\t{expected}", r.0, l.0, control.0);
    }
}
