use exact_game_core::math::{Pose, Quat, Vec3};
use exact_game_physics_sources::{rigid::Window, windows, SourceMotion as Motion};
use std::{hint::black_box, time::Instant};
#[path = "abi/ps.rs"]
mod k;
#[link(name = "ps", kind = "static")]
unsafe extern "C" {}
fn v(a: &[u32]) -> Vec3 {
    Vec3::new(
        f32::from_bits(a[0]),
        f32::from_bits(a[1]),
        f32::from_bits(a[2]),
    )
}
fn pose(a: &[u32]) -> Pose {
    let [x, y, z, w] = std::array::from_fn(|i| f32::from_bits(a[3 + i]));
    Pose {
        translation: v(a),
        rotation: Quat { x, y, z, w },
        scale: v(&a[7..]),
    }
}
fn rust(a: &[u32], dst: &mut [u32; 12]) -> usize {
    let previous = pose(&a[2..]);
    let current = pose(&a[12..]);
    let m = match a[0] {
        0 => Motion::Fixed,
        1 => Motion::Advance { previous, current },
        _ => Motion::Jump {
            previous: (a[0] == 2).then_some(previous),
            current,
        },
    };
    let mut n = 0;
    windows(
        Window {
            min: v(&a[22..]),
            max: v(&a[25..]),
        },
        m,
        a[1] != 0,
        |b| {
            let (l, h) = (b.min, b.max);
            dst[n..n + 6].copy_from_slice(&[l.x, l.y, l.z, h.x, h.y, h.z].map(f32::to_bits));
            n += 6;
        },
    );
    n
}
fn main() {
    let bytes = include_bytes!("windows.bin");
    let words: Vec<_> = bytes
        .chunks_exact(4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
        .collect();
    let mut cases = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let n = words[i + 1] as usize;
        let m = words[i + 2] as usize;
        if words[i] == 0 {
            cases.push(&words[i + 3..i + 3 + n]);
        }
        i += 3 + n + m;
    }
    let run = |use_k| {
        let start = Instant::now();
        let mut digest = 0u64;
        for _ in 0..200 {
            for &a in &cases {
                let mut dst = [0; 12];
                let n = if use_k {
                    k::ps_bounds(0, black_box(a), &mut dst).unwrap() as usize
                } else {
                    rust(black_box(a), &mut dst)
                };
                for &b in &dst[..n] {
                    let bits = if f32::from_bits(b).is_nan() { f32::NAN.to_bits() } else { b };
                    digest = digest.rotate_left(7) ^ u64::from(bits);
                }
            }
        }
        (start.elapsed().as_nanos(), black_box(digest))
    };
    println!(
        "motion windows, {} calls/sample, 112 input and 48 output bytes per call",
        cases.len() * 200
    );
    for i in 0..9 {
        let (r, k) = if i % 2 == 0 {
            (run(false), run(true))
        } else {
            let k = run(true);
            (run(false), k)
        };
        assert_eq!(r.1, k.1);
        println!("rust_ns={} k_ns={} digest={}", r.0, k.0, r.1);
    }
}
