#![allow(dead_code, unused_variables, unexpected_cfgs)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
mod k {
    include!("abi/unit.rs");
}
use std::{hint::black_box, time::Instant};
#[inline(never)]
fn flat(f: &[u8], at: usize, named: bool, seeded: bool) -> u32 {
    let Some(&mode) = f.get(at) else { return 8 };
    if mode == 0 {
        return 0;
    }
    let load = mode == 1 && (seeded || f[..at].iter().any(|&v| v != 0));
    let store = named || seeded || f[at + 1..].iter().copied().find(|&v| v != 0) == Some(1);
    1 + 2 * load as u32 + 4 * store as u32
}
fn run(arm: usize) -> (u128, u64) {
    let sets: Vec<_> = (0..243u32)
        .map(|n| {
            let flags: [u8; 5] = std::array::from_fn(|i| ((n / 3u32.pow(i as u32)) % 3) as u8);
            let source = if n & 1 != 0 {
                PassTarget::Depth(1, [2, 2])
            } else {
                PassTarget::View
            };
            (source, flags.map(|f| pass(f as u32, source)), flags)
        })
        .collect();
    let start = Instant::now();
    let mut digest = 0u64;
    for i in 0..262144 {
        let (source, passes, flags) = black_box(&sets[i % sets.len()]);
        let at = black_box(i % 5);
        let seeded = black_box(i % 7 == 0);
        let named = matches!(source, PassTarget::Depth(..));
        let out = match arm {
            0 => depth_ops(passes, at, *source, |_, p| p.target, seeded).map_or(0, |(l, k)| {
                1 + 2 * matches!(l, DepthLoad::Load) as u32 + 4 * (k == Keep::Store) as u32
            }),
            1 => k::rc_depth_ops(flags, at as u32, named, seeded).unwrap(),
            _ => flat(flags, at, named, seeded),
        };
        digest = digest.wrapping_mul(31).wrapping_add(black_box(out as u64))
    }
    (start.elapsed().as_nanos(), digest)
}
fn row(_: &str, _: Vec<u32>) { unreachable!() }
fn main() {
    println!("sample,first,rust_ns,k_ns,flat_ns,digest");
    for i in 0..24 {
        let mut result = [(0, 0); 3];
        for j in 0..3 {
            let arm = (i + j) % 3;
            result[arm] = run(arm)
        }
        let [a, b, c] = result;
        assert_eq!(a.1, b.1);
        assert_eq!(a.1, c.1);
        if i >= 3 {
            println!("{},{},{},{},{},{}", i - 3, i % 3, a.0, b.0, c.0, a.1)
        }
    }
}
