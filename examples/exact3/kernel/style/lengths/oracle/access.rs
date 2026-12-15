#[doc(hidden)]
pub fn ks_length_px(
    id: crate::StyleId,
    s: &str,
) -> Result<Option<StyleValue<'static>>, crate::StyleValueError> {
    relative::pixels_text(id, &StyleValue::Text(s.into()))
}
