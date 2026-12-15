mod fixture {
    include!(env!("FIXTURE"));
}
use exact_game_asset::{animation::AnimatedModel, Refused};
use exact_game_clips_indexed::*;
fn emit(tag: &str, n: usize, v: &[u8]) {
    println!(
        "{tag} {n} {}",
        v.iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
}
fn status<T>(r: Result<T, Refused>) -> u32 {
    match r {
        Ok(_) => 0,
        Err(Refused::Unlike) => 1,
        Err(Refused::Field) => 2,
        Err(Refused::Index) => 3,
        _ => panic!(),
    }
}
fn main() {
    let (bytes, _) = fixture::make(1, 1);
    let model = AnimatedModel::read(&bytes).unwrap();
    let clip = model.clip(0).unwrap();
    let mut v = vec![];
    let mut seed = 0x5eedu32;
    for i in 0..48 {
        let id = clip.id ^ u64::from(i % 7 == 0);
        let len = clip.length + u32::from(i % 5 == 0);
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let w = [-1.0, 0.0, -0.0, f32::INFINITY, f32::NAN, 1.0]
            .get(i)
            .copied()
            .unwrap_or(f32::from_bits(seed));
        v.extend(clip.id.to_le_bytes());
        v.extend(clip.length.to_le_bytes());
        v.extend(id.to_le_bytes());
        v.extend(len.to_le_bytes());
        v.extend(w.to_le_bytes());
        v.extend(status(InPlay::paired(clip, id, len, 0, w)).to_le_bytes());
    }
    emit("gci_pair", v.len() / 32, &v);
    samples();
}
use exact_game_math::Pose;
fn samples() {
    let mut seed = 0x5eed_u32;
    let mut data = vec![];
    let mut cases = 0;
    let (other_bytes, _) = fixture::make(1, 1);
    let other = AnimatedModel::read(&other_bytes).unwrap();
    for interp in 0..3 {
        let (bytes, _) = fixture::make_with_joints(2, interp, &[1, 1]);
        let model = AnimatedModel::read(&bytes).unwrap();
        let at = 40 + u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
        data.extend(&bytes[at..at + 224]);
        let dir = at + 224 + 72 + 8;
        let keys = u32::from_le_bytes(bytes[28..32].try_into().unwrap()) as usize;
        data.extend(&bytes[dir..dir + 144 + keys * 56]);
        data.resize(data.len() + (72 - keys) * 56, 0);
        for j in 0..23 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let n = match j {
                0 => 0,
                1 => 4,
                2 | 3 | 4 | 5 => 1,
                6 => 2,
                _ => 3,
            };
            let first = match j {
                7 => u32::MAX,
                8 => 2,
                _ => j % 2,
            };
            let len = match j {
                8 => 0,
                9 => 2,
                _ => 1,
            };
            let palette = j % 3 == 0;
            let mut entries = vec![];
            data.extend([n as u8, len as u8, palette as u8 | (u8::from(j == 12) << 1)]);
            data.extend(first.to_le_bytes());
            for i in 0..n {
                let mut clip = model.clip(i % 3).unwrap();
                let position = match j {
                    4 => u64::MAX,
                    5 => 2 << 16,
                    6 => 0,
                    _ => u64::from(seed % 600000) + i as u64 * 12345,
                };
                let weight: f32 = match j {
                    2 => -1.0,
                    3 => f32::NAN,
                    6 => 1.0,
                    10 => 0.0,
                    _ => [0.4, 0.3, 0.7][(i % 3) as usize],
                };
                if j == 12 && i == 2 {
                    clip = other.clip(0).unwrap();
                }
                if j == 11 {
                    clip.length = 1;
                }
                if i < 3 {
                    data.extend(position.to_le_bytes());
                    data.extend(clip.length.to_le_bytes());
                    data.extend(weight.to_bits().to_le_bytes());
                }
                entries.push(InPlay {
                    clip,
                    position,
                    weight,
                });
            }
            let mut poses = vec![Pose::IDENTITY; len];
            let result = if palette {
                sample_joints(model, &entries, first, &mut poses)
            } else {
                sample_nodes(model, &entries, first, &mut poses)
            };
            let work = result.as_ref().copied().unwrap_or_default();
            data.push(status(result) as u8);
            for c in [work.nodes, work.curves, work.keys] {
                data.extend(c.to_le_bytes());
            }
            for p in poses {
                let (t, q, s) = (p.translation, p.rotation, p.scale);
                for f in [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z] {
                    data.extend(f.to_le_bytes());
                }
            }
            cases += 1;
        }
    }
    emit("gci_samples", cases, &data);
}
