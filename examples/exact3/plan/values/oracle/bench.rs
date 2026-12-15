use exact_plan::page::Page;
use std::{hint::black_box, time::Instant};
mod k {
    include!(env!("PLAN_BINDINGS"));
}
fn main() {
    let mut words = [0u32; 1024];
    let mut state = 42u32;
    for w in &mut words {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        *w = state;
    }
    let measure = |laser: bool| {
        let mut yes = 0;
        let start = Instant::now();
        for _ in 0..256 {
            for &w in &words {
                let bits = black_box(w);
                let b = if laser {
                    k::plan_values_background(bits).unwrap()
                } else {
                    Page::from_bits(bits).in_background()
                };
                yes += black_box(b) as u32;
            }
        }
        (start.elapsed().as_nanos(), yes)
    };
    assert_eq!(measure(false).1, measure(true).1);
    println!("pair,rust_ns,k_ns,rust_control_ns");
    for i in 0..15 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
        assert_eq!(r.1, k.1);
        println!("{i},{},{},{}", r.0, k.0, measure(false).0);
    }
}
