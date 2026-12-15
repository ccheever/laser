use super::attrs::Stream;
use contract_syntax::{Attr, Span};

pub(crate) fn diagnostic(
    code: u64,
    mut bytes: Vec<u8>,
    stream: &Stream,
    attrs: &[Attr],
    fallback: Span,
) -> Result<(), crate::LowerError> {
    if code == 0 {
        return Ok(());
    }
    assert_ne!(code as u32, u32::MAX);
    bytes.truncate(code as u32 as usize);
    let p = (code >> 32) as u32;
    let span = if p == stream.data.len() as u32 {
        fallback
    } else {
        attrs[stream.offsets.binary_search(&p).unwrap()].span
    };
    let (id, body) = std::str::from_utf8(&bytes)
        .unwrap()
        .split_once('\0')
        .unwrap();
    let key = [
        "lower-list-height",
        "lower-list-virtualized",
        "lower-attr-value",
        "lower-attr-tag",
        "lower-atom-field",
        "lower-decoration-field",
    ]
    .into_iter()
    .find(|&key| key == id)
    .unwrap();
    crate::err(key, body, span)
}

pub(crate) fn validate_list(
    tag: &str,
    expanded: &[Attr],
    span: Span,
) -> Result<(), crate::LowerError> {
    let stream = Stream::attrs(expanded);
    let mut bytes = vec![0; 384];
    let code = cl_ffi::cl_tags_validate_list(tag.as_bytes(), &stream.data, &mut bytes).unwrap();
    super::record("list");
    diagnostic(code, bytes, &stream, expanded, span)
}

pub(crate) fn check_exclusion(
    tag: &super::Tag,
    attrs: &[Attr],
    parent: bool,
) -> Result<(), crate::LowerError> {
    let stream = Stream::attrs(attrs);
    let fixed = Stream::fixed(tag);
    let mut bytes = vec![0; 384];
    let code =
        cl_ffi::cl_tags_check_exclusion(&fixed.data, &stream.data, parent, &mut bytes).unwrap();
    super::record("exclusion");
    diagnostic(code, bytes, &stream, attrs, Span::default())
}

pub(crate) fn flex_container<'a>(tag: &'a str, attrs: &[Attr]) -> Option<&'a str> {
    let stream = Stream::attrs(attrs);
    let mut bytes = [0; 64];
    let n = cl_ffi::cl_tags_flex_container(tag.as_bytes(), &stream.data, &mut bytes).unwrap();
    super::record("flex");
    let text = std::str::from_utf8(&bytes[..n as usize]).unwrap();
    ["a `display` of flex or grid", "column", "row"]
        .into_iter()
        .find(|&s| s == text)
}

pub(crate) fn multicol_on_flex(tag: &str, a: &Attr) -> Result<(), crate::LowerError> {
    let mut bytes = vec![0; 384 + tag.len()];
    let n =
        cl_ffi::cl_tags_multicol_on_flex(tag.as_bytes(), a.name.as_bytes(), &mut bytes).unwrap();
    super::record("multicol");
    diagnostic(u64::from(n), bytes, &Stream::new(), &[], a.span)
}
