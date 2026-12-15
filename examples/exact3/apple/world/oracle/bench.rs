use exact_apple_world::AppleClocks;
use std::{hint::black_box, time::Instant};
#[path="bindings/mod.rs"]
mod k;
fn main() {
    let c = AppleClocks::new();
    let xs: [f64; 1024] = std::array::from_fn(|i| (i as f64 + 1.) / 60.);
    for pair in 0..9 {
        let mut ns = [0u128; 2];
        let mut sums = [0u64; 2];
        for order in 0..2 {
            let side = (pair + order) % 2;
            let start = Instant::now();
            let mut sum = 0u64;
            for _ in 0..1024 {
                for &x in black_box(&xs) {
                    let v = if side == 0 { c.event_time(x).0 } else {
                        let t = k::aw_event(x.to_bits()).unwrap();
                        assert!(t.valid);
                        t.ns
                    };
                    sum = sum.wrapping_add(v);
                }
            }
            ns[side] = start.elapsed().as_nanos();
            sums[side] = black_box(sum);
        }
        assert_eq!(sums[0], sums[1]);
        println!("{pair} {} {} {}", ns[0], ns[1], sums[0]);
    }
}
