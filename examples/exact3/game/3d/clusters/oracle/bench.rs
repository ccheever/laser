// Replay the same immutable sample stream through the native ABI and
// the stock point and spot methods. Check every word outside timing.
use exact_game_3d::Spot;
use exact_game_core::math::Vec3;
use std::{hint::black_box, time::Instant};
struct Sample {
    spot: bool,
    light: Spot,
    lamp: k::G3Lamp,
    cone: k::G3Spot,
    rays: [u32; 9],
    v: [Vec3; 3],
    expected: [u32; 3],
}
fn cases() -> Vec<Sample> {
    let bytes = include_bytes!("lux.bin");
    bytes
        .chunks_exact(80)
        .map(|row| {
            let w: [u32; 20] = std::array::from_fn(|i| {
                u32::from_le_bytes(row[i * 4..i * 4 + 4].try_into().unwrap())
            });
            let f = |i: usize| f32::from_bits(w[i]);
            let v = |i| Vec3::new(f(i), f(i + 1), f(i + 2));
            Sample {
                spot: w[0] != 0,
                light: Spot::new([f(1), f(2), f(3)], f(4), f(5), f(6), f(7)),
                lamp: k::G3Lamp {
                    red: w[1],
                    green: w[2],
                    blue: w[3],
                    intensity: w[4],
                    range: w[5],
                },
                cone: k::G3Spot {
                    lamp: 0,
                    inner: w[6],
                    outer: w[7],
                },
                rays: w[8..17].try_into().unwrap(),
                v: [v(8), v(11), v(14)],
                expected: w[17..].try_into().unwrap(),
            }
        })
        .collect()
}
fn sample(path: u32) -> u128 {
    let cases = cases();
    let mut words = vec![[0; 3]; cases.len()];
    let mut typed = vec![[0f32; 3]; cases.len()];
    let start = Instant::now();
    for _ in 0..1024 {
        for (i, input) in black_box(&cases).iter().enumerate() {
            if path == 1 {
                let ok = if input.spot {
                    k::g3_spot_illuminance(&input.lamp, input.cone, &input.rays, &mut words[i])
                } else {
                    k::g3_lamp_illuminance(&input.lamp, &input.rays, &mut words[i])
                };
                assert!(ok.unwrap());
            } else {
                let [offset, axis, normal] = input.v;
                let out = if input.spot {
                    input.light.illuminance(offset, axis, normal)
                } else {
                    input.light.lamp.illuminance(offset, normal)
                };
                if path == 2 {
                    typed[i] = out;
                } else {
                    words[i] = out.map(f32::to_bits);
                }
            }
        }
        if path == 2 {
            black_box(&typed);
        } else {
            black_box(&words);
        }
    }
    let nanos = start.elapsed().as_nanos();
    for (i, case) in cases.iter().enumerate() {
        let out = if path == 2 {
            typed[i].map(f32::to_bits)
        } else {
            words[i]
        };
        assert_eq!(out, case.expected);
    }
    nanos
}
fn main() {
    if let Some(arg) = std::env::args().nth(1) {
        sample(arg.parse().unwrap());
        return;
    }
    println!("point and spot illuminance,samples=141,iterations=1024");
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
