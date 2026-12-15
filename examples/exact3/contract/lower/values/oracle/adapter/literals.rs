fn literal_view(e: &Expr) -> (u32, &[u8], u64) {
    match e {
        Expr::Number(x, _) => (4, &[], x.to_bits()),
        Expr::Bool(b, _) => (2 + *b as u32, &[], 0),
        _ => {
            let (k, t) = crate::values_ffi::string(e);
            (k, t, 0)
        }
    }
}
fn literal_text(e: &Expr) -> String {
    let (k, text, bits) = literal_view(e);
    let mut dst = vec![0; 384 + text.len()];
    let n = cl_ffi::cl_values_literal_text(k, text, bits, &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
fn constant_text(e: &Expr) -> Option<String> {
    let (mut k, t, _) = literal_view(e);
    let mut raw = t.to_vec();
    let mut parts = Vec::new();
    if let Expr::Template(p, _) = e {
        k = 11;
        for part in p {
            let (kind, s) = match part {
                TemplatePart::Text(s) => (11, s.as_bytes()),
                TemplatePart::Expr(v) => crate::values_ffi::string(v),
            };
            parts.push(kind as u8);
            raw.extend(s);
        }
    }
    let mut dst = vec![0; raw.len()];
    let n = cl_ffi::cl_values_constant_text(k, &parts, &raw, &mut dst).unwrap();
    (n != u32::MAX).then(|| String::from_utf8(dst).unwrap())
}
pub(crate) fn split_width(e: &Expr) -> Option<Expr> {
    let (k, _, bits) = literal_view(e);
    let mut dst = [0; 384];
    let n = cl_ffi::cl_values_split_width(k, bits, &mut dst).unwrap();
    (n != u32::MAX).then(|| {
        Expr::Str(
            String::from_utf8(dst[..n as usize].to_vec()).unwrap(),
            e.span(),
        )
    })
}
pub(crate) fn numeric_literal(e: &Expr) -> Option<f64> {
    let mut v = e;
    let mut kinds = Vec::new();
    while let Expr::Unary(op, inner, _) = v {
        kinds.push(if matches!(op, UnOp::Neg) { 10 } else { 6 });
        v = inner;
    }
    let (k, _, bits) = literal_view(v);
    kinds.push(k as u8);
    let mut result = [0];
    cl_ffi::cl_values_numeric_literal(&kinds, bits, &mut result)
        .unwrap()
        .then(|| f64::from_bits(result[0]))
}
fn whole_i64(n: f64) -> bool {
    cl_ffi::cl_values_whole_i64(n.to_bits()).unwrap()
}
pub(crate) fn glass_group(e: &Expr) -> Result<Expr, LowerError> {
    let mut result = e.clone();
    let mut todo = vec![&mut result];
    let mut kinds = Vec::new();
    let mut args = Vec::new();
    let mut text = Vec::new();
    let mut values = Vec::new();
    let mut spans = Vec::new();
    while let Some(node) = todo.pop() {
        spans.push(node.span());
        let mut arg = 0;
        let kind = match node {
            Expr::Ternary(_, a, b, _) => {
                todo.extend([b.as_mut(), a.as_mut()]);
                7
            }
            Expr::Match { some, none, .. } => {
                todo.extend([none.as_mut(), some.as_mut()]);
                8
            }
            Expr::Let { value, body, .. } => {
                todo.extend([body.as_mut(), value.as_mut()]);
                9
            }
            v => {
                let kind = if let Some(n) = numeric_literal(v) {
                    arg = n.to_bits();
                    4
                } else {
                    let (k, s) = crate::values_ffi::string(v);
                    arg = (u64::from(u32::try_from(text.len()).expect("glass range exceeds u32")))
                        << 32;
                    text.extend_from_slice(s);
                    arg |= u64::from(u32::try_from(text.len()).expect("glass range exceeds u32"));
                    k as u8
                };
                values.push((kinds.len(), v));
                kind
            }
        };
        kinds.push(kind);
        args.push(arg);
    }
    let mut dst = vec![0; 512 + text.len()];
    let mut plan = vec![0; kinds.len()];
    let r = cl_ffi::cl_values_glass_group(&kinds, &args, &text, &mut plan, &mut dst).unwrap();
    crate::values_ffi::trace("glass");
    if r != 0 {
        return err(
            "lower-attr-value",
            std::str::from_utf8(&dst[..r as u32 as usize]).unwrap(),
            spans[(r >> 32) as usize - 1],
        );
    }
    for (i, v) in values {
        if plan[i] != 0 {
            *v = Expr::Number(f64::from_bits(plan[i]), v.span());
        }
    }
    Ok(result)
}
