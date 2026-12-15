use exact_core_engine::inset_rgba;
use std::hint::black_box;
use std::time::Instant;

mod k {
    include!(env!("CE_BINDINGS"));
}

fn vectors() {
    // The test passes a light/dark pair to border::paint. Probe both
    // colours in each orientation as well as replaying paint itself.
    let test = include_str!(concat!(
        env!("RUST_TREE"),
        "/engine/core-engine/src/border.rs"
    ));
    let pair = test
        .split_once("border.colours[3] = (")
        .unwrap()
        .1
        .split_once(')')
        .unwrap()
        .0;
    let mut cases: Vec<u32> = pair
        .split(", ")
        .map(|s| u32::from_str_radix(s.trim_start_matches("0x"), 16).unwrap())
        .collect();
    for x in [
        0, 1, 10, 11, 31, 32, 33, 84, 85, 170, 171, 234, 235, 236, 254, 255,
    ] {
        cases.push(x * 0x01010100 | x);
    }
    cases.extend([
        0xff0000ff, 0x00ff00fe, 0x0000ff7f, 0xeeeeeeff, 0x000000ff, 0xffffff00,
    ]);
    cases.extend([0x202020ff, 0x1c2121ff, 0xebebebff, 0xbdff5aff]);
    let mut seed = 0xa96040c1u32;
    for _ in 0..104 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push(seed);
    }
    for rgba in cases {
        for shadowed in [false, true] {
            println!("{rgba:08x}\t{shadowed}\t{:08x}", inset_rgba(rgba, shadowed));
        }
    }
}

fn exhaustive() {
    for rgb in 0..1 << 24 {
        let rgba = (rgb << 8) | (rgb & 255);
        for shadow in [true, false] {
            let actual = k::ce_inset_rgba(rgba, shadow).unwrap();
            assert_eq!(
                actual,
                inset_rgba(rgba, shadow),
                "{rgba:08x} shadow={shadow}"
            );
        }
    }
    println!("33554432 comparisons");
}

fn sample(k_path: bool) -> (u128, u64) {
    let now = Instant::now();
    let mut sum = 0u64;
    let mut rgba = 0xb16203ffu32;
    for i in 0..500_000 {
        rgba = rgba.wrapping_mul(1664525).wrapping_add(1013904223);
        let shade = i & 1 == 1;
        let result = if k_path {
            k::ce_inset_rgba(black_box(rgba), shade).unwrap()
        } else {
            inset_rgba(black_box(rgba), shade)
        };
        sum += u64::from(black_box(result));
    }
    (now.elapsed().as_nanos(), sum)
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("bench") => {
            println!("pair\trust_ns\tk_ns\tchecksum");
            for i in 0..10 {
                let (mut rust, mut laser) = (sample(i % 2 == 1), sample(i % 2 == 0));
                if i % 2 == 1 {
                    std::mem::swap(&mut rust, &mut laser);
                }
                assert_eq!(rust.1, laser.1);
                if i != 0 {
                    println!("{i}\t{}\t{}\t{}", rust.0, laser.0, rust.1);
                }
            }
        }
        Some("exhaustive") => exhaustive(),
        _ => vectors(),
    }
}
