// Rotate all exceptional classes through every coordinate independently.
fn sample(i: u32, salt: u32, seed: &mut u32) -> f32 {
    let bits = next(seed);
    f32::from_bits(match (i + salt) % 32 {
        0 => 0,
        1 => 0x80000000,
        2 => 0x7f800000,
        3 => 0xff800000,
        4 => 0x7f800001,
        5 => 0xffffffff,
        6 => 1,
        7 => 0x80000001,
        8 => 0x40490fdb,
        9 => 0x40490fda,
        10 => 0x3f000000,
        11 => 0x4f800000,
        _ => bits,
    })
}

fn same(a: f32, b: f32, i: u32) {
    assert!(
        (a.is_nan() && b.is_nan()) || a.to_bits() == b.to_bits(),
        "case {i}: got {:08x}, expected {:08x}",
        a.to_bits(),
        b.to_bits()
    );
}

fn floats(i: u32, seed: &mut u32) -> k::GcRect {
    let x = sample(i, 0, seed);
    let y = sample(i, 3, seed);
    let width = sample(i, 6, seed);
    let height = sample(i, 9, seed);
    let scale = sample(i, 12, seed);
    let rect = k::GcRect {
        x,
        y,
        width,
        height,
    };
    same(
        k::gc_views_extent(width, x, y).unwrap(),
        (width - x - y).max(0.),
        i,
    );
    assert_eq!(
        k::gc_views_pixels(width, scale).unwrap(),
        (width * scale + 0.5) as u32,
        "pixels {i}"
    );
    let perspective = (i / 32) % 2 == 0;
    let code =
        if !width.is_finite() || width <= 0. || (perspective && width >= std::f32::consts::PI) {
            if perspective {
                2
            } else {
                1
            }
        } else if perspective && (!height.is_finite() || height <= 0.) {
            3
        } else if !x.is_finite() {
            4
        } else if !y.is_finite() {
            5
        } else {
            0
        };
    assert_eq!(
        k::gc_views_lens(perspective, width, height, x, y).unwrap(),
        code,
        "lens {i}"
    );
    let at = k::GcRigTick {
        size: k::GcSize {
            width: sample(i, 16, seed),
            height: sample(i, 20, seed),
        },
        safe: rect,
        tick: k::GcTick { value: 42 },
        ..Default::default()
    };
    let mut time = k::GcViewsTimeline::default();
    let mut key = k::GcViewsKey::default();
    assert_eq!(
        k::gc_views_live_project(&mut time, &mut key, &at, scale, 3, true, false).unwrap(),
        1,
        "step {i}"
    );
    for (a, b) in [
        (key.scale, scale),
        (key.at.size.width, at.size.width),
        (key.at.size.height, at.size.height),
        (key.at.safe.x, x),
        (key.at.safe.y, y),
        (key.at.safe.width, width),
        (key.at.safe.height, height),
    ] {
        same(a, b, i);
    }
    let identical = [scale, at.size.width, at.size.height, x, y, width, height]
        .iter()
        .all(|n| !n.is_nan());
    let action = if width == 0. || height == 0. {
        2
    } else if identical {
        0
    } else {
        3
    };
    assert_eq!(
        k::gc_views_live_project(&mut time, &mut key, &at, scale, 3, true, true).unwrap(),
        action,
        "repeat {i}"
    );
    rect
}
