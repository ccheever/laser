mod fixture {
    include!(env!("FIXTURE"));
}
mod k {
    include!(env!("PORT_ABI"));
}
use exact_game_asset::{animation::AnimatedModel, Refused};
use exact_game_clips_indexed::*;
use exact_game_math::Pose;
fn status<T>(result: Result<T, Refused>) -> u32 {
    match result {
        Ok(_) => 0,
        Err(Refused::Unlike) => 1,
        Err(Refused::Field) => 2,
        Err(Refused::Index) => 3,
        Err(e) => panic!("{e:?}"),
    }
}
fn bits(p: Pose) -> [u32; 10] {
    let (t, q, s) = (p.translation, p.rotation, p.scale);
    [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(f32::to_bits)
}
fn main() {
    let mut x = 0x5eed_u32;
    let mut total = 0;
    for interp in 0..3 {
        let (bytes, _) = fixture::make_with_joints(2, interp, &[1, 1]);
        let model = AnimatedModel::read(&bytes).unwrap();
        let at = 40 + u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
        let dir = at + 224 + 72 + 8;
        let keys = u32::from_le_bytes(bytes[28..32].try_into().unwrap()) as usize;
        let data = &bytes[dir..];
        let key = &data[144..144 + keys * 56];
        let a = model.clip(0).unwrap();
        for j in 0..333334u32 {
            let seed = x;
            let mut draw = || {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                x
            };
            let mut entries = [InPlay {
                clip: a,
                position: 0,
                weight: 0.,
            }; 4];
            let mut meta = [0u64; 9];
            let n = draw() % 5;
            let first = match draw() % 16 {
                0 => u32::MAX,
                1 => 2,
                2..=4 => 1,
                _ => 0,
            };
            let len = (draw() % 3) as usize;
            for i in 0..3 {
                let mut clip = model.clip(i as u32).unwrap();
                if draw() % 16 == 0 {
                    clip.length = draw() % 7;
                }
                let position = match draw() % 10 {
                    0 => 0,
                    1 => u64::MAX,
                    2 => 2 << 16,
                    _ => u64::from(draw() % 600000),
                };
                let weight = match draw() % 10 {
                    0 => -0.,
                    1 => f32::NAN,
                    2 => f32::from_bits(draw()),
                    3 => f32::MAX,
                    4 => f32::from_bits(1),
                    _ => (draw() % 101) as f32 * 0.01,
                };
                entries[i] = InPlay {
                    clip,
                    position,
                    weight,
                };
                meta[i * 3..i * 3 + 3].copy_from_slice(&[
                    position,
                    clip.length.into(),
                    weight.to_bits().into(),
                ]);
            }
            let id = a.id ^ u64::from(draw() % 6 == 0);
            let length = a.length ^ u32::from(draw() % 5 == 0);
            let w = f32::from_bits(draw());
            assert_eq!(
                status(InPlay::paired(a, id, length, 0, w)),
                k::gci_pair(a.id, a.length, id, length, w).unwrap(),
                "input {total} seed {seed:08x}, id {id}, length {length}, weight {:08x}",
                w.to_bits()
            );
            let e = &entries[..n as usize];
            for palette in [false, true] {
                let mut poses = [Pose::IDENTITY; 2];
                let out = &mut poses[..len];
                let result = if palette {
                    sample_joints(model, e, first, out)
                } else {
                    sample_nodes(model, e, first, out)
                };
                let work = result.as_ref().copied().unwrap_or_default();
                let mut counts = [0u64; 3];
                let mut words = [bits(Pose::IDENTITY); 2];
                let actual = k::gci_sample(
                    &bytes[at..at + 112],
                    &bytes[at + 112..at + 224],
                    &data[..48],
                    key,
                    &data[48..96],
                    key,
                    &data[96..144],
                    key,
                    &meta,
                    n,
                    first,
                    palette,
                    &mut words[..len].as_flattened_mut(),
                    &mut counts,
                )
                .unwrap();
                let expected = status(result);
                let identical = poses
                    .map(bits)
                    .as_flattened()
                    .iter()
                    .zip(words.as_flattened())
                    .all(|(&a, &b)| {
                        a == b || (f32::from_bits(a).is_nan() && f32::from_bits(b).is_nan())
                    });
                if actual != expected
                    || !identical
                    || (expected == 0 && counts != [work.nodes, work.curves, work.keys])
                {
                    panic!("input {total}, seed {seed:08x}, interp {interp}, palette {palette}, first {first}, len {len}, n {n}, meta {meta:x?}, Rust {expected} {work:?} {:x?}, K {actual} {counts:?} {words:x?}",poses.map(bits));
                }
            }
            total += 1;
        }
    }
    println!("{{\"paired\":{total},\"sample_nodes\":{total},\"sample_joints\":{total}}}");
}
