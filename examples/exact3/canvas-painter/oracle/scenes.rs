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
}
use Op::Image as ImageOp;
