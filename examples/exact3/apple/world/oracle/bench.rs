use exact_apple_world::AppleClocks;
use std::{hint::black_box, time::Instant};
#[path="bindings/mod.rs"]
mod k;
fn main() {
    let c = AppleClocks::new();
    let xs: [f64; 1024] = std::array::from_fn(|i| (i as f64 + 1.) / 60.);
    // The memory probe runs this same loop in separate, single-arm processes.
    let selected = std::env::args().nth(1).map(|arg| match arg.as_str() {
        "rust" => 0,
        "k" => 1,
        _ => panic!("expected rust or k"),
    });
    for pair in 0..9 {
        let mut ns = [0u128; 2];
        let mut sums = [0u64; 2];
        for order in 0..2 {
            let side = (pair + order) % 2;
            if selected.is_some_and(|which| which != side) { continue; }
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
        if let Some(side) = selected {
            println!("{}", sums[side]);
            continue;
        }
        assert_eq!(sums[0], sums[1]);
        println!("{pair} {} {} {}", ns[0], ns[1], sums[0]);
    }
}
