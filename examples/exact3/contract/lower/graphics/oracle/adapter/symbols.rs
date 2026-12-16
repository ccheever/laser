use crate::LowerError;
use exact_kernel_style::generated::SYMBOL_ROLES;
mod ink;
mod tint;
pub(crate) use ink::symbol_ink;
pub(crate) use tint::tints;

pub(crate) fn role_by_apple_name(sf: &str) -> Option<&'static str> {
    SYMBOL_ROLES
        .get(cl_ffi::cl_symbols_apple(sf.as_bytes()).unwrap() as usize)
        .copied()
}
pub(crate) fn constant(parts: &[TemplatePart]) -> Option<String> {
    let value = Expr::Template(parts.to_vec(), Span::default());
    let mut g = Projection::default();
    g.expr(&value);
    let mut dst = vec![0; g.text.len()];
    let n = cl_ffi::cl_symbols_constant(g.text.as_bytes(), &g.e, &mut dst).unwrap();
    if n == u32::MAX {
        return None;
    }
    dst.truncate(n as usize);
    Some(String::from_utf8(dst).unwrap())
}
pub(crate) fn literals(e: &Expr) -> Vec<&str> {
    let mut g = Projection::default();
    g.expr(e);
    let mut dst = vec![0; g.refs.len()];
    let n = cl_ffi::cl_symbols_literals(g.text.as_bytes(), &g.e, &mut dst).unwrap();
    dst[..n as usize]
        .iter()
        .map(|&id| match g.refs[id as usize / 6] {
            Some(Expr::Str(s, _)) => s.as_str(),
            _ => unreachable!(),
        })
        .collect()
}
struct Action {
    id: u32,
    kind: u32,
    detail: u32,
    value: String,
}
fn actions(g: &Projection, cx: &LowerCx, op: u32, prior: bool) -> Vec<Action> {
    let (data, rows) = catalog(cx);
    let mut tmp = vec![0; g.text.len()];
    let mut dst = vec![0; g.refs.len() * 5];
    let mut bytes = vec![0; g.text.len() + 128];
    let n = loop {
        let count = cl_ffi::cl_symbols(
            g.text.as_bytes(),
            &g.e,
            data.as_bytes(),
            &rows,
            op,
            prior,
            &mut tmp,
            &mut dst,
            &mut bytes,
        )
        .unwrap();
        if count != u32::MAX {
            break count as usize;
        }
        assert!(bytes.len() <= (1024 + data.len() + g.text.len()) * 8 * g.refs.len());
        bytes.resize({ let n = bytes.len(); assert!(n < u32::MAX as usize, "graphics buffer at the u32 limit"); n.saturating_mul(2).max(1).min(u32::MAX as usize) }, 0);
    };
    dst[..n]
        .chunks_exact(5)
        .map(|a| Action {
            id: a[0],
            kind: a[1],
            detail: a[2],
            value: String::from_utf8(bytes[a[3] as usize..a[4] as usize].to_vec()).unwrap(),
        })
        .collect()
}
fn materialize(
    g: &Projection,
    id: u32,
    edits: &mut std::collections::BTreeMap<u32, String>,
) -> Expr {
    let original = g.refs[id as usize / 6].unwrap();
    if let Some(t) = edits.remove(&id) {
        return Expr::Str(t, original.span());
    }
    if let Expr::Ternary(c, _, _, at) = original {
        let left = id + 6;
        let right = g.e[left as usize + 1];
        return Expr::Ternary(
            c.clone(),
            Box::new(materialize(g, left, edits)),
            Box::new(materialize(g, right, edits)),
            *at,
        );
    }
    original.clone()
}
pub(crate) fn roles(cx: &mut LowerCx, e: &Expr) -> Option<Expr> {
    let mut g = Projection::default();
    g.expr(e);
    let mut edits = std::collections::BTreeMap::new();
    for a in actions(&g, cx, 0, false) {
        match a.kind {
            1 => {
                if a.detail != u32::MAX {
                    let name = cx.icons[a.detail as usize / 11].name.clone();
                    crate::icons::used(cx, &name);
                }
                edits.insert(a.id, a.value);
            }
            2 => crate::icons::computed(cx),
            _ => unreachable!(),
        }
    }
    (!edits.is_empty()).then(|| materialize(&g, 0, &mut edits))
}
pub(crate) fn image_source(
    cx: &LowerCx,
    e: &Expr,
    platform: &mut Vec<LowerError>,
) -> Vec<LowerError> {
    aliases(cx, e, platform)
}
pub(crate) fn aliases(cx: &LowerCx, e: &Expr, platform: &mut Vec<LowerError>) -> Vec<LowerError> {
    let mut g = Projection::default();
    g.expr(e);
    let mut result = vec![];
    for a in actions(&g, cx, 1, !platform.is_empty()) {
        let (id, output) = match a.kind {
            3 => ("lower-symbol-alias", &mut result),
            4 => ("lower-symbol-platform", &mut *platform),
            _ => unreachable!(),
        };
        output.push(LowerError {
            id,
            message: a.value,
            span: g.refs[a.id as usize / 6].unwrap().span(),
        });
    }
    result
}
pub(crate) fn check(cx: &LowerCx, e: &Expr, span: Span) -> Result<(), LowerError> {
    let mut g = Projection::default();
    g.expr(e);
    match actions(&g, cx, 2, false).into_iter().next() {
        None => Ok(()),
        Some(a) => Err(LowerError {
            id: "lower-attr-value",
            message: a.value,
            span,
        }),
    }
}
