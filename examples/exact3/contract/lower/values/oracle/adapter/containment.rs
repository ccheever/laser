use crate::{LowerError, values};
use contract_syntax::{Expr, Span};
use exact_kernel_style::{StyleId, StyleProps, StyleValue};

fn leaf(value: &Expr, name: &str, span: Span, visibility: bool) -> Result<Expr, LowerError> {
    let bits = values::numeric_literal(value);
    let kind = match value {
        Expr::None(_) => 0,
        Expr::Str(..) => 1,
        Expr::Bool(false, _) => 2,
        Expr::Bool(true, _) => 3,
        _ if bits.is_some() => 4,
        _ => 6,
    };
    let (_, raw) = crate::values_ffi::string(value);
    let mut dst = vec![0; 1024 + 2 * name.len() + 2 * raw.len()];
    let mut probe = 0;
    loop {
        let code = if visibility {
            cl_ffi::cl_containment_visibility(name.as_bytes(), raw, kind, &mut dst)
        } else {
            cl_ffi::cl_containment_leaf(
                name.as_bytes(),
                raw,
                kind,
                bits.unwrap_or_default().to_bits(),
                probe,
                &mut dst,
            )
        }
        .unwrap();
        crate::values_ffi::trace("containment");
        let text = std::str::from_utf8(&dst[..code as u32 as usize]).unwrap();
        match code >> 32 {
            0 => return Ok(value.clone()),
            1 => return Ok(Expr::Str(text.into(), value.span())),
            2 => return crate::err("lower-attr-value", text, span),
            request @ (3 | 4) => {
                let row = if request == 3 {
                    StyleId::ColumnWidth
                } else {
                    StyleId::ContainIntrinsicHeight
                };
                exact_kernel_style::style::link_segments();
                let rejected = StyleProps::default()
                    .set_dynamic(row, &StyleValue::Text(text.into()))
                    .is_err();
                probe = (if request == 3 { 3 } else { 1 }) + rejected as u32;
            }
            _ => unreachable!(),
        }
    }
}

fn apply(value: &Expr, name: &str, span: Span, visibility: bool) -> Result<Expr, LowerError> {
    let mut result = value.clone();
    let mut todo = vec![&mut result];
    let mut kinds = Vec::new();
    let mut leaves = std::collections::BTreeMap::new();
    while let Some(node) = todo.pop() {
        let index = u32::try_from(kinds.len()).expect("projection exceeds the K u32 limit");
        let kind = match node {
            Expr::Ternary(_, a, b, _) => {
                todo.extend([b.as_mut(), a.as_mut()]);
                7
            }
            Expr::Match { some, none, .. } => {
                todo.extend([none.as_mut(), some.as_mut()]);
                8
            }
            Expr::Let { body, .. } => {
                todo.push(body);
                9
            }
            other => {
                leaves.insert(index, other);
                0
            }
        };
        kinds.push(kind);
    }
    let mut order = vec![0; kinds.len()];
    let n = cl_ffi::cl_containment(&kinds, &mut order).unwrap();
    for id in &order[..n as usize] {
        let e = leaves.remove(id).unwrap();
        *e = leaf(e, name, if *id == 0 { span } else { e.span() }, visibility)?;
    }
    Ok(result)
}
pub(crate) fn check_content_visibility(
    value: &Expr,
    name: &str,
    span: Span,
) -> Result<(), LowerError> {
    apply(value, name, span, true).map(drop)
}
pub(crate) fn check_contain_intrinsic_height_leaf(
    value: &Expr,
    name: &str,
    span: Span,
) -> Result<(), LowerError> {
    leaf(value, name, span, false).map(drop)
}
pub(crate) fn contain_intrinsic_height_wire(
    value: &Expr,
    name: &str,
    span: Span,
) -> Result<Expr, LowerError> {
    apply(value, name, span, false)
}
