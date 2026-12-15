use std::{hint::black_box, time::Instant};
include!(env!("K_BINDINGS"));
include!("vectors.rs");
fn sample(k: bool) -> (u128, u32) {
    let t = Instant::now();
    let mut n = 0;
    for _ in 0..50000 {
        for &op in black_box(&OPS) {
            let mask = if k {
                efs_required(op as u32).unwrap()
            } else {
                let (r, w) = op.required();
                r as u32 + 2 * w as u32
            };
            n += black_box(mask);
        }
    }
    (t.elapsed().as_nanos(), n)
}
fn main() {
    println!("required 950000 operations per sample, Rust_ns K_ns RSS_KiB");
    for i in 0..10 {
        let a = sample(i % 2 == 0);
        let b = sample(i % 2 != 0);
        assert_eq!(a.1, b.1);
        let rss = std::fs::read_to_string("/proc/self/status").unwrap();
        let peak = rss
            .split("VmHWM:")
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap();
        if i > 0 {
            let (r, k) = if i % 2 == 0 { (b, a) } else { (a, b) };
            println!("{} {} {peak}", r.0, k.0);
        }
    }
}
