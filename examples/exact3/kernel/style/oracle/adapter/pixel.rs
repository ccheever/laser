pub(crate) fn parse_pixel_length(token: &str) -> Option<f32> {
    let bits = laser_style::ks_style_parse_pixel_length(token.as_bytes()).unwrap();
    (bits != u32::MAX).then(|| f32::from_bits(bits))
}
