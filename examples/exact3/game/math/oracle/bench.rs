// One seeded stream, two separate processes. Consume every coordinate.
use exact_game_math::{Pose, Quat, Vec3};
use std::{hint::black_box, time::Instant};
include!(concat!(env!("O"), "/native/math.rs"));

fn run<const K: bool>() -> u64 {
    let mut seed = 0x1932ac57u32;
    let mut digest = 0u64;
    for _ in 0..1_000_000 {
        let mut draw = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed as i32 as f32) * (1. / 268435456.)
        };
        let [angle, x, y, z] = black_box([draw(), draw(), draw(), draw()]);
        let coords = if K {
            use ffi::{GMPose, GMV3};
            let p = GMPose {
                t: GMV3 {
                    x: 1.,
                    y: -2.,
                    z: 0.75,
                },
                q: ffi::gm_axis(
                    GMV3 {
                        x: 0.,
                        y: 0.,
                        z: 1.,
                    },
                    angle,
                )
                .unwrap(),
                s: GMV3 {
                    x: 0.5,
                    y: 3.,
                    z: 1.,
                },
            };
            let v = ffi::gm_transform(&p, GMV3 { x, y, z }).unwrap();
            [v.x, v.y, v.z]
        } else {
            let p = Pose {
                translation: Vec3::new(1., -2., 0.75),
                rotation: Quat::from_axis_angle(Vec3::Z, angle),
                scale: Vec3::new(0.5, 3., 1.),
            };
            let v = p.transform(Vec3::new(x, y, z));
            [v.x, v.y, v.z]
        };
        for v in black_box(coords) {
            digest = digest.rotate_left(11) ^ u64::from(v.to_bits());
        }
    }
    digest
}

fn main() {
    let arm = std::env::args().nth(1).unwrap();
    let start = Instant::now();
    let digest = match arm.as_str() {
        "k" => run::<true>(),
        "rust" => run::<false>(),
        _ => unreachable!(),
    };
    println!(
        "axis_pose_transform {arm} 1000000 {} ns {digest:016x}",
        start.elapsed().as_nanos()
    );
}
