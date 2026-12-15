fn style_ids(rows: &[StyleId]) -> Vec<u8> {
    rows.iter().map(|r| *r as u8).collect()
}
pub(crate) fn scheme_colours(rows: &[StyleId]) -> bool {
    cl_ffi::cl_values_scheme_colours(&style_ids(rows)).unwrap()
}
pub(crate) fn scheme_colour(a: &Attr, rows: &[StyleId]) -> Result<(), LowerError> {
    let Expr::Ternary(c, y, n, at) = &a.value else {
        return Ok(());
    };
    let mut members = Vec::new();
    let mut ends = Vec::new();
    let mut todo = vec![c.as_ref()];
    while let Some(e) = todo.pop() {
        match e {
            Expr::Member(v, name, _) => {
                members.extend_from_slice(name.as_bytes());
                ends.push(
                    u32::try_from(members.len()).expect("projection exceeds the K u32 limit"),
                );
                todo.push(v);
            }
            Expr::Some(v, _) | Expr::Unary(_, v, _) => todo.push(v),
            Expr::Binary(_, l, r, _) => todo.extend([l.as_ref(), r.as_ref()]),
            Expr::Ternary(a, b, d, _) => todo.extend([a.as_ref(), b.as_ref(), d.as_ref()]),
            Expr::Call(_, args, _) => todo.extend(args),
            _ => {}
        }
    }
    let (op, rhs) = match c.as_ref() {
        Expr::Binary(op, _, r, _) => (
            match op {
                contract_syntax::BinOp::Eq => 1,
                contract_syntax::BinOp::Ne => 2,
                _ => 0,
            },
            crate::values_ffi::string(r).1,
        ),
        _ => (0, &[][..]),
    };
    let (yk, yes) = crate::values_ffi::string(y);
    let (nk, no) = crate::values_ffi::string(n);
    let mut dst = vec![0; 512 + 2 * a.name.len() + yes.len() + no.len()];
    let len = cl_ffi::cl_values_scheme_colour(
        a.name.as_bytes(),
        &style_ids(rows),
        &members,
        &ends,
        op,
        rhs,
        yk == 1 && nk == 1,
        yes,
        no,
        &mut dst,
    )
    .unwrap();
    if len == 0 {
        return Ok(());
    }
    err(
        "lower-scheme-color",
        std::str::from_utf8(&dst[..len as usize]).unwrap(),
        *at,
    )
}
fn check_field(attrs: &[Attr], tag: Option<&str>) -> Result<(), LowerError> {
    let data = crate::values_stream::Stream::new(attrs, "");
    let mut dst = [0; 512];
    let (r, id) = match tag {
        Some(t) => (
            cl_ffi::cl_values_check_paragraph_dirs(t.as_bytes(), &data.text, &data.rows, &mut dst)
                .unwrap(),
            "lower-paragraph-dirs-field",
        ),
        None => (
            cl_ffi::cl_values_check_position_area(&data.text, &data.rows, &mut dst).unwrap(),
            "lower-css-position-area",
        ),
    };
    if r == 0 {
        return Ok(());
    }
    err(
        id,
        std::str::from_utf8(&dst[..r as u32 as usize]).unwrap(),
        attrs[(r >> 32) as usize - 1].span,
    )
}
pub(crate) fn check_position_area(attrs: &[Attr]) -> Result<(), LowerError> {
    check_field(attrs, None)
}
pub(crate) fn check_paragraph_dirs(tag: &str, attrs: &[Attr]) -> Result<(), LowerError> {
    check_field(attrs, Some(tag))
}
