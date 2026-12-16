#[doc(hidden)]
pub fn ks_length_px(
    id: crate::StyleId,
    s: &str,
) -> Result<Option<StyleValue<'static>>, crate::StyleValueError> {
    relative::pixels_text(id, &StyleValue::Text(s.into()))
}
#[doc(hidden)]
pub fn ks_length_viewport(text: &str) -> Option<(ViewportUnit, u32)> {
    match viewport::parse(text) {
        Some(crate::Dimension::Viewport(u, n)) => Some((u, n.to_bits())),
        None => None,
        _ => unreachable!(),
    }
}
