//! Build as an example of Drift in each workspace. "diff" writes full results.
use exact_game_core::math::{Lerp, Pose, Quat, Vec2, Vec3};
use exact_game_drift::{run, Args};
use std::hint::black_box;
use std::io::{self, Write};
use std::time::Instant;

fn point(i: u32) -> Vec3 {
    let x = (i.wrapping_mul(0x9e3779b9) as i32) as f32 / 2147483648.0;
    let y = (i.wrapping_mul(0x85ebca6b) as i32) as f32 / 2147483648.0;
    Vec3::new(x, y, x - y)
}

fn vector(v: Vec3) -> [f32; 3] {
    [v.x, v.y, v.z]
}

fn quat(q: Quat) -> [f32; 4] {
    [q.x, q.y, q.z, q.w]
}

fn pose(p: Pose) -> [f32; 10] {
    let [x, y, z] = vector(p.translation);
    let [a, b, c, d] = quat(p.rotation);
    let [u, v, w] = vector(p.scale);
    [x, y, z, a, b, c, d, u, v, w]
}

fn sample(i: u32) -> Pose {
    let v = point(i);
    Pose {
        translation: v,
        scale: Vec3::new(1.25, 0.5, 1.0),
        rotation: Quat {
            x: v.x,
            y: v.y,
            z: v.z,
            w: 1.0,
        }
        .unit(),
    }
}

fn differential() {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let edge = [
        0, 0x80000000, 1, 0x007fffff, 0x00800000, 0x7f800000, 0xff800000, 0x7fc00001, 0x7f800001,
        0x7f7fffff, 0xff7fffff, 0x3f800000,
    ];
    let mut seed = 103707u32;
    for i in 0..65_536u32 {
        let mut value = |j: usize| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let bits = if i < 144 {
                edge[((i as usize / (1 + j)) + j) % edge.len()]
            } else {
                seed
            };
            f32::from_bits(bits)
        };
        let t = Vec3::new(value(0), value(1), value(2));
        let q = Quat {
            x: value(3),
            y: value(4),
            z: value(5),
            w: value(6),
        };
        let a = Pose {
            translation: t,
            rotation: q,
            scale: point(i),
        };
        let b = sample(i + 1);
        let phase = (i % 17) as f32 / 16.0;
        let mut emit = |xs: &[f32]| {
            for x in xs {
                let bits = if x.is_nan() { 0x7fc00000 } else { x.to_bits() };
                out.write_all(&bits.to_le_bytes()).unwrap();
            }
        };
        emit(&pose(a.admitted()));
        emit(&pose(a.compose(b)));
        emit(&pose(Pose::between(a, b, phase, i % 11 == 0)));
        emit(&pose(Pose::between_unsigned(a, b, phase, false)));
        emit(&pose(a.lerp(b, phase)));
        emit(&vector(q.rotate(t)));
        emit(&vector(t.cross(b.translation)));
        emit(&quat(Quat::from_columns(t, b.translation, b.scale)));
        emit(&quat(q.inverse()));
        let v = Vec2::new(t.x, t.y).rotate(phase);
        emit(&[
            v.x,
            v.y,
            q.dot(b.rotation),
            q.length(),
            t.length(),
            t.dot(b.scale),
        ]);
        let color = (i as u8).lerp((i >> 8) as u8, phase);
        out.write_all(&[a.admission_keeps_bits() as u8, color])
            .unwrap();
    }
    out.flush().unwrap();
}

fn main() {
    let name = std::env::args().nth(1).unwrap();
    if name == "diff" {
        return differential();
    }
    let begin = Instant::now();
    let mut digest = 0u64;
    match name.as_str() {
        "vector" => {
            let q = black_box(sample(3).rotation);
            for i in 0..500_000 {
                let v = black_box(q.rotate(black_box(point(i))).normalize_or_zero());
                digest = digest.rotate_left(5) ^ v.x.to_bits() as u64;
            }
        }
        "pose" => {
            let a = black_box(sample(7));
            for i in 0..250_000 {
                let b = black_box(sample(i));
                let p = black_box(Pose::between(a, a.compose(b), 0.35, i % 47 == 0));
                digest = digest.rotate_left(7) ^ p.rotation.w.to_bits() as u64;
            }
        }
        "drift" => {
            for _ in 0..32 {
                let h = run(black_box(&Args::default()), 600);
                assert_eq!(h, 0x7efc745c7cd2ed23);
                digest = digest.wrapping_add(h);
            }
        }
        _ => panic!("unknown workload"),
    }
    println!("{} {digest:016x}", begin.elapsed().as_nanos());
}
