// Exercise one operand at a time with a valid surrounding recording. The
// variable-length records have a representative payload as well as a header.
use Op::*;
use exact_canvas::list::{Op, Writer};

pub const SEED: u64 = 0x5eed0fa0d17;
pub const EDGES: [f64; 9] = [
    -0.,
    0.,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NAN,
    f64::from_bits(1),
    f64::MAX,
    -f64::from_bits(1),
    f64::MIN,
];

pub fn next(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

pub fn value(s: &mut u64) -> f64 {
    let n = next(s);
    match n % 8 {
        0 | 1 => EDGES[(n >> 8) as usize % EDGES.len()],
        2 => f64::from_bits(next(s)),
        3 => f32::from_bits(next(s) as u32) as f64,
        4 => [
            f32::MAX as f64,
            3.402824e38,
            1e300,
            1e-46,
            1e-308,
            1e-30,
            1e-200,
            1e150,
            1e30,
            1e16,
            4294967296.,
            16777217.,
            f32::from_bits(1) as f64,
        ][(n >> 8) as usize % 13],
        _ => ((n >> 8) % 2001) as f64 / 64. - 15.,
    }
}

fn operands(op: Op) -> Vec<f64> {
    match op {
        SetTransform => vec![1., 0., 0., 1., 0., 0.],
        FillColor | StrokeColor | ShadowColor => vec![1., 127., 255., 0.75],
        LineDash => vec![1., 2., 3., 4.],
        LinearGradient => vec![1., 0., 0., 4., 0.],
        RadialGradient => vec![1., 0., 0., 1., 2., 3., 4.],
        ConicGradient => vec![1., 0., 0.5, 0.5],
        ColorStop => vec![1., 0.5, 1., 7., 255., 1.],
        Pattern => vec![1., 7., 0.],
        PatternTransform => vec![1., 1., 0., 0., 1., 0., 0.],
        Image => vec![7., 115.],
        DrawImage => vec![7., 0., 0., 2., 2., 0., 0., 7., 9.],
        PutImageData => vec![1., 1., 1., 1., 255.],
        Font => vec![12., 400., 0., 100., 0., 0., 0., 0., 0., 65.],
        FillText | StrokeText => vec![0., 0., 1., 0., 65.],
        _ => vec![1.; op.arity().unwrap()],
    }
}
pub fn slots() -> Vec<(Op, usize)> {
    let mut all = vec![];
    for op in (0..=255).filter_map(Op::from_code) {
        let n = operands(op).len();
        assert_eq!(op.arity().unwrap_or(n), n);
        all.extend((0..n).map(|k| (op, k)));
    }
    all
}

pub fn one(op: Op, k: usize, v: f64) -> Vec<u8> {
    let mut w = Writer::new();
    match op {
        FillGradient | StrokeGradient | ColorStop => {
            w.op(LinearGradient, &operands(LinearGradient))
        }
        Pattern | PatternTransform | FillPattern | StrokePattern | DrawImage => {
            w.op(Image, &operands(Image));
            if !matches!(op, Pattern | DrawImage) {
                w.op(Pattern, &operands(Pattern));
            }
        }
        ShadowBlur | ShadowOffset => w.op(ShadowColor, &operands(ShadowColor)),
        ShadowColor => w.op(ShadowBlur, &[2.]),
        ImageSmoothing => w.op(Image, &operands(Image)),
        LineTo | QuadTo | CubicTo => w.op(MoveTo, &[0., 0.]),
        PathLineTo | PathQuadTo | PathCubicTo => w.op(PathMoveTo, &[0., 0.]),
        _ => {}
    }
    let mut args = operands(op);
    args[k] = v;
    w.op(op, &args);
    match op {
        LinearGradient | ConicGradient | RadialGradient | ColorStop => w.op(FillGradient, &[1.]),
        Pattern | PatternTransform => w.op(FillPattern, &[1.]),
        Image | ImageSmoothing => w.op(DrawImage, &operands(DrawImage)),
        StrokeColor | StrokeGradient | StrokePattern | LineWidth | LineJoin | LineCap
        | MiterLimit | LineDashOffset => w.op(StrokeRect, &[0., 0., 2., 3.]),
        MoveTo | LineTo | QuadTo | CubicTo => {
            w.op(LineTo, &[1., 2.]);
            w.op(Fill, &[0.]);
        }
        PathMoveTo | PathLineTo | PathQuadTo | PathCubicTo => {
            w.op(PathLineTo, &[1., 2.]);
            w.op(FillPath, &[0.]);
        }
        _ => {}
    }
    w.op(FillRect, &[0., 0., 4., 2.]);
    w.finish()
}

pub fn mixed(i: usize, s: &mut u64) -> Vec<u8> {
    let mut w = Writer::new();
    let pick = next(s);
    let alpha = [
        -0.,
        0.,
        0.25,
        0.5,
        1.,
        f64::from_bits(1),
        f32::from_bits(1) as f64,
    ][pick as usize % 7];
    w.op(GlobalAlpha, &[alpha]);
    w.op(Composite, &[((pick >> 8) % 26) as f64]);
    let kind = i % 10;
    if kind <= 4 {
        let op = [
            LinearGradient,
            RadialGradient,
            ConicGradient,
            LinearGradient,
            RadialGradient,
        ][kind];
        let mut args = operands(op);
        for x in &mut args[1..] {
            *x = value(s);
        }
        if kind == 3 {
            // Keep the first coordinate significant in the overflow branch.
            args[1..].copy_from_slice(&[2.2117445191860224e16, value(s), -0., 5.55702639815597e30]);
        }
        if kind == 4 {
            args[3] = 0.;
            args[6] = 0.;
        }
        w.op(op, &args);
        if pick % 5 != 0 {
            w.op(ColorStop, &[1., 0., 1., 7., 255., 0.]);
            w.op(ColorStop, &[1., 0.5, 1., 255., 255., 0.5]);
            if pick % 3 == 0 {
                w.op(ColorStop, &[1., 0.5, 0., 1., 2., -0.]);
            }
        }
        w.op(FillGradient, &[1.]);
    } else if kind <= 6 {
        w.op(Image, &operands(Image));
        w.op(ImageSmoothing, &[((pick >> 16) & 1) as f64, 0.]);
        if kind == 5 {
            let mut args = operands(DrawImage);
            for _ in 0..2 {
                args[1 + next(s) as usize % 8] = value(s);
            }
            w.op(DrawImage, &args);
            return w.finish();
        }
        w.op(Pattern, &[1., 7., (pick % 4) as f64]);
        let mut args = operands(PatternTransform);
        for _ in 0..2 {
            args[1 + next(s) as usize % 6] = value(s);
        }
        w.op(PatternTransform, &args);
        w.op(FillPattern, &[1.]);
    } else {
        w.op(
            FillColor,
            &[
                255.,
                -0.,
                (pick % 256) as f64,
                if pick % 3 == 0 { -0. } else { 0.75 },
            ],
        );
        if kind == 7 {
            w.op(ShadowColor, &[128., 0., 1., 0.5]);
            w.op(ShadowBlur, &[(pick % 8) as f64]);
            w.op(ShadowOffset, &[value(s), value(s)]);
        }
        if kind == 8 {
            w.op(BeginPath, &[]);
            w.op(MoveTo, &[value(s), value(s)]);
            w.op(LineTo, &[value(s), value(s)]);
            w.op(LineTo, &[1., 0.]);
            w.op(Clip, &[0.]);
        }
    }
    if pick % 4 == 0 {
        let mut t = operands(SetTransform);
        t[next(s) as usize % 6] = value(s);
        w.op(SetTransform, &t);
    }
    w.op(FillRect, &[0., 0., 9., 9.]);
    w.finish()
}
