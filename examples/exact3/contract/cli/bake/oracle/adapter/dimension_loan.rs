use exact_kernel_style::{Dimension, Env, style::IntrinsicSize};
pub fn pack(d: &Dimension, env: &Env) -> Vec<u8> {
    let (tag, x, y) = match d {
        Dimension::Auto => (0, 0., 0.),
        Dimension::Intrinsic(IntrinsicSize::MinContent) => (1, 0., 0.),
        Dimension::Intrinsic(IntrinsicSize::MaxContent) => (2, 0., 0.),
        Dimension::Intrinsic(IntrinsicSize::FitContent) => (3, 0., 0.),
        Dimension::Points(x) => (4, *x, 0.),
        Dimension::Percent(x) => (5, *x, 0.),
        Dimension::Calc(x, y) => (6, *x, *y),
        Dimension::Viewport(u, x) => (7, *x, u.basis(env)),
        other => (8, other.at_basis(env, 0.), 0.),
    };
    [tag, x.to_bits(), y.to_bits()]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect()
}
