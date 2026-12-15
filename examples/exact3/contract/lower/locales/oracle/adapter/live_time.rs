use crate::{LowerError, locales_projection::*};
use contract_syntax::{Attr, Span};

pub(crate) fn check(tag: &str, attrs: &[Attr], span: Span) -> Result<(), LowerError> {
    let data = pack(attrs);
    let mut dst = vec![0; data.len() + tag.len() + 512];
    let r = cl_ffi::cl_live_time_check(tag.as_bytes(), &data, &mut dst).unwrap();
    result(r, &dst, |i| if i == 0 { span } else { attrs[i - 1].span })
}
