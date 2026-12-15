#[doc(hidden)]
pub fn probe_linear(c: [f64; 3], a: f64) -> Color {
    Color::from_linear_srgb(c, a)
}
