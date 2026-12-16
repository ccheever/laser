use exact_game_asset::animation::{write, AnimatedModel, Animation, Motion};
use exact_game_asset::skeleton::{compose, Matrix};
use exact_game_clips_indexed::{sample_nodes, InPlay};
use exact_game_core::math::Pose;

include!("fixtures.rs");

fn answers(name: &str, src: Vec<u8>, cases: &[&[(u32, u64, f32)]]) {
    let m = AnimatedModel::read(&src).unwrap();
    let mut poses = vec![Pose::IDENTITY; m.node_count() as usize];
    let mut worlds = vec![Matrix::IDENTITY; poses.len()];
    let mut palette = vec![Matrix::IDENTITY; m.joint_count() as usize];
    let mut out = Vec::new();
    out.extend((src.len() as u32).to_le_bytes());
    out.extend(&src);
    for case in cases {
        let mut clocks = [0u64; 9];
        let mut live = vec![];
        for (i, &(index, position, weight)) in case.iter().enumerate() {
            clocks[3 * i..3 * i + 3].copy_from_slice(&[
                index.into(),
                position,
                weight.to_bits().into(),
            ]);
            live.push(InPlay {
                clip: m.clip(index).unwrap(),
                position,
                weight,
            });
        }
        sample_nodes(m, &live, 0, &mut poses).unwrap();
        compose(m, &poses, &mut worlds, &mut palette).unwrap();
        out.extend((live.len() as u32).to_le_bytes());
        for v in clocks {
            out.extend(v.to_le_bytes());
        }
        for mat in worlds.iter().chain(&palette) {
            for x in mat.0.into_iter().flatten() {
                out.extend(x.to_le_bytes());
            }
        }
    }
    std::fs::write(format!("{name}.bin"), out).unwrap();
}

pub fn run() {
    let mut placed = vec![];
    for change in ["weighted", "hinge", "mirror", "scale"] {
        let raw = reference::changed(&animation_scene::record(), change);
        let (mut rows, skin) = reference::matrices(&raw, 0.375);
        rows.extend(skin);
        crate::draw::sample(&mut placed, &raw, &rows);
    }
    std::fs::write("placed.bin", placed).unwrap();
    crate::draw::shaders();
    let mut rig = Vec::new();
    for (change, stride) in [
        ("weighted", 0),
        ("hinge", 0),
        ("mirror", 9),
        ("no-motion", 1),
        ("scale", 11),
    ] {
        crate::rig::sample(
            &mut rig,
            reference::changed(&animation_scene::record(), change),
            stride,
        );
    }
    std::fs::write("rig.bin", rig).unwrap();
    answers(
        "arm",
        animation_scene::record(),
        &[
            &[],
            &[(0, 0, 1.)],
            &[(0, 1, 1.)],
            &[(0, 16384, 1.)],
            &[(0, 32768, 1.)],
            &[(0, 65535, 1.)],
            &[(0, 65536, 1.)],
            &[(0, u64::MAX, 1.)],
        ],
    );
    answers(
        "mix",
        record(),
        &[
            &[(1, 0, 1.)],
            &[(2, 32768, 1.)],
            &[(0, 13107, 0.5), (2, 49152, 0.5)],
            &[(1, 65536, 0.), (0, 16384, 0.25), (2, 65536, 0.75)],
            &[(2, 0, 0.25), (0, 32768, 0.25), (1, 65536, 0.5)],
        ],
    );
    answers(
        "crowd",
        animation_scene::unhex(include_str!("crowd.hex")),
        &[&[], &[(0, 32768, 1.)], &[(0, 65536, 1.)]],
    );
}
