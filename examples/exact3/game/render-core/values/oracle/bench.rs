use exact_game_core::{
    math::{Pose, Vec3},
    Camera, Lens,
};
use exact_game_render_core::ViewMath;
use std::{hint::black_box, time::Instant};
mod k {
    include!("abi/unit.rs");
}

// Flat Rust control with the same input, output, guards and arithmetic
// for the plain (non-pair) projection used by this workload.
#[inline(never)]
fn flat(m: &[u32], q: &[u32], dst: &mut [u32]) -> u32 {
    if m.len() < 26 || q.len() < 9 || dst.len() < 6 || q[8] != 0 || q[7] > 1 || m[25] > 1 {
        return 2;
    }
    let f = f32::from_bits;
    let clip =
        |r: usize| f(m[r]) * f(q[0]) + f(m[r + 4]) * f(q[1]) + f(m[r + 8]) * f(q[2]) + f(m[r + 12]);
    let w = clip(3);
    if w <= 0. {
        return 1;
    }
    dst[0] = (m[16] as f32 + (clip(0) / w * 0.5 + 0.5) * m[18] as f32).to_bits();
    dst[1] = (m[17] as f32 + (0.5 - clip(1) / w * 0.5) * m[19] as f32).to_bits();
    dst[2] = (clip(2) / w).to_bits();
    0
}

fn project(mode: usize) -> (u128, u64) {
    let view = ViewMath::of(
        &Camera::new(Pose::IDENTITY, Lens::perspective(1., 0.1)),
        [800, 600],
    );
    let mut m = [0; 26];
    m[..16].copy_from_slice(&view.matrix().map(f32::to_bits));
    m[16..20].copy_from_slice(&view.viewport());
    let mut dst = [0; 6];
    let mut sum = 0u64;
    let start = Instant::now();
    for i in 0..200000 {
        let p = black_box(Vec3::new(
            (i % 97) as f32,
            (i % 13) as f32,
            -((i % 71 + 1) as f32),
        ));
        let output = if mode == 0 || mode == 3 {
            black_box(&view).project(p).unwrap().map(f32::to_bits)
        } else {
            let query = [
                p.x.to_bits(),
                p.y.to_bits(),
                p.z.to_bits(),
                0,
                0,
                0,
                1f32.to_bits(),
                0,
                0,
            ];
            let status = if mode == 1 {
                k::rc_view_project(black_box(&m), &query, &mut dst).unwrap()
            } else {
                flat(black_box(&m), &query, &mut dst)
            };
            assert_eq!(status, 0);
            [dst[0], dst[1], dst[2]]
        };
        for n in output {
            sum += u64::from(n)
        }
    }
    (start.elapsed().as_nanos(), sum)
}

fn main() {
    println!("pair,first,rust_ns,k_ns,flat_ns,repeat_ns,checksum,rust_view_bytes,flat_view_bytes,query_bytes,output_bytes");
    for i in 0..25 {
        let mut samples = [(0, 0); 4];
        for j in 0..4 {
            let mode = (i + j) % 4;
            samples[mode] = project(mode);
        }
        let checksum = samples[0].1;
        assert!(samples.iter().all(|x| x.1 == checksum));
        if i >= 4 {
            let [a, b, c, d] = samples.map(|x| x.0);
            println!(
                "{},{},{a},{b},{c},{d},{checksum},{},{},{},{}",
                i - 4,
                i % 4,
                size_of::<ViewMath>(),
                size_of::<[u32; 26]>(),
                size_of::<[u32; 9]>(),
                size_of::<[u32; 6]>()
            );
        }
    }
}
