include!(concat!(
    env!("RUST_TREE"),
    "/game/core/tests/lens_validation.rs"
));

fn exercise(path: u8, field: u8, value: f32) {
    let mut v = invalid(field, value);
    // Exercise overlapping failures in the original validation order.
    if path == 5 {
        let both = Vec2::new(f32::INFINITY, f32::NEG_INFINITY);
        #[allow(unreachable_patterns)]
        match &mut v {
            Lens::Orthographic { shift, .. } => *shift = both,
            Lens::Perspective { shift, near, .. } => {
                *shift = both;
                if field == 3 { *near = 0.; }
            }
            _ => unreachable!(),
        }
    }
    let result = std::panic::catch_unwind(|| match path {
        0 => {
            Camera::new(Pose::IDENTITY, v);
        }
        1 => {
            v.with_shift(Vec2::new(f32::NAN, 0.));
        }
        2 | 3 => {
            let s = Sim::new::<Scene>(
                Invalid {
                    field,
                    value,
                    rig: path == 3,
                },
                1,
                Identity::default(),
            )
            .unwrap();
            let mut view = View::new(
                ViewId(0),
                Size {
                    width: 100.,
                    height: 100.,
                },
                1.,
            );
            s.view(&mut view, &Settings::default());
        }
        _ => v.validate(),
    });
    let field_error = match result {
        Ok(()) => 0,
        Err(e) => {
            let s = e.downcast_ref::<String>().unwrap();
            assert!(s.contains("use") && s.contains("finite"), "{s}");
            1 + ["height", "fov_y", "near", "shift.x", "shift.y"]
                .iter()
                .position(|f| s.starts_with(&format!("lens {f}=")))
                .unwrap()
        }
    };
    #[allow(unreachable_patterns)]
    let (a, b, mut x, mut y) = match v {
        Lens::Orthographic { height, shift, .. } => (height, 0., shift.x, shift.y),
        Lens::Perspective {
            fov_y, near, shift, ..
        } => (fov_y, near, shift.x, shift.y),
        _ => unreachable!(),
    };
    if path == 1 {
        x = f32::NAN;
        y = 0.;
    }
    println!(
        "lens {path} {} {} {} {} {} {field_error}",
        u32::from(field >= 3),
        a.to_bits(),
        b.to_bits(),
        x.to_bits(),
        y.to_bits()
    );
}
pub fn record() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut seed = 192837u32;
    for field in 0..7 {
        for value in [
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            0.,
            -1.,
            core::f32::consts::PI,
            f32::from_bits(0x40490fda),
            f32::from_bits(1),
            -0.,
            f32::MAX,
            0.3,
        ] {
            for path in 0..4 {
                exercise(path, field, value);
            }
        }
        for _ in 0..16 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            exercise(4, field, f32::from_bits(seed));
        }
    }
    for field in [0, 1, 3, 4, 5] {
        exercise(5, field, 0.);
    }
    std::panic::set_hook(hook);
}
