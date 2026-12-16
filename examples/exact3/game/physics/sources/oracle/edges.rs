// These calls go through the original Rust entry points in each tier.
fn exceptional_windows() {
    let b = Window {
        min: Vec3::ZERO,
        max: Vec3::new(10., 20., 30.),
    };
    let previous = Pose {
        translation: Vec3::new(1., -2., 3.),
        rotation: Quat {
            x: 0.149429,
            y: 0.149429,
            z: 0.149429,
            w: 0.965926,
        },
        ..Pose::IDENTITY
    };
    let mut current = Pose::IDENTITY;
    current.rotation.x = f32::NAN;
    windows(b, Motion::Advance { previous, current }, false, |_| {});
    // The audit printed the quaternion to six decimal places. Also
    // keep the full binary32 rotation by 30 degrees about (1, 1, 1).
    let previous = Pose {
        rotation: Quat {
            x: 0.14942925,
            y: 0.14942925,
            z: 0.14942925,
            w: 0.9659258,
        },
        ..previous
    };
    windows(b, Motion::Advance { previous, current }, false, |_| {});
    // Give every coordinate of both poses and both boxes an independent
    // exceptional input, with finite neighbours that expose a dropped lane.
    let xyz = |a: &[f32]| Vec3::new(a[0], a[1], a[2]);
    let area = |a: &[f32]| Window {
        min: xyz(a),
        max: xyz(&a[3..]),
    };
    let placed = |a: &[f32]| Pose {
        translation: xyz(a),
        rotation: Quat {
            x: a[3],
            y: a[4],
            z: a[5],
            w: a[6],
        },
        scale: xyz(&a[7..]),
    };
    for word in [
        0x80000000, 0x7f800000, 0xff800000, 0x7fc12345, 1, 0x80000001,
    ] {
        let value = f32::from_bits(word);
        for index in 0..26 {
            let mut data = [
                1., -2., 3., 0.5, 0.5, 0.5, 0.5, 1., 1., 1., -7., 5., 8., 0., 0., 0., 1., 1., 1.,
                1., -1., -2., -3., 4., 5., 6.,
            ];
            data[index] = value;
            let m = Motion::Advance {
                previous: placed(&data),
                current: placed(&data[10..]),
            };
            let local = area(&data[20..]);
            let planar = index % 2 == 1;
            windows(local, m, planar, |_| {});
            at_end(local, m, planar);
        }
        for index in 0..12 {
            let mut d = [-1., -2., -3., 4., 5., 6., -4., -1., -2., 8., 3., 9.];
            d[index] = value;
            union(area(&d), area(&d[6..]));
        }
    }
}

// This separate stream must be regenerated in the consumer's test profile.
// The min/max instructions Rust selects can differ even between profiles.
fn tie_observations() {
    let point = |v| Window {
        min: Vec3::splat(v),
        max: Vec3::splat(v),
    };
    let wide = Window {
        min: Vec3::ZERO,
        max: Vec3::new(10., 20., 30.),
    };
    let mixed = Window {
        min: Vec3::splat(-0.),
        max: Vec3::ZERO,
    };
    let mut bytes = Vec::new();
    let mut emit = |a: Window, b: Window| {
        let out = reference::union(std::hint::black_box(a), std::hint::black_box(b));
        for w in [2u32, 12, 6]
            .into_iter()
            .chain(bounds(a))
            .chain(bounds(b))
            .chain(bounds(out))
        {
            bytes.extend_from_slice(&w.to_le_bytes());
        }
    };
    for a in [0., -0.] {
        for b in [0., -0.] {
            emit(point(a), point(b));
        }
    }
    for (a, b) in [
        (wide, mixed),
        (
            Window {
                min: Vec3::splat(-0.),
                ..wide
            },
            Window {
                min: Vec3::ZERO,
                max: Vec3::splat(-0.),
            },
        ),
        (point(f32::NAN), wide),
        (point(f32::INFINITY), point(f32::NEG_INFINITY)),
        (point(f32::from_bits(1)), point(f32::from_bits(0x80000001))),
        (point(f32::NAN), point(f32::NAN)),
    ] {
        emit(a, b);
        emit(b, a);
    }
    let dir = std::path::PathBuf::from(std::env::var_os("PS_DEFAULTS").unwrap());
    std::fs::write(
        dir.join(format!("zero-{}.bin", env!("CARGO_PKG_NAME"))),
        bytes,
    )
    .unwrap();
}
