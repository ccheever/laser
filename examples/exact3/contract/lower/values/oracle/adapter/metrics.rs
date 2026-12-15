use crate::LowerError;
use contract_syntax::{Attr, Expr, Span};

pub(crate) fn grouped(name: &str) -> String {
    let mut bytes = vec![0; name.len() + 15];
    let n = cl_ffi::cl_values_grouped(name.as_bytes(), &mut bytes).unwrap();
    bytes.truncate(n as usize);
    let result = String::from_utf8(bytes).unwrap();
    if cfg!(debug_assertions) {
        let mut dst = vec![0; result.len() + 64];
        let n = cl_ffi::cl_values_metric_assert(result.as_bytes(), &mut dst).unwrap();
        if n != 0 {
            panic!("{}", std::str::from_utf8(&dst[..n as usize]).unwrap());
        }
    }
    result
}

pub(crate) fn names(e: &Expr) -> bool {
    let mut text = Vec::new();
    let mut nodes = Vec::new();
    let mut stack = vec![e];
    while let Some(item) = stack.pop() {
        let start = u32::try_from(text.len()).expect("projection exceeds the K u32 limit");
        let tag = match item {
            Expr::Str(s, _) => {
                text.extend_from_slice(s.as_bytes());
                1
            }
            Expr::Ternary(_, a, b, _) => {
                stack.extend([b.as_ref(), a.as_ref()]);
                4
            }
            _ => 6,
        };
        nodes.extend([
            tag,
            start,
            u32::try_from(text.len()).expect("projection exceeds the K u32 limit"),
        ]);
    }
    cl_ffi::cl_values_names(&text, &nodes).unwrap()
}

pub(crate) fn refuse_authored(a: &Attr, value: &Expr, span: Span) -> Result<(), LowerError> {
    let (kind, text) = crate::values_ffi::string(value);
    let mut dst = vec![0; 256 + a.name.len() + 2 * text.len()];
    let n = cl_ffi::cl_values_refuse_authored(a.name.as_bytes(), text, a.written, kind, &mut dst)
        .unwrap();
    crate::values_ffi::trace("metric");
    crate::values_ffi::error(&dst[..n as usize], span)
}
