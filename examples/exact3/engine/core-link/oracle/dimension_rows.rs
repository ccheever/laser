use exact_kernel_style::style::Dimension as D;
pub fn dimension_row(dim: &D) -> [u32; 5] {
    match dim {
        D::Auto => [0; 5],
        D::Intrinsic(v) => [1, *v as u32, 0, 0, 0],
        D::Points(n) => [2, n.to_bits(), 0, 0, 0],
        D::Percent(n) => [3, n.to_bits(), 0, 0, 0],
        D::Calc(a, b) => [4, a.to_bits(), b.to_bits(), 0, 0],
        D::Env(a, b) => [5, *a as u32, b.to_bits(), 0, 0],
        D::Region(a, b, c) => [6, *a as u32, *b as u32, c.to_bits(), 0],
        D::Segment(a, b, c, d) => [7, *a as u32, (*b).into(), (*c).into(), d.to_bits()],
        D::Viewport(a, b) => [8, *a as u32, b.to_bits(), 0, 0],
        D::Compare(_) => [9, 0, 0, 0, 0],
    }
}
