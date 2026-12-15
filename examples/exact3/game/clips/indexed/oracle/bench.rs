mod fixture {
    include!(env!("FIXTURE"));
}
mod k {
    include!(env!("PORT_ABI"));
}
use exact_game_asset::animation::AnimatedModel;
use exact_game_clips_indexed::{sample_nodes, InPlay};
use exact_game_math::Pose;
use std::hint::black_box;

fn main() {
    let laser = std::env::args().nth(1).unwrap() == "K";
    let (bytes, _) = fixture::make(64, 1);
    let model = AnimatedModel::read(&bytes).unwrap();
    let clip = model.clip(0).unwrap();
    let at = 40 + u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    let nodes = &bytes[at..at + 56 * 64];
    let dir = at + 2 * 56 * 64 + 72 + 8;
    let curves = &bytes[dir..dir + 24 * 64];
    let keys = &bytes[dir + 72 * 64..][..64 * 3 * 4 * 56 * 3];
    let mut poses = [Pose::IDENTITY; 64];
    let mut words = [0; 640];
    let mut sum = 0u64;
    let start = std::time::Instant::now();
    for i in 0..4000 {
        let position = (i % 720) * 1024;
        let v = if laser {
            let meta = [position, u64::from(clip.length), 1.0f32.to_bits().into()];
            assert_eq!(
                k::gci_sample(
                    nodes,
                    &[],
                    curves,
                    keys,
                    &[],
                    &[],
                    &[],
                    &[],
                    &meta,
                    1,
                    0,
                    false,
                    black_box(&mut words),
                    &mut [0; 3]
                )
                .unwrap(),
                0
            );
            words[636]
        } else {
            sample_nodes(
                model,
                &[InPlay {
                    clip,
                    position,
                    weight: 1.0,
                }],
                0,
                black_box(&mut poses),
            )
            .unwrap();
            poses[63].rotation.w.to_bits()
        };
        sum += u64::from(v);
    }
    println!("{} {sum}", start.elapsed().as_nanos());
}
