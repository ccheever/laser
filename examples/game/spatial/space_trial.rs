//! The public boxes and complete script use the workspace library.
//! Include each arm's own shape source to reach the private arithmetic.
use exact_game_core::math::{Pose, Quat, Vec3};
use exact_game_spatial::{Aabb, Round};
use std::{hint::black_box, time::Instant};

#[path = "../tests/common/script.rs"]
mod script;
#[allow(dead_code)]
mod search {
    pub const SLACK: f64 = 1.0 / (1u64 << 40) as f64;
}
#[allow(dead_code)]
#[path = "../src/shape.rs"]
mod shape;

#[derive(Clone, Copy)]
struct Case {
    pose: Pose,
    matrix: [[f32; 4]; 4],
    origin: [f64; 3],
    direction: [f64; 3],
    value: f64,
}

fn cases() -> Vec<Case> {
    let mut z = 0x7330012345u64;
    (0..1024)
        .map(|i| {
            z = z
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let x = (z as i32) as f32 / 2147483648.0;
            let y = ((z >> 32) as i32) as f32 / 2147483648.0;
            let value = f64::from_bits((200 + (z >> 52) % 1600) << 52 | (z >> 12));
            let pose = Pose {
                translation: Vec3::new(x, y, 0.5),
                rotation: Quat::from_axis_angle(Vec3::Z, y * 3.0),
                scale: Vec3::new(x * 2.0, 1.25, 0.5),
            };
            let matrix = [
                [x, y, 0.0, 0.0],
                [y, 0.25, 0.0, 0.0],
                [0.0, x, 1.0, 0.0],
                [x, y, 1.0, 1.0],
            ];
            let origin = [x as f64 * 2.0, y as f64 * 3.0, -2.0];
            let direction = [if i % 5 == 0 { 0.0 } else { y as f64 }, x as f64, 1.0];
            Case {
                pose,
                matrix,
                origin,
                direction,
                value,
            }
        })
        .collect()
}

fn main() {
    let name = std::env::args().nth(1).unwrap();
    let mut repeats = std::env::args()
        .nth(2)
        .map_or(1, |s| s.parse::<usize>().unwrap());
    if name == "swarm_long" {
        repeats *= 8;
    }
    let mut input = cases();
    if name.ends_with("_shuffled") {
        let mut seed = 1234u64;
        for i in (1..input.len()).rev() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            input.swap(i, (seed >> 32) as usize % (i + 1));
        }
    }
    let half = Vec3::new(0.125, 1.0, 0.25);
    let offset = Vec3::new(0.125, -0.25, 0.0);
    let mut h = 0xcbf29ce484222325u64;
    let mut mix = |x: u64| {
        h = (h ^ x).wrapping_mul(0x100000001b3);
    };
    let begin = Instant::now();
    for _ in 0..repeats {
        match name.trim_end_matches("_shuffled") {
            "root" => {
                for i in 0..1_000_000 {
                    mix(shape::root(black_box(input[i & 1023].value)).to_bits());
                }
            }
            "place" => {
                for i in 0..250_000 {
                    let c = black_box(&input[i & 1023]);
                    let m = if i & 1 == 0 { Some(&c.matrix) } else { None };
                    let b = Aabb::placed(&c.pose, m, offset, half, Round::Outward);
                    for v in [b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z] {
                        mix(u64::from(v.to_bits()));
                    }
                }
            }
            "reach" => {
                for i in 0..500_000 {
                    let c = black_box(&input[i & 1023]);
                    let (near, far) =
                        shape::reach(black_box(&[-1.0; 3]), black_box(&[1.0; 3]), c.origin, false);
                    mix(near.to_bits());
                    mix(far.to_bits());
                }
            }
            "clip" => {
                for i in 0..500_000 {
                    let c = black_box(&input[i & 1023]);
                    if let Some((t, u, face)) = shape::clip(
                        black_box([-1.0; 3]),
                        black_box([1.0; 3]),
                        c.origin,
                        c.direction,
                        7.0,
                    ) {
                        mix(t.to_bits());
                        mix(u.to_bits());
                        mix(face.unwrap_or(3) as u64);
                    } else {
                        mix(4);
                    }
                }
            }
            "swarm" | "swarm_long" => {
                let answer = script::digest();
                assert_eq!(answer, 0xb694_20f9_27aa_4289);
                mix(answer);
            }
            _ => panic!("unknown spatial trial"),
        }
    }
    println!("{} {h:016x}", begin.elapsed().as_nanos());
}
