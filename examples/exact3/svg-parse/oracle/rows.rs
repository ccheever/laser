use exact_svg_parse as r;
pub fn bits(x: f32) -> u32 {
    if x.is_nan() {
        f32::NAN.to_bits()
    } else {
        x.to_bits()
    }
}
pub fn segments(path: &r::Path) -> Vec<u32> {
    use r::Seg::*;
    path.0
        .iter()
        .flat_map(|s| match *s {
            Move(x, y) => [1, 0, 0, 0, 0, bits(x), bits(y)],
            Line(x, y) => [2, 0, 0, 0, 0, bits(x), bits(y)],
            Cubic(a, b, c, d, x, y) => [3, bits(a), bits(b), bits(c), bits(d), bits(x), bits(y)],
            Close => [4, 0, 0, 0, 0, 0, 0],
        })
        .collect()
}
