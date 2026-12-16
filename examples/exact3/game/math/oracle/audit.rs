// Additional Rust answers for the independent audit boundary cases.
use exact_game_math::{shader_fns as sh, Pose, Quat};
use std::io::Write;

fn main() {
    let mut output = std::fs::File::create("audit.bin").unwrap();
    let mut word = |w: u32| output.write_all(&w.to_le_bytes()).unwrap();
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for src in [
        "1u32",
        "x 1u32",
        "0x1fu32",
        "1.0f32",
        "x 1_0u32",
        "a 1",
        "a 132",
        "a 0x1f32",
        "a 0x_1u32",
        "é 1u32",
        "a 1.0e+38f32",
        "",
    ] {
        let length = std::panic::catch_unwind(|| sh::typed_length(src));
        let typed = std::panic::catch_unwind(|| sh::typed::<16>(src));
        assert_eq!(length.is_ok(), typed.is_ok());
        word(if let Ok(n) = length {
            n as u32
        } else {
            u32::MAX
        });
    }
    std::panic::set_hook(hook);
    for w in [0.5, -0.5] {
        let p = Pose {
            rotation: Quat {
                x: 0.5,
                y: 0.5,
                z: 0.5,
                w,
            },
            ..Pose::IDENTITY
        };
        for f in [
            Pose::between,
            Pose::between_unsigned,
            Pose::between_as_given,
        ] {
            let q = f(Pose::IDENTITY, p, 0.25, false).rotation;
            for v in [q.x, q.y, q.z, q.w] {
                word(v.to_bits());
            }
        }
    }
    for x in [1., -1.] {
        let p = Pose {
            rotation: Quat {
                x,
                y: 0.,
                z: 0.,
                w: -0.,
            },
            ..Pose::IDENTITY
        };
        word(p.admission_keeps_bits() as u32);
        word(p.admitted().rotation.w.to_bits());
    }
    for a in [0., -0.0f32] {
        let (a, b) = std::hint::black_box((a, -a));
        for (op, f) in [sh::min, sh::max].into_iter().enumerate() {
            // Store the exact bit difference from the target convention so
            // both platforms share one committed fixture. Never mask a sign.
            let expected = if cfg!(target_arch = "x86_64") {
                b.to_bits()
            } else if op == 0 { 0x8000_0000 } else { 0 };
            let observed = f(a, b).to_bits();
            assert_eq!(observed, expected);
            word(observed ^ expected);
        }
    }

    use exact_game_data::{About, Data, Shape, Writer};
    use exact_game_math::{Lerp, Vec3};
    let Shape::Record(shape) = Pose::shape() else {
        panic!()
    };
    word(shape.fields.len() as u32);
    let About::Record(_, fields) = Pose::about() else {
        panic!()
    };
    for tag in 0..3 {
        let mut w = Writer::new();
        let f = &fields.fields[tag];
        word(f.default.is_some() as u32);
        if let Some(enc) = f.default {
            enc(&mut w);
        }
        for b in w.as_bytes().chunks_exact(4) {
            word(u32::from_le_bytes(b.try_into().unwrap()));
        }
    }
    let v = Pose::IDENTITY;
    let w = Pose {
        translation: Vec3::ONE,
        rotation: Quat {
            x: 1.,
            y: 0.,
            z: 0.,
            w: 0.,
        },
        scale: Vec3::ZERO,
    };
    for b in exact_game_data::encode(&[v].lerp([w], 0.5)[0]).chunks_exact(4) {
        word(u32::from_le_bytes(b.try_into().unwrap()));
    }
    word([0u8].lerp([255], 0.5)[0] as u32);
    word(sh::u32(4294967296.0));
    word(sh::f32(2147483776).to_bits());
    word(sh::min(2., 1.).to_bits());
    word(sh::max(2., 1.).to_bits());

    let nan = std::hint::black_box(f32::NAN);
    for (a, b) in [(nan, 1.), (1., nan), (nan, nan)] {
        for f in [sh::min, sh::max] {
            let v = f(a, b);
            word(if v.is_nan() { 0x7fc00000 } else { v.to_bits() });
        }
    }
    for x in [0xbf7f_ffff, 0xbf80_0000, 0xbf80_0001] {
        for y in [f32::INFINITY, f32::NEG_INFINITY] {
            word(exact_game_math::powf(f32::from_bits(x), y).to_bits());
        }
    }
}
