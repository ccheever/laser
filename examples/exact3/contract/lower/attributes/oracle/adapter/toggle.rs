pub(crate) fn unheard_toggle(tag: &str, attrs: &[Attr], a: &Attr) -> Option<LowerError> {
    let mut dst = vec![0; tag.len() + 512];
    let data = crate::attribute_projection::Stream::attrs(attrs).data;
    let r = cl_ffi::cl_unheard_toggle(tag.as_bytes(), &data, a.name.as_bytes(), &mut dst).unwrap();
    (r != 0).then(|| crate::attribute_projection::error(&dst[..r as usize], a.span))
}
