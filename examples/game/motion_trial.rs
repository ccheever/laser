//! Exact same entry points and argument stream for all three arms.
use exact_game_core::math::sin_cos;
use exact_game_drift::{run, Args};
use std::hint::black_box;
use std::time::Instant;

fn canonical(x: f32) -> u32 {
    if x.is_nan() {
        0x7fc00000
    } else {
        x.to_bits()
    }
}

fn main() {
    let name = std::env::args().nth(1).unwrap();
    let mut h = 0u64;
    let begin = Instant::now();
    match name.as_str() {
        "ordinary" | "wide" => {
            let wide = name == "wide";
            let mut seed = 0x0badbeefu32;
            for _ in 0..1_000_000 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let x = if wide {
                    f32::from_bits(seed)
                } else {
                    (seed as i32) as f32 / 134217728.0
                };
                let (s, c) = sin_cos(black_box(x));
                h = h.rotate_left(7) ^ ((canonical(s) as u64) << 32) ^ canonical(c) as u64;
            }
        }
        "pinned" => {
            for _ in 0..32 {
                let d = run(black_box(&Args::default()), 600);
                assert_eq!(d, 0x7efc745c7cd2ed23);
                h = h.wrapping_add(d);
            }
        }
        "dense" => {
            let args = Args {
                bodies: 512,
                movers: 1,
                drifters: 2,
                ..Default::default()
            };
            for _ in 0..8 {
                let d = run(black_box(&args), 120);
                assert_eq!(d, 0xb75d5a9e1d93efea);
                h = h.wrapping_add(d);
            }
        }
        _ => panic!("unknown workload"),
    }
    println!("{} {h:016x}", begin.elapsed().as_nanos());
}
