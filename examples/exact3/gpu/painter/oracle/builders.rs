use super::{pack, vector};
use exact_gpu_painter::*;

pub fn cases() {
    let id = Transform::identity();
    for (x, y, w, h) in [
        (0., 1., 4., 5.),
        (2., 2., -7., 3.),
        (2., 9., 8., -6.),
        (0., 2., 0., 0.),
        (0., 3., -0., 7.),
    ] {
        let src = [x, y, w, h].map(f32::to_bits);
        let path = Path::rect(x, y, w, h);
        vector(
            13,
            &src,
            0,
            0,
            Some(pack::path_words(&path, id)[6..].to_vec()),
        );
        for radii in [
            [2., 4., 9., 3.],
            [0., 0., 8., 0.],
            [-1., 2., 3., 4.],
            [1., 1., 1., 1.],
            [f32::INFINITY; 4],
        ] {
            let mut input = src.to_vec();
            input.extend(radii.map(f32::to_bits));
            let path = Path::round_rect(x, y, w, h, radii);
            vector(
                13,
                &input,
                0,
                0,
                Some(pack::path_words(&path, id)[6..].to_vec()),
            );
        }
    }
    let mut angles = vec![
        0.,
        -0.,
        0.25,
        1.25,
        4.,
        7.,
        -476.5151,
        61.9387,
        f32::MAX,
        f32::MIN_POSITIVE,
    ];
    let mut seed = 12345678u32;
    for _ in 0..96 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let r = f32::from_bits(seed);
        if r.is_finite() {
            angles.push(r);
        }
    }
    for angle in angles {
        vector(
            14,
            &[3, angle.to_bits()],
            0,
            0,
            Some({let (s,c)=painter_math_reference::sincosf(angle); [c,s,-s,c,0.,0.].map(f32::to_bits).to_vec()}),
        );
    }
    let a = Transform::translate(1., -5.);
    let b = Transform::scale(3., 7.);
    let mut src = vec![4];
    src.extend(a.0.map(f32::to_bits));
    src.extend(b.0.map(f32::to_bits));
    vector(
        14,
        &src,
        0,
        0,
        Some(a.multiply(b).0.map(f32::to_bits).to_vec()),
    );
}

pub fn arcs() {
    let t = crate::private_path::Transform::identity();
    let mut src = t.0.map(f32::to_bits).to_vec();
    src.extend([0., 0., 8., 0., -8., 0.].map(f32::to_bits));
    for n in [0, 5, 128] {
        let mut left = crate::private_path::Allowance(n);
        let mut points = vec![];
        let answer =
            crate::private_path::arc(&mut points, [0., 0.], [8., 0.], [-8., 0.], t, 0, &mut left);
        vector(
            15,
            &src,
            n as u64,
            left.0 as u64,
            answer
                .ok()
                .map(|_| points.into_iter().flatten().map(f32::to_bits).collect()),
        );
    }
}
