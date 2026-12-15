use exact_game_core::{
    math::{powf, tan, Pose, Quat, Vec2, Vec3},
    Camera, Lens,
};
include!("original.rs");
fn fit_row(
    out: &mut Vec<u8>,
    camera: &Camera,
    aspect: f32,
    toward: Vec3,
    s: &Shadows,
    flags: u32,
    guard: Option<f32>,
) {
    let mut words = Vec::new();
    match camera.lens {
        Lens::Perspective { fov_y, near, .. } => words.extend([1, fov_y.to_bits(), near.to_bits()]),
        Lens::Orthographic { height, .. } => words.extend([2, height.to_bits(), 0]),
        _ => unreachable!(),
    }
    let t = camera.pose.translation;
    let q = camera.pose.rotation;
    let shift = camera.lens.shift();
    words.extend(
        [
            shift.x, shift.y, aspect, t.x, t.y, t.z, q.x, q.y, q.z, q.w, toward.x, toward.y,
            toward.z,
        ]
        .map(f32::to_bits),
    );
    let room = guard.unwrap_or_else(|| cascade_room(s));
    words.extend([
        s.cascades,
        s.size,
        s.distance.to_bits(),
        s.quality as u32,
        s.filter_radius.to_bits(),
        flags,
        room.to_bits(),
    ]);
    words.extend(splits(camera, s).map(f32::to_bits));
    let modes = (flags & 1 != 0, flags & 2 != 0, flags & 4 != 0);
    let result = fit_with_room(camera, aspect, toward, s, modes, room);
    if guard.is_none() {
        assert_eq!(fit(camera, aspect, toward, s, modes), result);
    }
    words.push(result.is_some() as u32);
    for row in result.unwrap_or_default() {
        words.extend(row.map(f32::to_bits));
    }
    if result.is_some() {
        match check_cascade_room_invariant(camera, aspect, toward, s, guard) {
            Ok(x) => words.extend([1, x.to_bits()]),
            Err(x) => words.extend([2, x.to_bits()]),
        }
    } else {
        words.extend([0, 0]);
    }
    assert_eq!(words.len(), 78);
    for w in words {
        out.extend(w.to_le_bytes());
    }
}
fn fits() {
    let mut out = Vec::new();
    original_sweep(&mut out);
    let mut seed = 0x917c40d5u32;
    let mut pick = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.0
    };
    for i in 0..96 {
        let perspective = i % 2 == 0;
        let lens = if perspective {
            Lens::perspective(0.5 + pick() * 1.8, 0.01 + pick() * 0.5)
        } else {
            Lens::orthographic(0.5 + pick() * 50.)
        };
        let camera = Camera::new(
            Pose {
                rotation: Quat::from_axis_angle(
                    Vec3::new(0.5, 0.3, 0.1).normalize_or_zero(),
                    pick() * 4. - 2.,
                ),
                translation: Vec3::new(pick() * 50. - 25., pick() * 16., pick() * 10.),
                ..Pose::IDENTITY
            },
            lens.with_shift(Vec2::new(pick() - 0.5, pick() - 0.5)),
        );
        let toward = match i % 8 {
            0 => Vec3::Y,
            1 => Vec3::X,
            2 => Vec3::Z,
            3 => Vec3::new(0.01, -1.0, 0.01).normalize_or_zero(),
            _ => Vec3::new(pick() - 0.5, pick(), pick() - 0.5).normalize_or_zero(),
        };
        let shadows = Shadows::new()
            .quality(if i % 4 < 2 {
                ShadowQuality::High
            } else {
                ShadowQuality::Standard
            })
            .filter_radius(0.5 + pick() * 5.5)
            .cascades(1 + i % 3)
            .size(64 << (i % 6))
            .distance(1.0 + pick() * 88.);
        fit_row(
            &mut out,
            &camera,
            0.4 + pick() * 1.8,
            toward,
            &shadows,
            (i / 2) % 8,
            None,
        );
    }
    for far in [0.125, 0.25, f32::from_bits(0x3e800001), 50.] {
        let cam = Camera::new(Pose::IDENTITY, Lens::perspective(0.9, 0.25));
        fit_row(
            &mut out,
            &cam,
            1.,
            Vec3::Y,
            &Shadows::new().distance(far),
            7,
            None,
        );
    }
    // Public invariant probes can run before producer validation. Rust's
    // take(n) computes at most three matrices with the original divisor.
    for count in [0, 3, 4, 5, u32::MAX] {
        for lens in [Lens::perspective(1., 0.125), Lens::orthographic(4.)] {
            let camera = Camera::new(Pose::IDENTITY, lens);
            let sh = Shadows::new().cascades(count).distance(50.);
            fit_row(&mut out, &camera, 1., Vec3::Y, &sh, 7, None);
        }
    }
    // At exactly |y| == 0.99 the original switches the basis to X.
    let y = 0.99f32.to_bits();
    for bits in [y - 1, y, y + 1] {
        for sign in [-1.0, 1.0] {
            let c = Camera::new(Pose::IDENTITY, Lens::perspective(1., 0.125));
            let toward = Vec3::new(0.14106736, sign * f32::from_bits(bits), 0.);
            fit_row(&mut out, &c, 1., toward, &Shadows::new(), 7, None);
        }
    }
    std::fs::write("fits.bin", out).unwrap();
}
