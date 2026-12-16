fn kinds(a: &Attr) -> Vec<forma::Kind> {
    use contract_syntax::Expr;
    use forma::Kind::*;
    let root = &a.value;
    let mut text = Vec::new();
    let mut nodes = Vec::new();
    let mut pending = vec![root];
    while let Some(expr) = pending.pop() {
        let start = u32::try_from(text.len()).unwrap();
        let kind = match expr {
            Expr::None(_) => 0,
            Expr::Str(word, _) => {
                text.extend_from_slice(word.as_bytes());
                1
            }
            Expr::Ident(..) => 2,
            Expr::Call(..) => 3,
            Expr::Ternary(_, yes, no, _)
            | Expr::Match {
                some: yes,
                none: no,
                ..
            } => {
                pending.extend([no.as_ref(), yes.as_ref()]);
                4
            }
            Expr::Let { body, .. } => {
                pending.push(body);
                5
            }
            _ => 6,
        };
        nodes.extend([kind, start, u32::try_from(text.len()).unwrap()]);
    }
    let mut dst = [0; 256];
    let n = cl_ffi::cl_var_tokens_candidates(a.name.as_bytes(), &text, &nodes, &mut dst).unwrap()
        as usize;
    let mut p = 0;
    let mut result = Vec::new();
    while p < n {
        let len = cl_ffi::FormaInput::word_at(&dst, p) as usize;
        p += 8;
        result.push(
            [
                Color, Length, Number, BoxShadow, TextShadow, Duration, Easing, Type, Family,
            ]
            .into_iter()
            .find(|k| k.name().as_bytes() == &dst[p..p + len])
            .unwrap(),
        );
        p += len;
    }
    result
}
