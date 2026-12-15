extern crate alloc;
use exact_core::{codec::WireKind, keyed::Scalar, CoreFault};
use port as k;
#[path = "adapter/json.rs"]
mod candidate;
use exact_core_http::Tokens;
use std::{hint::black_box, time::Instant};
fn sample(k: bool) -> u128 {
    let s = br#""\uD83D\uDE80\n\"\\""#;
    let start = Instant::now();
    for _ in 0..20000 {
        let bytes = black_box(s).iter().copied();
        let mut out = String::with_capacity(16);
        if k {
            candidate::Tokens::new(bytes, 100)
                .string(|chunk| {
                    out.push_str(chunk);
                    Ok(())
                })
                .unwrap()
        } else {
            Tokens::new(bytes, 100)
                .string(|s| {
                    out.push_str(s);
                    Ok(())
                })
                .unwrap()
        }
        assert_eq!(black_box(out.as_str()), "🚀\n\"\\");
    }
    start.elapsed().as_nanos()
}
fn main() {
    println!("round,rust_ns,k_ns,control_ns");
    for i in 0..17 {
        let (a, b) = if i % 2 == 0 {
            (sample(false), sample(true))
        } else {
            let b = sample(true);
            (sample(false), b)
        };
        let c = sample(false);
        if i >= 2 {
            println!("{i},{a},{b},{c}")
        }
    }
}
