// Both sides take the same borrowed camera and return three fitted matrices.
// Rust runs once with packing and once through the original typed API.
#![allow(dead_code, unused_imports, unused_macros)]
use exact_game_3d::*;
use std::{hint::black_box, time::Instant};
include!("fit.rs");

fn sample(path: usize) -> u128 {
    let camera = Camera::new(
        Pose::IDENTITY,
        Lens::perspective(1.1, 0.125).with_shift(Vec2::new(0.25, -0.375)),
    );
    let toward = Vec3::new(0.5, 0.75, 0.25).normalize_or_zero();
    let s = Shadows::new()
        .quality(ShadowQuality::High)
        .size(1024)
        .distance(75.)
        .cascades(3);
    let aspect = 16.0 / 9.0;
    let sh = k::G3Shadows {
        cascades: s.cascades,
        size: s.size,
        quality: s.quality as u32,
        distance: s.distance.to_bits(),
        filter_radius: s.filter_radius.to_bits(),
    };
    let mut cam = [0; 16];
    cam[0] = 1;
    cam[1..].copy_from_slice(
        &[
            1.1, 0.125, 0.25, -0.375, aspect, 0., 0., 0., 0., 0., 0., 1., toward.x, toward.y,
            toward.z,
        ]
        .map(f32::to_bits),
    );
    let flags = (true, true, true);
    let room = cascade_room(&s);
    let expected = fit_with_room(&camera, aspect, toward, &s, flags, room).unwrap();
    let mut words = [0u32; 48];
    let mut typed = [[0f32; 16]; 3];
    let now = Instant::now();
    for _ in 0..8192 {
        if path == 1 {
            assert!(k::g3_cascade_fit(
                black_box(&cam),
                black_box(&sh),
                black_box(7),
                black_box(room.to_bits()),
                &mut words
            )
            .unwrap());
            black_box(&words);
        } else {
            typed = fit_with_room(
                black_box(&camera),
                black_box(aspect),
                black_box(toward),
                black_box(&s),
                black_box(flags),
                black_box(room),
            )
            .unwrap();
            if path == 2 {
                black_box(&typed);
            } else {
                for (o, x) in words.iter_mut().zip(typed.as_flattened()) {
                    *o = x.to_bits();
                }
                black_box(&words);
            }
        }
    }
    let elapsed = now.elapsed().as_nanos();
    if path == 2 {
        assert_eq!(typed, expected);
    } else {
        for (o, x) in words.into_iter().zip(expected.as_flattened()) {
            assert_eq!(o, x.to_bits());
        }
    }
    elapsed
}
fn main() {
    if let Some(arg) = std::env::args().nth(1) {
        sample(arg.parse().unwrap());
        return;
    }
    println!("perspective,shifted,three cascades,iterations=8192");
    println!("pair,rust_ns,k_ns,typed_rust_ns,rust_repeat_ns");
    for i in 0..13 {
        let mut times = [0; 4];
        for j in if i % 2 == 0 {
            [0, 1, 2, 3]
        } else {
            [3, 2, 1, 0]
        } {
            times[j] = sample([0, 1, 2, 0][j]);
        }
        if i > 1 {
            println!(
                "{},{},{},{},{}",
                i - 1,
                times[0],
                times[1],
                times[2],
                times[3]
            );
        }
    }
}
