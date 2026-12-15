mod reference {
    include!("reference.rs");
}
include!("clock.rs");
use std::{hint::black_box, time::Instant};

#[inline(never)]
fn rust(x: f64, y: f64) -> f64 {
    reference::clamp_clock(x, y)
}

fn time(f: fn(f64, f64) -> f64, inputs: &[(f64, f64)]) -> (u128, u64) {
    let f = black_box(f);
    let start = Instant::now();
    let mut check = 0_u64;
    for _ in 0..8192 {
        for &(sample, floor) in inputs {
            check = check
                .rotate_left(5)
                .wrapping_add(f(sample, floor).to_bits());
        }
    }
    (start.elapsed().as_nanos(), check)
}

fn main() {
    let mut inputs = vec![];
    for x in cases() {
        for y in [0., 10.] {
            inputs.push((x, y));
        }
    }
    let mut seed = 97409_u64;
    for _ in 0..32 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        inputs.push((f64::from_bits(seed), (seed % 57) as f64));
    }
    for &(x, y) in &inputs {
        let bits = |x: f64| {
            if x.is_nan() {
                0x7ff8000000000000
            } else {
                x.to_bits()
            }
        };
        let result = bits(rust(x, y));
        assert_eq!(result, bits(ce_clamp_clock(x, y).unwrap()));
        println!("{:x} {:x} {:x}", x.to_bits(), y.to_bits(), result);
    }
    if std::env::args().nth(1).is_some() {
        let k = |x, y| ce_clamp_clock(x, y).unwrap();
        eprintln!(
            "clamp {} calls, {} input bytes, zero kernel heap bytes",
            inputs.len() * 8192,
            std::mem::size_of_val(&inputs[..])
        );
        for i in 0..10 {
            let (r, l) = if i % 2 == 0 {
                (time(rust, &inputs), time(k, &inputs))
            } else {
                let l = time(k, &inputs);
                (time(rust, &inputs), l)
            };
            let noise = time(rust, &inputs);
            assert_eq!(r.1, l.1);
            assert_eq!(r.1, noise.1);
            eprintln!("Rust {} K {} Rust control {} ns", r.0, l.0, noise.0);
        }
    }
}
