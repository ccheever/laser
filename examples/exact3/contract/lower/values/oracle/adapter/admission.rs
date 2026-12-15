fn ty_tag(ty: &Ty) -> u32 {
    match ty {
        Ty::Unknown => 0,
        Ty::String | Ty::Enum(_) => 1,
        Ty::Bool => 2,
        Ty::Number => 3,
        Ty::Option(inner) if matches!(**inner, Ty::Unknown | Ty::String | Ty::Enum(_)) => 4,
        _ => 5,
    }
}
fn material_view(value: &Expr) -> (Vec<u8>, Vec<u32>, Vec<Span>) {
    let mut stack = vec![value];
    let mut text = Vec::new();
    let mut rows = Vec::new();
    let mut spans = Vec::new();
    while let Some(e) = stack.pop() {
        spans.push(e.span());
        let a = u32::try_from(text.len()).expect("projection exceeds the K u32 limit");
        let kind = match e {
            Expr::Str(s, _) => {
                text.extend_from_slice(s.as_bytes());
                1
            }
            Expr::Ternary(_, l, r, _)
            | Expr::Match {
                some: l, none: r, ..
            } => {
                stack.extend([r.as_ref(), l.as_ref()]);
                4
            }
            Expr::Let { body, .. } | Expr::Typed(body, ..) => {
                stack.push(body);
                5
            }
            _ => 6,
        };
        rows.extend([
            kind,
            a,
            u32::try_from(text.len()).expect("projection exceeds the K u32 limit"),
        ]);
    }
    (text, rows, spans)
}
pub(crate) fn check_prop_value(
    cx: &crate::cx::LowerCx,
    name: &str,
    value: &Expr,
    span: Span,
    prop: PropId,
    ty: &Ty,
) -> Result<(), LowerError> {
    let tag = cl_ffi::cl_values_prop_syntax(name.as_bytes(), prop as u32).unwrap();
    match cl_ffi::cl_values_prop_request(tag, prop as u32).unwrap() {
        0 => {}
        1 => {
            let PropSyntax::Media(kind) = prop_syntax(name, prop) else {
                unreachable!()
            };
            media::check(kind, name, value, span)?;
        }
        2 => {
            let PropSyntax::ImageHint(allowed) = prop_syntax(name, prop) else {
                unreachable!()
            };
            crate::images::check_value(prop, allowed, value, span)?;
        }
        3 => crate::roles::check(value)?,
        4 => {
            let (t, rows, spans) = material_view(value);
            let mut dst = vec![0; 1024 + t.len()];
            let r = cl_ffi::cl_values_material(&t, &rows, &mut dst).unwrap();
            if r != 0 {
                let index = (r >> 32) as usize - 1;
                return err(
                    "lower-attr-value",
                    std::str::from_utf8(&dst[..r as u32 as usize]).unwrap(),
                    if index == 0 { span } else { spans[index] },
                );
            }
        }
        5 => symbols::check(cx, value, span)?,
        _ => unreachable!(),
    }
    let (mut kind, raw) = crate::values_ffi::string(value);
    let n = numeric_literal(value);
    let constant = if matches!(value, Expr::Template(..)) {
        constant_text(value)
    } else {
        None
    };
    if n.is_some() {
        kind = 4;
    }
    if constant.is_some() {
        kind = 11;
    }
    let text = constant.as_ref().map_or(raw, |s| s.as_bytes());
    let ty_name = ty.to_string();
    let mut dst = vec![0; 2048 + name.len() + 2 * text.len() + ty_name.len()];
    let r = cl_ffi::cl_values_check_prop_value(
        name.as_bytes(),
        prop as u32,
        kind,
        text,
        n.unwrap_or_default().to_bits(),
        ty_tag(ty),
        ty_name.as_bytes(),
        &mut dst,
    )
    .unwrap();
    crate::values_ffi::trace("prop_value");
    if r == 0 {
        return Ok(());
    }
    let (id, at) = match r >> 32 {
        1 => ("lower-attr-value", span),
        2 => ("lower-attr-type", span),
        3 => ("lower-time-instant", span),
        4 => ("lower-paragraph-dirs-literal", value.span()),
        5 => ("lower-attr-value", value.span()),
        _ => unreachable!(),
    };
    err(
        id,
        std::str::from_utf8(&dst[..r as u32 as usize]).unwrap(),
        at,
    )
}
