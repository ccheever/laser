fn suggestion(call: impl FnOnce(&mut [u8]) -> u32) -> Option<String> {
    let mut bytes = [0; 65];
    let count = call(&mut bytes);
    crate::tags::record("spelling");
    (count != 0).then(|| String::from_utf8(bytes[..count as usize].to_vec()).unwrap())
}

pub(crate) fn similar_attr(name: &str, style_only: bool) -> Option<String> {
    suggestion(|buf| cl_ffi::cl_spelling_similar_attr(name.as_bytes(), style_only, buf).unwrap())
}

pub(crate) fn similar_tag(name: &str) -> Option<String> {
    suggestion(|buf| cl_ffi::cl_spelling_similar_tag(name.as_bytes(), buf).unwrap())
}
