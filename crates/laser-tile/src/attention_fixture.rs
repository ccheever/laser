//! Deterministic fixtures shared by attention tests and the offline benchmark.
use crate::{Buffer, Buffers, f16_to_f32, f32_to_f16};

fn random(state: &mut u32, scale: f32) -> f32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    f16_to_f32(f32_to_f16(
        ((*state % 20001) as i32 - 10000) as f32 / 16384.0 * scale,
    ))
}

pub fn corpus(len: usize, kind: &str) -> Buffers {
    assert!(["uniform", "peaked", "signed"].contains(&kind));
    let mut rng = 0xcafef00du32;
    let q = (0..2048)
        .map(|_| match kind {
            "uniform" => 0.0,
            "peaked" => 1.0,
            _ => random(&mut rng, 8.0),
        })
        .collect();
    let mut keys = Vec::new();
    let mut values = Vec::new();
    for _head in 0..8 {
        for token in 0..len {
            for _dim in 0..64 {
                keys.push(f32_to_f16(if kind == "peaked" {
                    if token == 317 % len { 50.0 } else { 0.0 }
                } else {
                    random(&mut rng, 4.0)
                }));
                values.push(f32_to_f16(random(&mut rng, 1.0)));
            }
        }
    }
    Buffers::from([
        ("q".into(), Buffer::F32(q)),
        ("kc".into(), Buffer::F16(keys)),
        ("vc".into(), Buffer::F16(values)),
        ("out".into(), Buffer::F32(vec![f32::NAN; 2048])),
    ])
}
