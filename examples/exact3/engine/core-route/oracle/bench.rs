mod fixture;
#[path = "adapter/wire.rs"]
mod wire;
use std::{hint::black_box, time::Instant};
fn sample(p: &exact_plan::Plan, k: bool) -> u128 {
    let start = Instant::now();
    for _ in 0..2000 {
        let raw = black_box("/products?category=a%2bb");
        let result = if k {
            let plan = wire::Wire::plan(black_box(p)).unwrap();
            let mut a = vec![0; plan.0.len() + 4096 + raw.len() * 16];
            let s = port::cr_canonical(&plan.0, raw.as_bytes(), 0, b"", &mut a).unwrap() as usize;
            assert_eq!((a[1], a[2]), (0, 0));
            String::from_utf8(
                a[s + 1..s + 1 + a[s] as usize]
                    .iter()
                    .map(|&b| b as u8)
                    .collect(),
            )
            .unwrap()
        } else {
            exact_core_route::canonical_url(black_box(p), Some(raw)).unwrap()
        };
        assert_eq!(black_box(result), "/products?category=a%2Bb");
    }
    start.elapsed().as_nanos()
}
fn main() {
    let b = fixture::fixture();
    let p = b.plan();
    println!("round,rust_ns,k_ns,control_ns");
    for i in 0..17 {
        let (r, k) = if i % 2 == 0 {
            (sample(p, false), sample(p, true))
        } else {
            let k = sample(p, true);
            (sample(p, false), k)
        };
        let control = sample(p, false);
        if i >= 2 {
            println!("{i},{r},{k},{control}")
        }
    }
}
