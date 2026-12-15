#![allow(dead_code, unused_imports, unused_macros)]
use exact_game_3d::*;
include!("fit.rs");
fn main() {
    let mut seed = 0x286ab3e178de0321u64;
    let mut pick = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 40) as f32 / 16777216.
    };
    let mut data = Vec::with_capacity(312);
    let mut refused = 0;
    let mut rows = 0;
    for i in 0..1_000_000u32 {
        let near = 0.0001 + pick() * 3.;
        let lens = if i % 2 == 0 {
            Lens::perspective(0.01 + pick() * 3.1, near)
        } else {
            Lens::orthographic(0.01 + pick() * 500.)
        };
        let cam = Camera::new(
            Pose {
                translation: Vec3::new(pick() * 1e5, pick() * 2e4 - 1e4, pick() * 10.),
                rotation: Quat::from_axis_angle(
                    Vec3::new(pick(), pick() - 0.25, pick()).normalize_or_zero(),
                    6. * pick() - 3.,
                ),
                ..Pose::IDENTITY
            },
            lens.with_shift(Vec2::new(pick() * 2. - 1., pick() * 2. - 1.)),
        );
        let aspect = 0.1 + pick() * 4.;
        let far = match i % 128 {
            0 => near,
            2 => f32::from_bits(near.to_bits() - 1),
            4 => f32::from_bits(near.to_bits() + 1),
            _ => near + 0.1 + pick() * 1e4,
        };
        let sh = Shadows::new()
            .cascades(i % 3 + 1)
            .size(32 << ((i / 3) % 9))
            .quality(if i % 4 < 2 {
                ShadowQuality::Standard
            } else {
                ShadowQuality::High
            })
            .distance(far)
            .filter_radius(0.5 + pick() * 5.5);
        let dir = match i % 29 {
            0 => Vec3::Y,
            1 => Vec3::Z,
            2 => Vec3::X,
            3..=5 => Vec3::new(
                0.14106736,
                f32::from_bits(0.99f32.to_bits() - 4 + i % 29),
                0.,
            ),
            _ => Vec3::new(pick() - 0.5, pick() - 0.5, pick() - 0.5).normalize_or_zero(),
        };
        let flags = (i / 7) % 8;
        data.clear();
        fit_row(
            &mut data,
            &cam,
            aspect,
            dir,
            &sh,
            flags,
            if i % 11 == 0 { Some(7.75) } else { None },
        );
        let w = |i: usize| u32::from_le_bytes(data[4 * i..4 * i + 4].try_into().unwrap());
        let c: [u32; 16] = std::array::from_fn(w);
        let s = k::G3Shadows {
            cascades: w(16),
            size: w(17),
            distance: w(18),
            quality: w(19),
            filter_radius: w(20),
        };
        let mut b = [0u32; 48];
        assert!(k::g3_splits(&c, &s, &mut b).unwrap());
        for j in 0..4 {
            assert_eq!(b[j], w(23 + j), "split {i} {c:?} {s:?}");
        }
        b.fill(0);
        let ok = k::g3_cascade_fit(&c, &s, flags, w(22), &mut b).unwrap();
        assert_eq!(ok, w(27) != 0, "fit {i} {c:?} {s:?}");
        if !ok {
            refused += 1;
        }
        for j in 0..48 {
            if f32::from_bits(w(28 + j)).is_nan() {
                assert!(f32::from_bits(b[j]).is_nan());
            } else {
                assert_eq!(
                    b[j],
                    w(28 + j),
                    "matrix {i} {j} {c:?} {s:?} flags {flags} room {}",
                    w(22)
                );
            }
        }
        assert_eq!(
            k::g3_cascade_slack(&c, &s, w(22)).unwrap(),
            (w(76) as u64) << 32 | w(77) as u64,
            "slack {i} {c:?} {s:?}"
        );
        rows += 1;
    }
    println!("{rows} {refused}");
}
