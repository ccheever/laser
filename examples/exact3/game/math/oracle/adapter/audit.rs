// Additional integration checks. Original test files stay byte-identical.
use exact_game_data::{About, Data, Writer};
use exact_game_math::{shader_fns as sh, Lerp, Pose, Quat, Vec2, Vec3};

#[test]
fn leading_decimal_panics_in_both_helpers() {
    assert!(std::panic::catch_unwind(|| sh::typed_length("1u32")).is_err());
    assert!(std::panic::catch_unwind(|| sh::typed::<8>("1u32")).is_err());
    assert_eq!(sh::typed::<5>("0x1fu32"), *b"0x1fu");
}

#[test]
fn record_traits_and_arrays() {
    assert_eq!(Vec2::default(), Vec2::ZERO);
    assert_eq!(Vec3::default(), Vec3::ZERO);
    assert_ne!(Quat::default(), Quat::IDENTITY);
    assert_eq!(Pose::default(), Pose::IDENTITY);
    assert_ne!(Vec3::splat(f32::NAN), Vec3::splat(f32::NAN));
    assert_eq!(
        format!("{:?}", Vec3::ZERO),
        "Vec3 { x: 0.0, y: 0.0, z: 0.0 }"
    );
    let a = Pose::IDENTITY;
    let b = Pose {
        translation: Vec3::ONE,
        rotation: Quat::from_axis_angle(Vec3::Y, 1.),
        scale: Vec3::ZERO,
    };
    for t in [0., 0.25, 1.] {
        assert_eq!([a, b].lerp([b, a], t), [a.lerp(b, t), b.lerp(a, t)]);
        assert_eq!(
            [a.rotation].lerp([b.rotation], t),
            [a.rotation.lerp(b.rotation, t)]
        );
        assert_eq!([a.scale].lerp([b.scale], t), [a.scale.lerp(b.scale, t)]);
        assert_eq!([Vec2::X].lerp([Vec2::Y], t), [Vec2::X.lerp(Vec2::Y, t)]);
    }
}

#[test]
fn pose_defaults_and_children() {
    let About::Record(_, f) = Pose::about() else {
        panic!()
    };
    for (tag, entry) in f.fields.iter().enumerate() {
        let About::Record(name, _) = (entry.about)() else {
            panic!()
        };
        assert_eq!(name, ["Vec3", "Quat", "Vec3"][tag]);
        assert_eq!(entry.default.is_some(), tag != 0);
        if let Some(encode) = entry.default {
            let mut w = Writer::new();
            encode(&mut w);
            let bytes = if tag == 1 {
                exact_game_data::encode(&Quat::IDENTITY)
            } else {
                exact_game_data::encode(&Vec3::ONE)
            };
            assert_eq!(w.as_bytes(), bytes);
        }
    }
}
