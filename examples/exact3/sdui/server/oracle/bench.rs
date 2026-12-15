include!("url.rs");
include!(env!("BINDINGS"));
use std::{hint::black_box, time::Instant};

fn run(cases: &[(&str, bool)], f: impl Fn(&str, bool) -> u32) -> (u128, u64) {
    let t = Instant::now();
    let mut sum = 0u64;
    for _ in 0..10000 {
        for &(s, d) in cases {
            sum += black_box(f(black_box(s), black_box(d))) as u64;
        }
    }
    (t.elapsed().as_nanos(), sum)
}
fn main() {
    let cases = first_party();
    let k = |s: &str, d| ffi::ss_validate_first_party_url(s.as_bytes(), d).unwrap();
    for &(s, d) in &cases {
        assert_eq!(k(s, d), original(s, d))
    }
    if let Some(which) = std::env::args().nth(1) {
        let sample = if which == "k" {
            run(&cases, k)
        } else {
            run(&cases, original)
        };
        println!("{}", sample.1);
        return;
    }
    println!("calls,k_ns,rust_ns,control_rust_ns");
    for i in 0..10 {
        let (a, b) = if i % 2 == 0 {
            (run(&cases, k), run(&cases, original))
        } else {
            let b = run(&cases, original);
            (run(&cases, k), b)
        };
        let c = run(&cases, original);
        assert_eq!(a.1, b.1);
        assert_eq!(b.1, c.1);
        if i != 0 {
            println!("{},{},{},{}", cases.len() * 10000, a.0, b.0, c.0)
        }
    }
}
