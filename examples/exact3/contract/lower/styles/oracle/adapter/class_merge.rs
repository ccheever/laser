use contract_syntax::Expr;

pub fn value(e: &Expr) -> Vec<u8> {
    match e {
        Expr::None(_) => vec![1],
        Expr::Str(text, _) => {
            let mut data = vec![2];
            data.extend(text.as_bytes());
            data
        }
        Expr::Number(number, _) => {
            let mut data = vec![3];
            data.extend(number.to_le_bytes());
            data
        }
        _ => vec![0],
    }
}

pub fn merge(
    s: &contract_syntax::Attr,
    a: &str,
    b: &str,
    left: &Expr,
    right: &Expr,
) -> Result<(bool, bool), crate::LowerError> {
    let mut dst = vec![0; s.name.len() + a.len() + b.len() + 192];
    let code = cl_ffi::cl_styles_class_merge(
        s.name.as_bytes(),
        a.as_bytes(),
        b.as_bytes(),
        &value(left),
        &value(right),
        s.written,
        crate::states::metric_in(left),
        crate::states::metric_in(right),
        &mut dst,
    )
    .unwrap();
    crate::tags::record("class_merge");
    match code >> 32 {
        op @ (1 | 2 | 5 | 6) => Ok((op & 3 == 1, op & 4 != 0)),
        8 => {
            let (id, message) = std::str::from_utf8(&dst[..code as u32 as usize])
                .unwrap()
                .split_once('\0')
                .unwrap();
            assert_eq!(id, "lower-style-prop");
            crate::err("lower-style-prop", message, s.span)
        }
        _ => panic!("invalid class merge"),
    }
}
