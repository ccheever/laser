use exact_core_layout::math::MathOp;
pub fn math_words(op: MathOp) -> [u64; 5] {
    use MathOp::*;
    match op {
        Auto => [0, 0, 0, 0, 0],
        InputPx => [1, 0, 0, 0, 0],
        Points(a) => [2, a.to_bits() as u64, 0, 0, 0],
        Percent(a) => [3, a.to_bits() as u64, 0, 0, 0],
        Number(a) => [4, a.to_bits() as u64, 0, 0, 0],
        Calc(a, b) => [5, a.to_bits() as u64, b.to_bits() as u64, 0, 0],
        Env(a, b) => [6, a as u64, b.to_bits() as u64, 0, 0],
        Viewport(a, b) => [7, a as u64, b.to_bits() as u64, 0, 0],
        Rem(a) => [8, a.to_bits() as u64, 0, 0, 0],
        Px(a) => [9, a.to_bits() as u64, 0, 0, 0],
        PercentF64(a) => [10, a.to_bits() as u64, 0, 0, 0],
        ViewportF64(a, b) => [11, a as u64, b.to_bits() as u64, 0, 0],
        Container(a, b) => [12, a as u64, b.to_bits() as u64, 0, 0],
        EnvInset(a) => [13, a as u64, 0, 0, 0],
        LocalInset(a) => [14, a as u64, 0, 0, 0],
        LocalRegion(a, b) => [15, a as u64, b as u64, 0, 0],
        KeyboardBottom => [16, 0, 0, 0, 0],
        Region(a, b) => [17, a as u64, b as u64, 0, 0],
        RegionPlus(a, b, c) => [18, a as u64, b as u64, c.to_bits() as u64, 0],
        Segment(a, b, c) => [19, a as u64, b as u64, c as u64, 0],
        SegmentPlus(a, b, c, d) => [20, a as u64, b as u64, c as u64, d.to_bits() as u64],
        Sum(a, b) => [21, a as u64, b as u64, 0, 0],
        Product(a, b) => [22, a as u64, b as u64, 0, 0],
        Negate(a) => [23, a as u64, 0, 0, 0],
        Invert(a) => [24, a as u64, 0, 0, 0],
        Min(a, b) => [25, a as u64, b as u64, 0, 0],
        Max(a, b) => [26, a as u64, b as u64, 0, 0],
        Clamp(a, b, c) => [27, a as u64, b as u64, c as u64, 0],
    }
}
