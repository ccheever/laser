use super::projection::add;
use contract_syntax::{Attr, BinOp, Expr};

pub(crate) fn expression(data: &mut Vec<u8>, e: &Expr, c: &mut Vec<u32>) {
    let start = c.len();
    let (kind, payload) = match e {
        Expr::Binary(BinOp::And, ..) => (1, 0),
        Expr::Binary(BinOp::Eq, ..) => (2, 0),
        Expr::Member(_, field, _) => (3, add(data, field.as_bytes())),
        Expr::Str(s, _) => (4, add(data, s.as_bytes())),
        Expr::Call(f, ..) => (5, add(data, f.as_bytes())),
        Expr::Ident(n, _) => (6, add(data, n.as_bytes())),
        Expr::Ternary(..) => (7, 0),
        Expr::Match { .. } => (8, 0),
        Expr::Let { .. } => (9, 0),
        Expr::None(_) => (11, 0),
        _ => (0, 0),
    };
    c.extend([kind, 0, payload]);
    for child in e.operands() {
        expression(data, child, c);
    }
    c[start + 1] = c.len().try_into().unwrap();
}

pub(crate) fn overflow_input(data: &mut Vec<u8>, attrs: &[Attr]) -> Vec<u32> {
    let mut rows = vec![];
    for a in attrs {
        let start = rows.len();
        rows.extend([10, 0, add(data, a.name.as_bytes())]);
        expression(data, &a.value, &mut rows);
        rows[start + 1] = rows.len().try_into().unwrap();
    }
    rows
}
