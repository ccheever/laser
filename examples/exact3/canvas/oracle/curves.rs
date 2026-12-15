fn curves() {
    use std::f64::consts::{FRAC_PI_2, TAU};
    for (s, e) in [
        (0., TAU),
        (0.0383, -6.244885307179586),
        (0., FRAC_PI_2),
        (-FRAC_PI_2, 0.),
        (-17., 31.),
        (2., 2.),
        (1e200, 1e200),
        (2., -90.),
    ] {
        for ac in [true, false] {
            let (a, b) = angles(s, e, ac);
            let mut data = vec![ac as u8];
            data.extend(doubles(&[s, e]));
            emit("angle", &data, &doubles(&[a, b]));
        }
    }
    fn curve(op: u8, a: &[f64], r: Option<((f64, f64), Vec<Seg>)>) {
        let mut data = vec![op];
        data.extend(doubles(a));
        let mut out = vec![];
        if let Some(((x, y), segs)) = r {
            out.extend(doubles(&[x, y]));
            for s in segs {
                out.extend(doubles(&match s {
                    Seg::Line(x, y) => [1., 0., 0., 0., 0., x, y],
                    Seg::Cubic(a, b, c, d, x, y) => [2., a, b, c, d, x, y],
                }))
            }
        }
        emit("curve", &data, &out);
    }
    for a in [
        [0., 0., 1., 1., 0., f64::from_bits(0x3e4fffffffffffff), f64::from_bits(0x3e50000000000000), 0.],
        [0., 0., 10., 10., 0., 0., FRAC_PI_2, 0.],
        [0., 0., 10., 10., 0., 0., TAU, 0.],
        [2., 3., 1., 7., 0.5, -2., 1.5, 1.],
        [3., 4., 0., 5., -0.1, 0., TAU, 0.],
        [0., 0., 1., 1., 0., 2., 2., 1.],
    ] {
        curve(
            0,
            &a,
            Some(ellipse(
                a[0],
                a[1],
                a[2],
                a[3],
                a[4],
                a[5],
                a[6],
                a[7] != 0.,
            )),
        );
    }
    for a in [
        [0., 0., 10., 0., 10., 10., 5.],
        [0., 0., 5., 0., 10., 0., 5.],
        [0., 0., 0., 0., 10., 0., 5.],
        [0., 0., 5., 0., 5., -10., 0.],
        [0., 0., 5., 0., 5., -10., 2.],
        [0., 0., 1., 0., 2., 0.0002, 3.],
        [0., 50., 100., 50., 0., 50.0245, 5.],
        [0., 50., 100., 50., 0., 50.0244, 5.],
        [0., 50., 100., 50., 0., 50.01, 5.],
        [0., 50., 100., 50., 0., 50.0001, 5.],
        [0., 50., 100., 50., 0., 50.0000001, 5.],
    ] {
        curve(
            1,
            &a,
            arc_to((a[0], a[1]), (a[2], a[3]), (a[4], a[5]), a[6]),
        );
    }
    let r = [Radius { x: 1., y: 1. }];
    for (w,h) in [(0.,-0.),(-0.,0.)] {
        curve(2, &[-0., -0., w, h, 1., 1.], Some(round_rect(-0., -0., w, h, &r)));
    }
    // Move the argument reduction window across all significant limbs.
    for i in 0..=32 {
        let x=f64::from_bits(((2046-i*31) as u64)<<52);
        let (s,c)=port_math_oracle::Angles::port_sin_cos(x);
        emit("trig",&x.to_le_bytes(),&doubles(&[s,c]));
    }
    let mut seed = 789u32;
    for i in 0..48 {
        let mut a = vec![
            if i & 1 == 0 { 0. } else { 40. },
            0.,
            if i & 1 == 0 { 40. } else { -40. },
            if i & 2 == 0 { 20. } else { -20. },
        ];
        let mut r = vec![];
        for _ in 0..1 + (i / 4) % 4 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let x = if i < 4 { 40. } else { (seed % 32) as f64 };
            let y = if i < 4 {
                40.
            } else {
                ((seed >> 12) % 32) as f64
            };
            r.push(Radius { x, y });
            a.extend([x, y]);
        }
        curve(2, &a, Some(round_rect(a[0], a[1], a[2], a[3], &r)));
    }
}

fn svg_inputs() {
    let mut paths: Vec<&str> = include!(env!("PATHS")).to_vec();
    paths.extend([
        "",
        "m-.25.5 3.4e2-3.5 t1 2 3 4",
        "M0 0 L0,,1",
        "M 2 2a0 1 0 0 1 4 5",
        "M0 0 A2 3 0 2 1 2 3",
        "M0 1 A1 2 0 11 0 1",
        "M 3 3 q-1.5 -2 -3 4 t-4-6 z z",
    ]);
    for s in paths {
        let p = exact_canvas::Path2d::new_with_path_string(s);
        let ctx = Context2d::new();
        ctx.stroke_with_path(&p);
        emit("svg", s.as_bytes(), &ctx.take_lists().concat());
    }
}
