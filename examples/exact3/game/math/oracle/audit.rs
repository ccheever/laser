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
        for f in [sh::min, sh::max] {
            word(f(a, b).to_bits());
        }
    }
}
