use crate::{err, TypeError};
use contract_syntax::{Expr, Span, UnOp};
use ct_ffi::literals::ffi as k;
fn answer(word: u64, mut bytes: Vec<u8>, at: Span) -> Result<(), TypeError> {
    let id = match word >> 32 {
        0 => return Ok(()),
        1 => "type-format-style",
        2 => "type-literal-digits",
        _ => panic!("invalid literal transport"),
    };
    bytes.truncate(word as u32 as usize);
    err(id, String::from_utf8(bytes).unwrap(), at)
}
pub(crate) fn literal_argument(
    name: &str,
    i: usize,
    spec: &str,
    arg: &Expr,
) -> Result<(), TypeError> {
    let (form, v) = match arg {
        Expr::Str(s, _) => (1, s.as_bytes()),
        _ => (0, &[][..]),
    };
    let mut bytes = vec![0; 192 + name.len() + spec.len() * 4 + v.len()];
    let result = k::ct_literal_argument(
        name.as_bytes(),
        u32::try_from(i).unwrap(),
        spec.as_bytes(),
        form,
        v,
        &mut bytes,
    )
    .unwrap();
    answer(result, bytes, arg.span())
}
pub(crate) fn digits_argument(
    name: &str,
    i: usize,
    (lo, hi): (&str, &str),
    arg: &Expr,
) -> Result<(), TypeError> {
    let (form, bits) = match arg {
        Expr::Number(n, _) => (1, n.to_bits()),
        Expr::Unary(UnOp::Neg, inner, _) => match inner.as_ref() {
            Expr::Number(n, _) => (2, n.to_bits()),
            _ => (0, 0),
        },
        _ => (0, 0),
    };
    let mut bytes = vec![0; 512 + name.len() + lo.len() + hi.len()];
    let result = k::ct_digits_argument(
        name.as_bytes(),
        u32::try_from(i).unwrap(),
        lo.as_bytes(),
        hi.as_bytes(),
        form,
        bits,
        &mut bytes,
    )
    .unwrap();
    answer(result, bytes, arg.span())
}
pub(crate) fn currency_code(args: &[Expr], span: Span) -> Result<(), TypeError> {
    let style = match args.get(1) {
        Some(Expr::Str(s, _)) => s.as_bytes(),
        _ => &[],
    };
    let code = match args.get(2) {
        None => 0,
        Some(Expr::Number(..)) => 1,
        _ => 2,
    };
    let mut bytes = vec![0; 384];
    let result = k::ct_currency_code(style, code, &mut bytes).unwrap();
    answer(result, bytes, args.get(2).map_or(span, Expr::span))
}
pub(crate) fn edit_distance(a: &str, b: &str) -> usize {
    let mut row = vec![0; b.len() + 1];
    let result = k::ct_edit_distance(a.as_bytes(), b.as_bytes(), &mut row).unwrap();
    assert_eq!(result >> 32, 0);
    result as usize
}
