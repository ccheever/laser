use exact_plan_analysis::page::Page;
use std::hint::black_box;
include!(concat!(env!("TMPDIR"), "/analysis/pageabi/page.rs"));
fn sample(k: bool) -> (u128, u32) {
    let start = std::time::Instant::now();
    let mut total = 0;
    for i in 0..1_000_000u32 {
        let b = black_box(i.wrapping_mul(2654435761));
        total += black_box(if k {
            pa_background(b).unwrap()
        } else {
            Page::from_bits(b).in_background()
        }) as u32;
    }
    (start.elapsed().as_nanos(), total)
}
fn main() {
    println!("pair,rust_ns,k_ns,count");
    for i in 0..11 {
        let a = sample(i % 2 == 1);
        let b = sample(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        assert_eq!(r.1, k.1);
        println!("{i},{},{},{}", r.0, k.0, r.1);
    }
}
