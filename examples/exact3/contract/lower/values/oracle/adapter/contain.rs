use crate::tags::Tag;
use contract_syntax::{Attr, Expr, Span};
use exact_kernel_style::StyleId;

/// Whether the caller's attribute creates a containing block.
pub fn contains_absolute(name: &str, value: &Expr) -> bool {
    let (kind, s) = crate::values_ffi::string(value);
    cl_ffi::cl_values_contains_absolute(name.as_bytes(), s, kind == 1).unwrap()
}
pub(crate) fn positioned(
    tag: &Tag,
    attrs: &[Attr],
    in_svg: bool,
    span: Span,
    host_transform: bool,
    holds_nothing: bool,
) -> Result<Option<Vec<Attr>>, crate::LowerError> {
    let fixed: Vec<_> = tag.fixed_styles.iter().map(|(id, _)| *id as u8).collect();
    let data = crate::values_stream::Stream::new(attrs, "");
    let mut dst = [0; 512];
    let column = exact_kernel_style::style::metrics::column() as u32;
    let r = cl_ffi::cl_values_positioned(
        tag.node_type as u32,
        column,
        &fixed,
        &data.text,
        &data.rows,
        in_svg,
        host_transform,
        holds_nothing,
        &mut dst,
    )
    .unwrap();
    crate::values_ffi::trace("positioned");
    if r == 0 {
        return Ok(None);
    }
    let index = (r >> 32) as u32;
    let bytes = &dst[..r as u32 as usize];
    if index != u32::MAX {
        crate::values_ffi::error(bytes, attrs[index as usize - 1].span)?;
        unreachable!()
    }
    let (name, value) = std::str::from_utf8(bytes)
        .unwrap()
        .split_once('\0')
        .unwrap();
    let mut expanded = attrs.to_vec();
    expanded.push(Attr {
        name: name.into(),
        value: Expr::Str(value.into(), span),
        span,
        written: crate::IMPLIED,
    });
    Ok(Some(expanded))
}
