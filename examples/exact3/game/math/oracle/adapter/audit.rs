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

#[test]
fn cross_window_tokens_and_text() {
    for n in 4086..4100 {
        let prefix = " ".repeat(n);
        for (literal, wgsl) in [
            ("1.2e-3f32", "1.2e-3f"),
            ("0Xefeu32", "0Xefeu"),
            ("é🦀", "é🦀"),
        ] {
            let s = prefix.clone() + literal;
            let want = prefix.clone() + wgsl;
            assert_eq!(sh::typed_length(&s), want.len());
            let typed = sh::typed::<4112>(&s);
            assert_eq!(&typed[..want.len()], want.as_bytes());
            assert!(typed[want.len()..].iter().all(|&b| b == 0));
            let parts = ["", "α", &s, "", "z"];
            let joined = parts.concat();
            assert_eq!(sh::length(&parts), joined.len());
            assert_eq!(
                &sh::joined::<4112>(&parts)[..joined.len()],
                joined.as_bytes()
            );
        }
    }
    let long = " ".to_owned() + &"1".repeat(16384) + "u32";
    assert_eq!(sh::typed_length(&long), long.len() - 2);
    assert!(std::panic::catch_unwind(|| sh::typed::<1>(&long)).is_err());
    let bad = " ".repeat(4095) + "0xfe_1u32";
    assert!(std::panic::catch_unwind(|| sh::typed_length(&bad)).is_err());
    assert!(std::panic::catch_unwind(|| sh::typed::<4108>(&bad)).is_err());
}

#[test]
fn repeated_part_total_exceeds_u32() {
    // Over four GiB logically, with only a few MiB of backing storage.
    let part = "x".repeat(65536);
    let input = vec![part.as_str(); 65537];
    assert_eq!(sh::length(&input), 65537usize * 65536);
}

#[test]
fn checked_in_both_cargo_profiles() {
    let w = std::hint::black_box(257);
    assert!(
        std::panic::catch_unwind(|| exact_game_math::mix::exact_colour_channel(0, 0, w)).is_err()
    );
}
