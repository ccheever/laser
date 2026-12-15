use exact_game_math::{self as m, Lerp, Pose, Quat, Vec2, Vec3};
use std::io::{BufWriter, Write};
include!(concat!(env!("O"), "/inputs.rs"));
fn file(name: &str) -> BufWriter<std::fs::File> {
    BufWriter::new(std::fs::File::create(format!("{name}.bin")).unwrap())
}
fn words(f: &mut impl Write, x: &[f32]) {
    for v in x {
        let bits = if v.is_nan() { 0x7fc00000 } else { v.to_bits() };
        f.write_all(&bits.to_le_bytes()).unwrap()
    }
}
fn main() {
    let mut roots = file("roots");
    let mut seed = 0x71932ac5;
    for bits in EDGES
        .into_iter()
        .chain((0..1_000_000).map(|_| next(&mut seed)))
    {
        words(&mut roots, &[m::sqrt(f32::from_bits(bits))]);
    }
    let mut norm = file("norm");
    normalization_inputs(|[x, y, z, w]| {
        let q = Quat { x, y, z, w }.normalize();
        let a = Vec2::new(x, y).normalize_or_zero();
        let b = Vec3::new(x, y, z).normalize_or_zero();
        words(&mut norm, &[q.x, q.y, q.z, q.w, a.x, a.y, b.x, b.y, b.z]);
    });
    let mut mix = file("mix");
    let mut state = 7;
    for i in 0..2_000_000 {
        let number = if i % 2 == 0 {
            ends::moderate
        } else {
            ends::any
        };
        let a = number(ends::next(&mut state));
        let b = number(ends::next(&mut state));
        let t = (ends::next(&mut state) >> 8).max(1) as f32 / 16777216.;
        // Include even the overflowing differences skipped by the original law.
        words(&mut mix, &[a.lerp(b, t)]);
    }
    let mut pairs = file("pairs");
    for (a, b) in ends::PAIRS {
        for t in [0., 1., 0.25, 0.5, 0.75, 1. - f32::EPSILON / 2.] {
            words(&mut pairs, &[a, b, t, a.lerp(b, t)]);
        }
    }
    let mut small = file("small");
    let half = Quat {
        x: 1.,
        ..Quat::default()
    };
    let edge = f32::MIN_POSITIVE.sqrt().to_bits();
    for word in [57 << 23, edge - 1, edge, edge + 1] {
        let q = Quat {
            x: f32::from_bits(word),
            ..Quat::default()
        };
        for v in [q.unit(), q.normalize()] {
            words(&mut small, &[v.x, v.y, v.z, v.w]);
        }
    }
    for (z, w) in [
        (1. / 4096., f32::from_bits(0x3f7fffff)),
        (0., 1.),
        (0.00035, 1.),
        (1. / 2048., 1.),
    ] {
        let q = Quat {
            x: -0.,
            y: 0.,
            z,
            w,
        };
        let v = q.normalize();
        words(&mut small, &[q.dot(q), v.x, v.y, v.z, v.w]);
    }
    let q = Quat::from_axis_angle(Vec3::Z, std::f32::consts::FRAC_PI_2);
    let v = q.rotate(Vec3::X);
    let r = q.inverse() * q;
    words(&mut small, &[v.x, v.y, v.z, r.x, r.y, r.z, r.w]);
    let pose = Pose {
        translation: Vec3::new(1., -0., 3.5),
        rotation: Quat::from_axis_angle(Vec3::Y, 0.3),
        scale: Vec3::ONE,
    };
    small.write_all(&exact_game_data::encode(&pose)).unwrap();
    let mid = Quat::IDENTITY.lerp(Quat::from_axis_angle(Vec3::Z, 1.), 0.5);
    words(&mut small, &[mid.x, mid.y, mid.z, mid.w]);
    let pose = |x| Pose {
        translation: Vec3::new(x, 0., 0.),
        ..Pose::IDENTITY
    };
    let (a, b) = (pose(1e8), pose(1.));
    let (p, q) = (Vec2::new(1., 2.), Vec2::new(-3., 0.5));
    let array = [1e8f32, -1e8].lerp([1., 2.], 1.);
    words(
        &mut small,
        &[
            Pose::between(a, b, 1., false).translation.x,
            a.lerp(b, 1.).translation.x,
            Vec3::splat(1e8).lerp(Vec3::ONE, 1.).x,
            array[0],
            array[1],
            p.lerp(q, 0.).x,
            p.lerp(q, 0.).y,
            p.lerp(q, 1.).x,
            p.lerp(q, 1.).y,
            m::sin(1.),
            m::cos(1.),
            m::atan2(1., 2.),
            m::powf(2.5, 1.5),
            m::exp(1.),
            m::sqrt(2.),
        ],
    );
    assert_eq!(half.unit(), half);
    let mut shader = file("shader");
    shader.write_all(m::mix::TEXT.as_bytes()).unwrap();
    shader.write_all(m::mix::pose::TEXT.as_bytes()).unwrap();
    shader.write_all(ramp::TEXT.as_bytes()).unwrap();
    words(&mut shader, &[ramp::ramp_height(2.0, 0.25)]);
    println!("Rust fixture vectors written");
}

mod ramp {
    exact_game_math::shader_fns! {
        fn ramp_height(rise: f32, x: f32) -> f32 {
            if x <= 0.0f32 {
                return 0.0f32;
            }
            return rise * min(x, 1.0f32);
        }
    }
}
