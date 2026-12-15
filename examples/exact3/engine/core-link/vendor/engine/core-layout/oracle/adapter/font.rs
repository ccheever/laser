pub fn font_words(
    ops: &[MathOp],
    root: u16,
    viewport: [f32; 2],
    root_font: f32,
    parent: f32,
) -> Vec<u32> {
    use MathOp::*;
    let mut words = Vec::with_capacity(5 + 5 * ops.len());
    words.extend([
        // Bit 16 describes the target comparator. The root itself is u16.
        root as u32 | (u32::from(cfg!(target_arch = "x86_64")) << 16),
        viewport[0].to_bits(),
        viewport[1].to_bits(),
        root_font.to_bits(),
        parent.to_bits(),
    ]);
    for &op in ops {
        let (tag, a, b, v): (u32, u32, u32, f64) = match op {
            Auto => (0, 0, 0, 0.),
            InputPx => (1, 0, 0, 0.),
            Points(x) => (2, 0, 0, x.into()),
            Percent(x) => (3, 0, 0, x.into()),
            Number(x) => (4, 0, 0, x),
            Calc(p, x) => (5, 0, x.to_bits(), p.into()),
            Env(i, x) => (6, i.into(), 0, x.into()),
            Viewport(i, x) => (7, i as u32, 0, x.into()),
            Rem(x) => (8, 0, 0, x),
            Px(x) => (9, 0, 0, x),
            PercentF64(x) => (10, 0, 0, x),
            ViewportF64(i, x) => (11, i as u32, 0, x),
            Container(i, x) => (12, i as u32, 0, x),
            EnvInset(i) => (13, i.into(), 0, 0.),
            LocalInset(i) => (14, i.into(), 0, 0.),
            LocalRegion(i, j) => (15, i.into(), j.into(), 0.),
            KeyboardBottom => (16, 0, 0, 0.),
            Region(i, j) => (17, i.into(), j.into(), 0.),
            RegionPlus(i, j, x) => (18, i.into(), j.into(), x.into()),
            Segment(i, j, k) => (19, i.into(), j.into(), k.into()),
            SegmentPlus(i, j, k, x) => (20, i.into(), u32::from(j) | (u32::from(k) << 8), x.into()),
            Sum(i, j) => (21, i.into(), j.into(), 0.),
            Product(i, j) => (22, i.into(), j.into(), 0.),
            Negate(i) => (23, i.into(), 0, 0.),
            Invert(i) => (24, i.into(), 0, 0.),
            Min(i, j) => (25, i.into(), j.into(), 0.),
            Max(i, j) => (26, i.into(), j.into(), 0.),
            Clamp(i, j, k) => (27, i.into(), j.into(), f64::from_bits(k as u64)),
        };
        let bits = v.to_bits();
        words.extend([tag, a, b, bits as u32, (bits >> 32) as u32]);
    }
    words
}
