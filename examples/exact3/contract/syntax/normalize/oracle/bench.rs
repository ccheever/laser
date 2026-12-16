#![allow(unused)]
include!(concat!(env!("here"), "/codec.rs"));
include!("adapter/call.rs");
include!("fixtures.rs");
use std::{hint::black_box, time::Instant};

fn measure(src: &File, expected: &File, k: bool) -> u128 {
    let t = Instant::now();
    for _ in 0..100 {
        let mut f = black_box(src).clone();
        if k {
            let mut w = Input::default();
            f.write(&mut w);
            let (d, s) = invoke(&w).unwrap();
            assert_eq!(s[6], u32::MAX);
            let mut result = File::read(&d, s[5] as u64);
            // This fixture has no vNext metadata. The caller retains
            // unrelated location tables as in the integrated adapter.
            result.names = std::mem::take(&mut f.names);
            f = result;
        } else {
            normalize_merged(&mut f).unwrap();
        }
        assert_eq!(black_box(&f), expected);
    }
    t.elapsed().as_nanos()
}
fn main() {
    let input = fixtures().pop().unwrap();
    let mut expected = input.clone();
    normalize_merged(&mut expected).unwrap();
    let args: Vec<_> = std::env::args().collect();
    if args.len() > 1 {
        println!("{} {}", args[1], measure(&input, &expected, args[1] == "k"));
        return;
    }
    let mut w = Input::default();
    input.write(&mut w);
    let (_, s) = invoke(&w).unwrap();
    println!("outcomes, 100 calls per sample including clone, conversion, equality and drop");
    println!(
        "K scratch used {} bytes, packed input {} bytes",
        s[7] * 8,
        w.packed().len()
    );
    println!("round,rust_ns,k_ns");
    for i in 0..7 {
        let first = measure(&input, &expected, i % 2 == 1);
        let second = measure(&input, &expected, i % 2 == 0);
        let (r, k) = if i % 2 == 0 {
            (first, second)
        } else {
            (second, first)
        };
        println!("{i},{r},{k}");
    }
}
