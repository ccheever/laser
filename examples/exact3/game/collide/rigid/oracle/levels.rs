use exact_game_core::{math::Vec3, Entity};
use exact_game_rigid_source::*;
fn f(v: f32) -> u64 {
    v.to_bits().into()
}
fn vector(op: u64, a: &[u64], b: &[u64]) {
    let words = std::iter::once(op)
        .chain([a.len() as u64, b.len() as u64])
        .chain(a.iter().chain(b).copied());
    println!(
        "{}",
        words.map(|n| n.to_string()).collect::<Vec<_>>().join(" ")
    );
}
fn main() {
    let owner = Entity {
        index: 3,
        generation: 1,
    };
    let binding = Binding {
        collider: owner,
        root: None,
        on: 1,
        touches: !0,
        friction: 0.5,
        restitution: 0.,
    };
    audited_levels(binding);
}
// Floating point expectations come from the public Rust API. Only NaN
// payloads are normalized in the text record.
fn audited_levels(binding: Binding) {
    use exact_game_core::data;
    use exact_game_rigid_source::HeightReceipt;
    let word = |x: f32| if x.is_nan() { 0x7fc00000 } else { f(x) };
    let nan = f32::from_bits(0xffc00001);
    for levels in [
        [nan, 2., 4., 3.],
        [1., nan, 4., 3.],
        [1., 2., nan, 3.],
        [1., 2., 4., nan],
        [nan; 4],
        [nan, f32::INFINITY, f32::NEG_INFINITY, 0.],
        [nan, 0., 0., 0.],
    ] {
        let heights = Heights::read(Vec3::ZERO, 1., [0; 2], [1; 2], |p| {
            levels[match p {
                [0, 0] => 0,
                [1, 0] => 1,
                [1, 1] => 2,
                _ => 3,
            }]
        });
        let mut b = Budget::new(u64::MAX, u64::MAX).seeded(&[Fault::NonFiniteLevel]);
        let mut seen = None;
        RigidHeights {
            heights: &heights,
            binding,
            motion: SourceMotion::Fixed,
        }
        .revise(&mut seen, &mut b, &mut |_| unreachable!())
        .unwrap();
        let bounds = seen
            .unwrap()
            .part(Part::cell([0; 2]), &mut b)
            .unwrap()
            .unwrap()
            .bounds();
        vector(
            21,
            &levels.map(f),
            &[word(bounds.min.y), word(bounds.max.y)],
        );
    }
    for (lo, hi, y) in [
        (nan, nan, 5.),
        (nan, 9., 5.),
        (-8., nan, 5.),
        (-8., 9., nan),
        (nan, nan, nan),
        (-0., -0., 1.),
        (0., 0., -1.),
    ] {
        let mut h = Heights::read(Vec3::ZERO, 1., [0; 2], [1; 2], |_| 0.);
        let mut b = Budget::new(u64::MAX, u64::MAX).seeded(&[Fault::NonFiniteLevel]);
        let mut seen = None;
        RigidHeights {
            heights: &h,
            binding,
            motion: SourceMotion::Fixed,
        }
        .revise(&mut seen, &mut b, &mut |_| unreachable!())
        .unwrap();
        let mut bytes = data::encode(&seen.unwrap());
        bytes[56..60].copy_from_slice(&lo.to_le_bytes());
        bytes[60..64].copy_from_slice(&hi.to_le_bytes());
        let mut saved: Option<HeightReceipt> = Some(data::decode(&bytes).unwrap());
        assert!(h.set([0; 2], y));
        RigidHeights {
            heights: &h,
            binding,
            motion: SourceMotion::Fixed,
        }
        .revise(&mut saved, &mut b, &mut |_| {})
        .unwrap();
        let bounds = saved.unwrap().extent().unwrap();
        vector(
            22,
            &[f(lo), f(hi), f(y)],
            &[word(bounds.min.y), word(bounds.max.y)],
        );
    }
}
