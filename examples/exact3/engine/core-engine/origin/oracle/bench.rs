include!("abi/origin.rs");
use std::{hint::black_box, time::Instant};

struct Host {
    platform_dark: bool,
}
struct Engine {
    host: Host,
}
include!("dark.in");

fn sample(k: bool, input: &[bool]) -> (u128, usize) {
    let mut engine = Engine {
        host: Host {
            platform_dark: false,
        },
    };
    let start = Instant::now();
    let mut sum = 0;
    for _ in 0..1024 {
        for &dark in input {
            let changed = if k {
                ce_set_platform_dark(black_box(&mut engine.host.platform_dark), dark).unwrap()
            } else {
                black_box(&mut engine).set_platform_dark(dark)
            };
            sum += changed as usize;
        }
    }
    (start.elapsed().as_nanos(), black_box(sum))
}

fn main() {
    let mut input = [false; 1024];
    let mut seed = 375u32;
    for bit in &mut input {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        *bit = seed & 0x10000 != 0;
    }
    println!("appearance_updates,rust_ns,k_ns,changes");
    for i in 0..8 {
        let a = sample(i % 2 == 0, &input);
        let b = sample(i % 2 != 0, &input);
        assert_eq!(a.1, b.1);
        let (r, k) = if i % 2 == 0 { (b, a) } else { (a, b) };
        if i > 0 {
            println!("{},{},{},{}", input.len() * 1024, r.0, k.0, r.1);
        }
    }
}
