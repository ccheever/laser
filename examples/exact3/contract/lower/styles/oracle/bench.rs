use std::hint::black_box;
use std::time::Instant;

mod k {
    include!(concat!(env!("K_ABI"), "/catalog.rs"));
}
include!("words.rs");

fn rust(text: &str, dst: &mut [u32]) -> usize {
    let parts = words(text);
    for (i, part) in parts.iter().enumerate() {
        let start = (part.as_ptr() as usize - text.as_ptr() as usize) as u32;
        dst[2 * i] = start;
        dst[2 * i + 1] = start + part.len() as u32;
    }
    parts.len()
}

fn laser(text: &str, dst: &mut [u32]) -> usize {
    k::cl_styles_words(text.as_bytes(), true, dst).unwrap() as usize
}

fn timed(names: &[&str], split: fn(&str, &mut [u32]) -> usize) -> (u128, u64) {
    let split = black_box(split);
    let mut dst = [0; 256];
    let mut h = 0u64;
    let start = Instant::now();
    for _ in 0..8192 {
        for name in names {
            let n = split(black_box(name), &mut dst);
            h = h.rotate_left(7) ^ n as u64;
            for &b in &dst[..2 * n] {
                h = h.wrapping_mul(257).wrapping_add(b as u64);
            }
        }
    }
    (start.elapsed().as_nanos(), h)
}

fn main() {
    let mut names: Vec<_> = include_str!("fixtures.txt").lines().collect();
    names.extend([
        "",
        "2px solid light-dark(#a, #b)",
        "x\u{2003}y\u{a0}z",
        "a ) b ( c",
        "(( x ) y ) z",
    ]);
    for name in &names {
        let mut a = [0; 256];
        let mut b = [0; 256];
        assert_eq!(rust(name, &mut a), laser(name, &mut b));
        assert_eq!(a, b);
    }
    println!("workload,pair,rust_ns,candidate_ns,checksum");
    for (label, candidate) in [
        ("atom_words", laser as fn(&str, &mut [u32]) -> usize),
        ("rust_control", rust),
    ] {
        for i in 0..12 {
            let (a, b) = if i % 2 == 0 {
                (timed(&names, rust), timed(&names, candidate))
            } else {
                let b = timed(&names, candidate);
                (timed(&names, rust), b)
            };
            assert_eq!(a.1, b.1);
            println!("{label},{i},{},{},{}", a.0, b.0, a.1);
        }
    }
}
