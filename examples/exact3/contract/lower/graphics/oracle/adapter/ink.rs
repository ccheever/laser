use super::*;
pub(crate) fn symbol_ink(
    tag: &str,
    positional: &[Expr],
    rows: &[Attr],
    face: bool,
    guard: bool,
) -> Vec<Attr> {
    let mut g = Projection::default();
    let Some(source) = positional.first() else {
        return vec![];
    };
    g.expr(source);
    g.attributes(rows);
    let mut dst = vec![0; 2 * rows.len()];
    let n = cl_ffi::cl_symbols_ink(
        tag.as_bytes(),
        g.text.as_bytes(),
        &g.e,
        &g.rows,
        face,
        guard,
        &mut dst,
    )
    .unwrap();
    dst[..n as usize]
        .chunks_exact(2)
        .map(|pair| {
            let a = &rows[pair[1] as usize];
            let at = a.span;
            let ink = Expr::Str("currentcolor".into(), at);
            let value = match pair[0] {
                1 | 2 => ink,
                3 => Expr::Ternary(
                    Box::new(Expr::Call(
                        "startsWith".into(),
                        vec![source.clone(), Expr::Str("symbol:".into(), at)],
                        at,
                    )),
                    Box::new(ink),
                    Box::new(a.value.clone()),
                    at,
                ),
                _ => unreachable!(),
            };
            Attr {
                name: if pair[0] == 1 {
                    "-exact-tint-color".into()
                } else {
                    a.name.clone()
                },
                value,
                span: at,
                written: a.written,
            }
        })
        .collect()
}
