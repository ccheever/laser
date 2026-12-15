use super::{AttrTarget, StyleId, target};
use contract_syntax::{Attr, Expr, Span};

// Project result subexpressions in preorder. Keep the original spans for
// reattaching a K diagnostic including the expression occurrence.
pub(crate) fn project(root: &Expr) -> (Vec<u8>, Vec<u32>, Vec<Span>) {
    let mut text = Vec::new();
    let mut nodes = Vec::new();
    let mut spans = Vec::new();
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
        spans.push(expr.span());
    }
    (text, nodes, spans)
}

pub(crate) fn requires_authored_value(name: &str) -> bool {
    cl_ffi::cl_tags_requires_authored_value(name.as_bytes()).unwrap()
}

/// Attribute target for this expression.
pub fn attr_valued(name: &str, value: &Expr) -> Option<AttrTarget> {
    let (text, nodes, _) = project(value);
    let index = cl_ffi::cl_tags_attr_valued(name.as_bytes(), &text, &nodes).unwrap();
    super::record("valued");
    target(index)
}

/// Style rows in publication order.
pub fn rows(a: &Attr) -> Vec<StyleId> {
    let (text, nodes, _) = project(&a.value);
    let mut bytes = [0; 256];
    let count = cl_ffi::cl_tags_rows(a.name.as_bytes(), &text, &nodes, &mut bytes).unwrap();
    super::record("rows");
    bytes[..count as usize]
        .iter()
        .map(|&i| StyleId::ALL[i as usize])
        .collect()
}
