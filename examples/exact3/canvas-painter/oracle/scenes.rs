use exact_canvas::list::{Op, Op::*, Writer};
use exact_canvas_painter::{CanvasError, Context, Image};
use exact_gpu_painter::*;
include!("trace.rs");

fn draw(cx: &mut Context, seq: &[(Op, &[f64])]) {
    let mut w = Writer::new();
    for &(op, v) in seq {
        w.op(op, v)
    }
    let list = w.finish();
    cp_trace::trace(&[&list], 0, &cx.translate(&[&list]));
}

fn main() {
    let fresh = || {
        cp_trace::init([64; 2]);
        Context::new([64; 2]).unwrap()
    };
    let mut cx = fresh();
    let image = Image {
        width: 2,
        height: 2,
        pixels: vec![
            [10, 20, 30, 255],
            [20, 0, 0, 50],
            [90, 60, 30, 124],
            [0, 0, 0, 255],
        ],
    };
    cp_trace::add("a", &image);
    let answer = cx.add_image("a", image);
    cp_trace::added(&answer);
    draw(
        &mut cx,
        &[
            (ImageOp, &[1., 97.]),
            (DrawImage, &[1., 0., 0., 2., 2., 0., 0., 9., 9.]),
        ],
    );
    draw(
        &mut cx,
        &[
            (Pattern, &[4., 1., 0.]),
            (FillPattern, &[4.]),
            (FillRect, &[1., 1., 5., 5.]),
        ],
    );
    draw(
        &mut cx,
        &[
            (PatternTransform, &[4., 2., 0., 0., 2., 0., 0.]),
            (FillText, &[]),
        ],
    );
    draw(&mut cx, &[(FillRect, &[1., 1., 5., 5.])]);
    draw(
        &mut fresh(),
        &[
            (SetTransform, &[1.1875, 0.125, 0.25, 0.925, 2., 4.]),
            (ClearRect, &[0., 0., 30., 30.]),
        ],
    );
    for (op, values) in [
        (RadialGradient, vec![1., 24., 20., 4., 29., 28., 35.]),
        (ConicGradient, vec![1., 2. / 3., 32., 32.]),
        (LinearGradient, vec![1., 0., 0., 50., 0.]),
    ] {
        let mut cx = fresh();
        draw(
            &mut cx,
            &[
                (op, &values),
                (ColorStop, &[1., 1., 0., 0., 255., 1.]),
                (ColorStop, &[1., 0., 255., 0., 0., 1.]),
                (FillGradient, &[1.]),
                (FillRect, &[0., 0., 64., 64.]),
            ],
        );
        draw(
            &mut cx,
            &[
                (ColorStop, &[1., 0., 0., 255., 0., 1.]),
                (Composite, &[9.]),
                (FillRect, &[0., 0., 64., 64.]),
            ],
        );
    }
    draw(
        &mut fresh(),
        &[
            (LineCap, &[1.]),
            (LineJoin, &[1.]),
            (LineWidth, &[4.]),
            (MoveTo, &[2., 2.]),
            (LineTo, &[10., 3.]),
            (LineTo, &[14., 14.]),
            (Stroke, &[]),
        ],
    );
    draw(
        &mut fresh(),
        &[
            (ShadowColor, &[0., 0., 0., 1.]),
            (ShadowBlur, &[2048.]),
            (FillRect, &[0., 0., 1., 1.]),
        ],
    );
    // A 0.3 radius moves both far centres by one ulp.
    draw(
        &mut fresh(),
        &[
            (LineCap, &[1.]),
            (LineWidth, &[0.6]),
            (MoveTo, &[1., 1.]),
            (LineTo, &[1., 1.]),
            (Stroke, &[]),
        ],
    );
    for width in [0.12, 0.6, 2.3] {
        draw(
            &mut fresh(),
            &[
                (LineWidth, &[width]),
                (MoveTo, &[-3., 0.]),
                (LineTo, &[0., 0.]),
                (LineTo, &[3., 4.]),
                (Stroke, &[]),
            ],
        );
    }
    // Independent multi-fault lists distinguish validation priority.
    let g = (LinearGradient, &[4., 0., 0., 1., 0.][..]);
    let rect = (FillRect, &[0., 0., 3., 4.][..]);
    let shade = (ShadowColor, &[12., 34., 56., 1.][..]);
    let transparent = (ShadowColor, &[0., 0., 0., 0.][..]);
    let mut errors = fresh();
    let bad: &[&[(Op, &[f64])]] = &[
        &[(LineWidth, &[f64::MAX]), (LineWidth, &[0.])],
        &[(LineWidth, &[0.]), (LineWidth, &[f64::MAX])],
        &[(MiterLimit, &[-1.])],
        &[(LineJoin, &[3.])],
        &[(FillText, &[f64::INFINITY])],
        &[(StrokeText, &[f64::NAN])],
        &[(RadialGradient, &[-1., 0., 0., 1., 0., 1., -1.])],
        &[(ColorStop, &[-1., 2., 600., 0., 0., 1.])],
        &[(ColorStop, &[1., 0., 600., 0., 0., 1.])],
        &[g, (ColorStop, &[4., 0., 600., 0., 0., 1.])],
        &[(Pattern, &[-1., -1., 4.])],
        &[(Pattern, &[1., 0., 4.])],
        &[(Pattern, &[1., -1., 0.])],
        &[(ImageOp, &[1., 97.]), (Pattern, &[1., 1., 0.])],
        &[(ImageOp, &[1., 97.]), (ImageOp, &[1., 98.])],
        &[(PatternTransform, &[6., 1., 0., 0., 1., 0., 0.])],
        &[(DrawImage, &[1., 0., 0., 0., 0., 0., 0., 0., 0.])],
        &[(ImageSmoothing, &[1., 3.])],
        &[(ShadowBlur, &[-1.])],
        &[shade, (ShadowBlur, &[f64::MAX]), rect],
        &[shade, (ShadowOffset, &[f64::MAX, 0.]), rect],
        &[shade, (ShadowBlur, &[2.]), (Composite, &[1.]), rect],
        &[
            g,
            (FillGradient, &[4.]),
            shade,
            (ShadowBlur, &[2.]),
            (Composite, &[1.]),
            rect,
        ],
        &[(PutImageData, &[1., 1., 0., -1.])],
        &[(PutImageData, &[0., 0., 2., 2., 4294967296.])],
        &[(FillRect, &[3.0e38, 0., 3.0e38, 1.])],
        &[(SetTransform, &[1., 0., 0., 1., f64::MAX, 0.]), rect],
        &[(FillGradient, &[4.])],
    ];
    for ops in bad {
        draw(&mut errors, ops);
    }
    draw(&mut errors, &[rect]);

    // Repeated draws must hit the cache until a style or transform changes.
    let mut path = fresh();
    draw(
        &mut path,
        &[
            (MoveTo, &[1., 2.]),
            (LineTo, &[1., 2.]),
            (LineTo, &[5., 2.]),
            (LineTo, &[5., 7.]),
            (LineTo, &[1., 2.]),
            (ClosePath, &[]),
            (Stroke, &[]),
        ],
    );
    draw(
        &mut path,
        &[
            (Stroke, &[]),
            (LineWidth, &[1.25]),
            (Stroke, &[]),
            (SetTransform, &[2., 0., 0., 1., 0., 0.]),
            (Stroke, &[]),
        ],
    );
    draw(
        &mut path,
        &[(Save, &[]), (Clip, &[0.]), (Save, &[]), (Clip, &[1.])],
    );
    draw(&mut path, &[(Restore, &[]), (Reset, &[]), rect]);
    for ops in [
        &[(StrokeRect, &[5., 3., -2., 2.][..])][..],
        &[(FillRect, &[5., 3., -2., 2.])],
        &[(StrokeRect, &[2., 0., 0., 6.])],
        &[(StrokeRect, &[2., 0., 6., 0.])],
        &[(StrokeRect, &[2., 0., 0., 0.])],
        &[(ClearRect, &[-2., -1., 6., 68.])],
        &[
            (LineCap, &[2.]),
            (MoveTo, &[2., 1.]),
            (ClosePath, &[]),
            (Stroke, &[]),
        ],
        &[
            (MoveTo, &[1., 1.]),
            (MoveTo, &[2., 2.]),
            (LineTo, &[4., 5.]),
            (Stroke, &[]),
        ],
        &[
            (LineJoin, &[2.]),
            (LineCap, &[2.]),
            (StrokeColor, &[128., 2., 0., 1.]),
            (StrokeRect, &[1., 2., 6., 8.]),
        ],
        &[transparent, (ShadowBlur, &[2.]), rect],
        &[shade, (ShadowOffset, &[0., 1.]), rect],
        &[shade, (ShadowOffset, &[1., 0.]), rect],
        &[shade, (ShadowBlur, &[1.0e7]), rect],
        &[(PutImageData, &[64., 0., 1., 1., 42.])],
        &[(PutImageData, &[0., 64., 1., 1., 42.])],
        &[(GlobalAlpha, &[1.]), (Font, &[0.; 9]), rect],
        &[g, (StrokeGradient, &[4.]), (StrokeRect, &[0., 0., 4., 4.])],
        &[
            g,
            (ColorStop, &[4., 0.5, 0., 255., 0., 1.]),
            (ColorStop, &[4., 0.5, 0., 0., 255., 1.]),
            (FillGradient, &[4.]),
            rect,
        ],
        &[
            (RadialGradient, &[4., 0.5, 0.5, 0., 1.5, 0.5, 1.]),
            (ColorStop, &[4., 0., 0., 0., 255., 1.]),
            (FillGradient, &[4.]),
            rect,
        ],
        &[
            (RadialGradient, &[4., 0.5, 0.5, 0., 0.5, 0.5, 2.]),
            (ColorStop, &[4., 0., 0., 0., 255., 1.]),
            (FillGradient, &[4.]),
            rect,
        ],
    ] {
        draw(&mut fresh(), ops);
    }
    draw(
        &mut fresh(),
        &[
            (MoveTo, &[1., 1.]),
            (QuadTo, &[2., 6., 4., 4.]),
            (CubicTo, &[6., 1., 9., 2., 7., 7.]),
            (Stroke, &[]),
        ],
    );
    for repetition in 0..4 {
        let mut cx = fresh();
        let image = Image {
            width: 2,
            height: 2,
            pixels: vec![
                [10, 20, 30, 255],
                [20, 0, 0, 50],
                [90, 60, 30, 124],
                [0, 0, 0, 255],
            ],
        };
        cp_trace::add("a", &image);
        cp_trace::added(&cx.add_image("a", image));
        draw(
            &mut cx,
            &[
                (ImageOp, &[1., 97.]),
                (Pattern, &[1., 1., repetition as f64]),
                (PatternTransform, &[1., 1., 0., 0., 1., 0.25, -0.75]),
                (StrokePattern, &[1.]),
                (ImageSmoothing, &[0., 0.]),
                (StrokeRect, &[0., 0., 7., 7.]),
            ],
        );
        let fill = (FillPattern, &[1.][..]);
        let shift = (ShadowOffset, &[1., 1.][..]);
        let high = (ImageSmoothing, &[1., 2.][..]);
        let singular = (PatternTransform, &[1., 0., 0., 0., 0., 0., 0.][..]);
        let blend = (Composite, &[1.][..]);
        draw(&mut cx, &[fill, singular, high, shade, shift, blend, rect]);
        draw(&mut cx, &[fill, high, shade, shift, blend, rect]);
        draw(&mut cx, &[fill, shade, shift, blend, rect]);
        // All three draws were refused. The old transform must still work.
        draw(&mut cx, &[fill, rect]);
        let draw_image = (DrawImage, &[1., 0., 0., 2., 2., 0., 0., 1., 1.][..]);
        draw(&mut cx, &[(ImageSmoothing, &[1., 1.]), draw_image]);
        draw(&mut cx, &[(ImageSmoothing, &[1., 2.]), draw_image]);
        draw(
            &mut cx,
            &[(DrawImage, &[1., 2., 0., 2., 2., 0., 0., 1., 1.])],
        );
        draw(
            &mut cx,
            &[(DrawImage, &[1., 0., 0., 2., 2., 3.0e38, 0., 3.0e38, 1.])],
        );
        draw(
            &mut cx,
            &[(DrawImage, &[1., 0., 0., 2., 2., 0., 0., 0.5, 0.5])],
        );
    }
    // The stop tie changes which colour is selected by a one-ULP error.
    cp_trace::init([4, 2]);
    let mut cx = Context::new([4, 2]).unwrap();
    let edge = 0.5000000596046448;
    let scale = 9.092155828519098e-24;
    draw(
        &mut cx,
        &[
            (
                LinearGradient,
                &[
                    1.,
                    3187865.5,
                    4620071.,
                    5.214769349568049e22,
                    5.491882590039597e22,
                ],
            ),
            (ColorStop, &[1., 0., 255., 0., 0., 1.]),
            (ColorStop, &[1., edge, 255., 0., 0., 1.]),
            (ColorStop, &[1., edge, 0., 0., 255., 1.]),
            (ColorStop, &[1., 1., 0., 0., 255., 1.]),
            (FillGradient, &[1.]),
            (SetTransform, &[scale, 0., 0., 1., 0., 0.]),
            (FillRect, &[0., 0., 4. / scale, 2.]),
        ],
    );
    for (a, rep) in [(1e-308, 0.), (-1e-308, 0.), (1e-308, 1.)] {
        cp_trace::init([4, 2]);
        let mut cx = Context::new([4, 2]).unwrap();
        let image = Image {
            width: 2,
            height: 1,
            pixels: vec![[255, 0, 0, 255], [0, 0, 255, 255]],
        };
        cp_trace::add("a", &image);
        cp_trace::added(&cx.add_image("a", image));
        draw(
            &mut cx,
            &[
                (ImageOp, &[1., 97.]),
                (Pattern, &[1., 1., rep]),
                (PatternTransform, &[1., a, 0., 0., 1., 0., 0.]),
                (ImageSmoothing, &[0., 0.]),
                (FillPattern, &[1.]),
                (FillRect, &[0., 0., 4., 2.]),
            ],
        );
    }
    draw(
        &mut fresh(),
        &[
            (ConicGradient, &[1., 0., 0.5, 0.5]),
            (ColorStop, &[1., 0., 255., 0., 0., 1.]),
            (ColorStop, &[1., 1., 0., 0., 255., 1.]),
            (FillGradient, &[1.]),
            rect,
        ],
    );
    // drawImage rejects exact zeros before clipping and narrowing.
    for (sw, sh, dw, dh) in [
        (1., 1., f64::from_bits(1), 4.),
        (1., 1., 4., 1e-46),
        (1e60, 1., 4., 4.),
        (1., 1., 1e-30, 4.),
        (1., 1e60, 4., 4.),
        (1., 1., 0., 4.),
        (1., 1., -1e-46, -1e-46),
    ] {
        cp_trace::init([8, 8]);
        let mut cx = Context::new([8, 8]).unwrap();
        let image = Image { width: 1, height: 1, pixels: vec![[9, 8, 7, 255]] };
        cp_trace::add("s", &image);
        cp_trace::added(&cx.add_image("s", image));
        draw(&mut cx, &[
            (ImageOp, &[7., 115.]),
            (DrawImage, &[7., 0., 0., sw, sh, 2., 3., dw, dh]),
        ]);
    }
    // Missing colors return transparent black before global alpha is applied.
    for (op, coords, stop) in [
        (LinearGradient, &[1., 0., 0., 4., 0.][..], false),
        (LinearGradient, &[1., 0., 0., 0., 0.][..], true),
        (RadialGradient, &[1., 0., 0., 0., 1., 0., 0.][..], true),
        (LinearGradient, &[1., 0., 0., 4., 0.][..], true),
    ] {
        cp_trace::init([4, 2]);
        let mut cx = Context::new([4, 2]).unwrap();
        let mut seq = vec![(op, coords)];
        if stop {
            seq.push((ColorStop, &[1., 0., 1., 7., 255., 1.]));
        }
        seq.extend_from_slice(&[
            (FillGradient, &[1.][..]),
            (GlobalAlpha, &[-0.]),
            (FillRect, &[0., 0., 4., 2.]),
        ]);
        draw(&mut cx, &seq);
    }
    // Reassociating the translation in the overflow branch changes alpha.
    cp_trace::init([7, 9]);
    draw(&mut Context::new([7, 9]).unwrap(), &[
        (LinearGradient, &[1., 2.2117445191860224e16, 4.709420219744545e-29,
                           -0., 5.55702639815597e30]),
        (ColorStop, &[1., 0., 1., 7., 255., 0.]),
        (ColorStop, &[1., 0.5, 1., 255., 255., 0.5]),
        (FillGradient, &[1.]),
        (FillRect, &[0., 0., 9., 9.]),
    ]);
    draw(&mut fresh(), &[(ClearRect, &[0., 3e38, 1., 3e38])]);
    cp_trace::init([4, 2]);
    let mut cx = Context::new([4, 2]).unwrap();
    let image = Image { width: 1, height: 1, pixels: vec![[9, 8, 7, 255]] };
    cp_trace::add("s", &image);
    cp_trace::added(&cx.add_image("s", image));
    draw(&mut cx, &[
        (ImageOp, &[7., 115.]),
        (DrawImage, &[7., 0., 0., 1., 1., 0.5, 0., 2., 1.]),
    ]);
    cp_trace::init([7, 9]);
    draw(&mut Context::new([7, 9]).unwrap(), &[
        (GlobalAlpha, &[0.25]),
        (Composite, &[1.]),
        (FillColor, &[255., -0., 215., -0.]),
        (FillRect, &[0., 0., 9., 9.]),
    ]);
    for alpha in [-0., 0.] {
        draw(&mut fresh(), &[
            (GlobalAlpha, &[alpha]),
            (Composite, &[2.]),
            (LinearGradient, &[1., 0., 0., 4., 0.]),
            (ColorStop, &[1., 0., 255., 0., 0., 1.]),
            (FillGradient, &[1.]),
            (FillRect, &[0., 0., 4., 2.]),
        ]);
    }
    // At (9,7) t is 9.5/64. The alpha channel exposes a premature
    // narrowing of numerator and denominator for decimal stop positions.
    for (lo, hi) in [(0.1, 0.3), (0.125, 0.375)] {
        draw(&mut fresh(), &[
            (LinearGradient, &[1., 0., 0., 64., 0.]),
            (ColorStop, &[1., lo, 255., 0., 0., 0.]),
            (ColorStop, &[1., hi, 0., 0., 255., 1.]),
            (FillGradient, &[1.]),
            (FillRect, &[0., 0., 64., 64.]),
        ]);
    }
}
use Op::Image as ImageOp;
