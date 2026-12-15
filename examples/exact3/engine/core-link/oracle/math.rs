use super::math_words::math_words;
use exact_core_layout::math::{MathOp::*, ViewportAxis as Axis};
pub fn cases() {
    for op in [
        Auto,
        InputPx,
        Points(-0.0),
        Percent(1.5),
        Number(f64::from_bits(0x7ff80000000000ab)),
        Calc(2.25, -3.5),
        Env(1, 4.),
        Viewport(Axis::Width, 0.),
        Rem(15.),
        Px(-2.5),
        PercentF64(20.),
        ViewportF64(Axis::Height, 0.1),
        Container(Axis::Min, -0.),
        Container(Axis::Max, 2.),
        EnvInset(3),
        LocalInset(0),
        LocalRegion(4, 2),
        KeyboardBottom,
        Region(1, 0),
        RegionPlus(2, 1, 0.5),
        Segment(5, 1, 2),
        SegmentPlus(0, 255, 1, -7.),
        Sum(0, 65535),
        Product(3, 6),
        Negate(65535),
        Invert(0),
        Min(2, 11),
        Max(4, 5),
        Clamp(65535, 0, 65535),
        Points(f32::from_bits(0x7fa01e30)),
        Px(f64::NEG_INFINITY),
        Calc(f32::from_bits(1), f32::INFINITY),
    ] {
        println!(
            "{}",
            serde_json::json!([
                "math",
                math_words(op),
                probes::format_op(op),
                probes::reads_env(&[Auto, op])
            ])
        );
    }
    for kind in 0..3 {
        for (size, fixed) in [
            (1, 0),
            (0, 0),
            (6, 4),
            (65534, 65533),
            (65535, 65534),
            (65536, 65535),
        ] {
            let (root, added) = probes::combine(kind, size, fixed);
            let added = added.into_iter().map(math_words).collect::<Vec<_>>();
            println!(
                "{}",
                serde_json::json!(["combine", kind, size, fixed, root, added])
            );
        }
    }
}
