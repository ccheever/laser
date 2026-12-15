use crate::{LowerError, locales_projection::*};
use contract_syntax::{Attr, Expr, Node};

pub(crate) fn web_page(src: &str) -> bool {
    cl_ffi::cl_frames_web_page(src.as_bytes()).unwrap()
}
pub(crate) fn check(tag: &str, positional: &[Expr], attrs: &[Attr]) -> Result<(), LowerError> {
    let p = args(positional);
    let data = pack(attrs);
    let mut dst = vec![0; 512 + tag.len() + (data.len() + p.len()) * 10];
    let r = cl_ffi::cl_frames_check(tag.as_bytes(), &p, &data, &mut dst).unwrap();
    result(r, &dst, |i| match i {
        0x80000000 => positional[0].span(),
        0x80000001.. => attrs[(i & 0x7fffffff) - 1].value.span(),
        _ => attrs[i - 1].span,
    })
}
pub(crate) fn is_frame_command(name: &str, args: &[Expr]) -> bool {
    let argc = args.len().try_into().unwrap();
    cl_ffi::cl_frames_is_frame_command(name.as_bytes(), argc).unwrap()
}
pub(crate) fn check_command(view: &[Node], name: &str, values: &[Expr]) -> Result<(), LowerError> {
    let data = args(values);
    let mut dst = vec![0; 512 + name.len() + data.len() * 10];
    let r = cl_ffi::cl_frames_check_command(&view_bytes(view), name.as_bytes(), &data, &mut dst)
        .unwrap();
    result(r, &dst, |i| values[(i & 0x7fffffff) - 1].span())
}
