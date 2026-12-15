use crate::attribute_projection::*;
use crate::LowerError;
use contract_syntax::{Attr, Span};
use exact_kernel_style::StyleId;
pub(crate) fn check(
    attrs: &[Attr],
    stacks: bool,
    bounded: bool,
    span: Span,
) -> Result<(), LowerError> {
    let a = Stream::attrs(attrs).data;
    let mut scratch = vec![0; a.len() + 64];
    let mut dst = [0; 512];
    let n = cl_ffi::cl_scroll_bounds(&a, stacks, bounded, &mut scratch, &mut dst).unwrap();
    if n == 0 {
        Ok(())
    } else {
        Err(error(&dst[..n as usize], span))
    }
}
pub(crate) fn stacks(tag: &str, fixed_rows: &[(StyleId, &str)], attrs: &[Attr]) -> bool {
    cl_ffi::cl_scroll_bounds_stacks(
        tag.as_bytes(),
        &fixed(fixed_rows),
        &Stream::attrs(attrs).data,
    )
    .unwrap()
}
pub(crate) fn insets_bound(attrs: &[Attr], inline: bool) -> bool {
    cl_ffi::cl_scroll_bounds_insets_bound(&Stream::attrs(attrs).data, inline).unwrap()
}
pub(crate) fn shrinking_scroll(attrs: &[Attr], bounded: bool, scroller: bool) -> bool {
    let a = Stream::attrs(attrs).data;
    checked(
        cl_ffi::cl_scroll_bounds_shrinking_scroll(
            &a,
            bounded,
            scroller,
            &mut vec![0; a.len() + 64],
        )
        .unwrap(),
    )
}
pub(crate) fn bounded_column(tag: &str, attrs: &[Attr], inherited: bool) -> bool {
    let a = Stream::attrs(attrs).data;
    checked(
        cl_ffi::cl_scroll_bounds_bounded_column(
            tag.as_bytes(),
            &a,
            inherited,
            &mut vec![0; a.len() + 64],
        )
        .unwrap(),
    )
}
