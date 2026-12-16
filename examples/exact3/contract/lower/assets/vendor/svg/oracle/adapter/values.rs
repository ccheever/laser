use crate::ffi;
pub(super) fn presentation<'a>(
    name: &str,
    value: &'a str,
    weight: u16,
) -> std::borrow::Cow<'a, str> {
    let mut dst = vec![0; value.len().max(512)];
    let n =
        ffi::svg_presentation(name.as_bytes(), value.as_bytes(), weight.into(), &mut dst).unwrap();
    assert!(n <= dst.len() as u64);
    dst.truncate(n as usize);
    std::borrow::Cow::Owned(String::from_utf8(dst).unwrap())
}
