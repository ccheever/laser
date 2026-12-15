use exact_core_layout::math::{eval_font_ops, MathOp, ViewportAxis};

fn fonts() {
    use MathOp::*;
    use ViewportAxis::{Height, Width};
    let measure = |ops: &[MathOp], root: u16, viewport: [f32; 2]| {
        let mut src = font_words(ops, root, viewport, 17.25, 19.);
        // Only mixed zero pairs can distinguish target min/max rules.
        if viewport[0] != 0.0
            || viewport[1] != 0.0
            || viewport[0].to_bits() == viewport[1].to_bits()
        {
            src[0] = root as u32;
        }
        let dst = eval_font_ops(ops, root, viewport, 17.25, 19.).map_or([0; 3], |f| {
            [
                1,
                f.points.to_bits(),
                f.reads_root as u32
                    | ((f.reads_parent as u32) << 1)
                    | ((f.reads_viewport as u32) << 2),
            ]
        });
        emit(8, &src, &dst);
    };
    let eval = |ops: &[MathOp], root: u16| measure(ops, root, [321.5, 753.25]);
    for a in [ViewportAxis::Min, ViewportAxis::Max] {
        for vp in [
            [-0.0, 0.0],
            [0.0, -0.0],
            [-0.0, -0.0],
            [0.0, 0.0],
            [f32::NAN, 2.],
            [3., f32::NAN],
        ] {
            for op in [Viewport(a, 100.), Container(a, 100.), ViewportF64(a, 100.)] {
                measure(&[Invert(1), op], 0, vp);
            }
        }
    }
    for op in [Min(2, 2), Max(2, 2)] {
        eval(&[Invert(1), op, Px(-0.0), Px(0.0)], 0);
        eval(&[Invert(1), op, Px(0.0), Px(-0.0)], 0);
    }
    for v in [33554428., 33554430., 33554431., 33554432., 33554433.] {
        eval(&[Px(v)], 0);
    }
    for v in [
        Auto,
        InputPx,
        Points(12.25),
        Percent(70.),
        Number(-33.),
        Calc(50., 1.5),
        Env(3, 2.75),
        Env(4, 1.),
        Rem(1.77),
        Px(f64::INFINITY),
        Px(1.23456789),
        PercentF64(53.),
        EnvInset(1),
        EnvInset(4),
        LocalInset(3),
        LocalInset(4),
        LocalRegion(4, 3),
        LocalRegion(5, 0),
        KeyboardBottom,
        Region(9, 3),
        Region(2, 4),
        RegionPlus(1, 2, 3.75),
        Segment(0, 0, 0),
        SegmentPlus(2, 0, 0, 1.),
        Sum(1, 0),
        Product(1, 0),
        Sum(65535, 1),
        Min(1, 0),
        Max(1, 0),
        Negate(1),
        Invert(2),
    ] {
        eval(&[v], 0);
    }
    eval(&[], 0);
    for a in [Width, Height, ViewportAxis::Min, ViewportAxis::Max] {
        for op in [Viewport(a, 17.5), ViewportF64(a, 15.432), Container(a, 25.)] {
            eval(&[op], 0);
        }
    }
    let m = u16::MAX;
    for op in [
        Sum(1, 3),
        Product(1, 3),
        MathOp::Max(1, 3),
        MathOp::Min(1, 3),
        Clamp(1, 2, 3),
        Clamp(m, 2, 3),
        Clamp(1, 2, m),
        Clamp(m, 2, m),
    ] {
        eval(&[op, Rem(1.), Viewport(Height, 8.), Percent(25.)], 0);
        eval(&[op, Points(25.), Points(6.), Points(100.)], 0);
        eval(&[op, Points(1.), Points(18.), Points(10.)], 0);
    }
    eval(&[Number(-2.), Negate(0), Invert(1), Product(1, 2)], 3);
    eval(&[Invert(1), Number(0.)], 0);
    eval(&[Negate(1), Number(-12.)], 0);
    eval(
        &[
            Sum(1, 2),
            Rem(2.),
            Product(3, 2),
            ViewportF64(Width, 12.),
            Percent(10.),
        ],
        0,
    );
    eval(&[MathOp::Max(1, 2), Points(8.), Px(f64::NAN)], 0);
    eval(&[MathOp::Min(1, 2), Px(f64::NAN), Points(8.)], 0);
    eval(&[Sum(1, 2), Points(2.), Auto], 0);
}
