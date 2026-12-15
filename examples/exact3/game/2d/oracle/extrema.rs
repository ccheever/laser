// The harness inserts the pinned HudAnchor and place_one loop below.
// All inputs and outputs remain f32. The K bindings carry their bit patterns.
#[derive(Clone, Copy)]
pub struct Size {
    width: f32,
    height: f32,
}
#[derive(Clone, Copy)]
pub struct Insets {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}
#[derive(Clone, Copy)]
pub struct Vec2 {
    x: f32,
    y: f32,
}
impl Vec2 {
    fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

// ANCHOR

fn project(points: [[f32; 2]; 4]) -> [f32; 4] {
    let [x0, y0, x1, y1] = [0.0, 0.0, 1.0, 1.0];
    let mut iter = points.into_iter();
    let mut project = |_: f32, _: f32| {
        let [x, y] = iter.next().unwrap();
        [x, y, 0.5]
    };
    // CORNERS
    rect
}

// A sign difference is only permitted on zero when both signs were
// competing at that particular extremum. Never relax other zero results.
fn check(a: f32, b: u32, mixed: bool, case: usize, inputs: &[f32]) -> usize {
    if a.to_bits() == b || (a.is_nan() && f32::from_bits(b).is_nan()) {
        return 0;
    }
    assert!(
        mixed && a == 0.0 && f32::from_bits(b) == 0.0,
        "case {case} {inputs:?}: Rust {:08x}, K {b:08x}",
        a.to_bits()
    );
    1
}

fn main() {
    use HudAnchor::*;
    let anchors = [
        TopLeft,
        TopCenter,
        TopRight,
        CenterLeft,
        Center,
        CenterRight,
        BottomLeft,
        BottomCenter,
        BottomRight,
    ];
    let values = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::MAX,
        f32::MIN,
        f32::MIN_POSITIVE,
        f32::from_bits(1),
        -f32::from_bits(1),
        0.5,
        3.0,
        16777216.0,
        1.0e30,
        1.0e-8,
    ];
    let mut seed = 0x915a7281u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        values[seed as usize % values.len()]
    };
    let (mut views, mut boxes, mut view_signs, mut box_signs) = (0, 0, 0, 0);
    for i in 0..2_000_000 {
        let tag = i % anchors.len();
        let v = std::array::from_fn(|_| next());
        let [w, h, l, t, r, b, bw, bh, dx, dy] = v;
        let point = anchors[tag].place(
            Size {
                width: w,
                height: h,
            },
            Insets {
                left: l,
                top: t,
                right: r,
                bottom: b,
            },
            Vec2::new(bw, bh),
            Vec2::new(dx, dy),
        );
        let [w0, h0, l0, t0, r0, b0, bw0, bh0, dx0, dy0] = v.map(f32::to_bits);
        let result = k::g2_anchor(tag as u32, w0, h0, l0, t0, r0, b0, bw0, bh0, dx0, dy0).unwrap();
        for (side, end, start, expected, actual) in [
            (tag % 3, w - r, l, point.x, result as u32),
            (tag / 3, h - b, t, point.y, (result >> 32) as u32),
        ] {
            let mixed = side != 0 && end == 0.0 && start == 0.0 && end.to_bits() != start.to_bits();
            view_signs += check(expected, actual, mixed, i, &v);
        }
        views += 1;
        if i % 2 != 0 {
            continue;
        }
        let p = [[w, h], [l, t], [r, b], [bw, bh]];
        let expected = project(p);
        let mut out = [0; 5];
        for (step, [x, y]) in [[0.0, 0.0], [w, h], [l, t], [r, b], [bw, bh], [dx, dy]]
            .into_iter()
            .enumerate()
        {
            let op = k::g2_projection(
                step as u32,
                true,
                x.to_bits(),
                y.to_bits(),
                0x3f000000,
                &mut out,
            )
            .unwrap();
            assert_eq!(op, step as u32 + 1);
        }
        assert_eq!(out[4], 0x3f000000);
        for j in 0..4 {
            let bits = p.map(|q| q[j % 2].to_bits());
            let mixed = bits.contains(&0) && bits.contains(&0x80000000);
            box_signs += check(expected[j], out[j], mixed, i, &v);
            if mixed && expected[j] == 0.0 {
                assert_eq!(out[j], if j < 2 { 0x80000000 } else { 0 });
            }
        }
        boxes += 1;
    }
    println!("{views} {boxes} {view_signs} {box_signs}");
}
