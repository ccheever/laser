#![allow(dead_code, unused_variables, unexpected_cfgs)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
mod k {
    include!("abi/unit.rs");
}
use std::{hint::black_box, time::Instant};

#[inline(never)]
fn flat(m: &[u32], ends: &[u32], phase: u32) -> u64 {
    if m.len() != 16 || ends.len() != 6 {
        return u64::MAX;
    }
    let f = |i: usize| f32::from_bits(ends[i]);
    let p = |i: usize| Vec3::new(f(i), f(i + 1), f(i + 2));
    let to = |translation| Pose {
        translation,
        ..Pose::IDENTITY
    };
    let matrix = <&[u32; 16]>::try_from(m).unwrap().map(f32::from_bits);
    let (key, moving) = depth_key(&matrix, to(p(0)), to(p(3)), f32::from_bits(phase));
    (key as u64) | ((moving as u64) << 32)
}
fn run(arm: usize) -> (u128, u64) {
    let m = [
        1.0f32, 0., 1.5, 0., 0., 1., -0.25, 0., 0., 0., 1., 0.5, 0., 0., 0., 1.,
    ];
    let rows: Vec<_> = (0..512)
        .map(|i| {
            let z = i as f32 * 0.25 - 64.;
            let a = Vec3::new(0., -1., z);
            let b = if i % 3 == 0 { a } else { Vec3::new(1., 2., -z) };
            let to = |translation| Pose {
                translation,
                ..Pose::IDENTITY
            };
            (
                to(a),
                to(b),
                [a.x, a.y, a.z, b.x, b.y, b.z].map(f32::to_bits),
            )
        })
        .collect();
    let words = m.map(f32::to_bits);
    let start = Instant::now();
    let mut digest = 0u64;
    for i in 0..262144 {
        let (a, b, ends) = &rows[i % 512];
        let phase = black_box(if i % 2 == 0 { 1.0f32 } else { 0.375 });
        let key = match arm {
            0 => {
                let (key, moving) = depth_key(black_box(&m), black_box(*a), black_box(*b), phase);
                key as u64 | ((moving as u64) << 32)
            }
            1 => k::rc_blended_depth(black_box(&words), black_box(ends), phase.to_bits()).unwrap(),
            _ => flat(black_box(&words), black_box(ends), phase.to_bits()),
        };
        digest = digest.wrapping_mul(31).wrapping_add(black_box(key));
    }
    (start.elapsed().as_nanos(), digest)
}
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
