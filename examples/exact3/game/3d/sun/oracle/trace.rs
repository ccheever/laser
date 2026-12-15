use exact_game_3d::*;
include!("fit.rs");

fn main() {
    let input = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    assert!(!input.is_empty());
    assert_eq!(input.len() % (72 * 4), 0);
    for row in input.chunks_exact(72 * 4) {
        let w = |i: usize| u32::from_le_bytes(row[4 * i..4 * i + 4].try_into().unwrap());
        let f = |i: usize| f32::from_bits(w(i));
        let pose = Pose {
            translation: Vec3::new(f(6), f(7), f(8)),
            rotation: Quat {
                x: f(9),
                y: f(10),
                z: f(11),
                w: f(12),
            },
            ..Pose::IDENTITY
        };
        let lens = if w(0) == 1 {
            Lens::perspective(f(1), f(2))
        } else {
            Lens::orthographic(f(1))
        };
        let camera = Camera::new(pose, lens.with_shift(Vec2::new(f(3), f(4))));
        let s = Shadows::new()
            .cascades(w(16))
            .size(w(17))
            .distance(f(18))
            .quality(if w(19) == 1 {
                ShadowQuality::High
            } else {
                ShadowQuality::Standard
            })
            .filter_radius(f(20));
        let toward = Vec3::new(f(13), f(14), f(15));
        let flags = w(21);
        let result = fit_with_room(
            &camera,
            f(5),
            toward,
            &s,
            (flags & 1 != 0, flags & 2 != 0, flags & 4 != 0),
            f(22),
        );
        assert_eq!(result.is_some(), w(23) != 0);
        for (i, v) in result.unwrap_or_default().into_iter().flatten().enumerate() {
            assert_eq!(v.to_bits(), w(24 + i));
        }
    }
    println!("{}", input.len() / (72 * 4));
}
