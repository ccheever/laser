use crate::{err, LowerError};
use contract_syntax::{Expr, Span};

pub(crate) fn css_number(number: &str) -> bool {
    cl_ffi::cl_intersect_css_number(number.as_bytes()).unwrap()
}

pub(crate) fn margin(value: &Expr, span: Span) -> Result<Expr, LowerError> {
    let (literal, text, at) = match value {
        Expr::Str(s, at) => (true, s.as_bytes(), *at),
        _ => (false, &[][..], span),
    };
    let mut dst = vec![0; text.len()];
    match cl_ffi::cl_intersect_margin(literal, text, &mut dst).unwrap() {
        0 => Ok(Expr::Str(String::from_utf8(dst).unwrap(), at)),
        1 => err(CL_INTERSECT_ID, CL_INTERSECT_MSG, span),
        _ => panic!("invalid margin projection"),
    }
}
