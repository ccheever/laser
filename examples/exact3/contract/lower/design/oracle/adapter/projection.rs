// Identity table for this checked generation. Role keys share an ID
// across spellings. Exact spelling IDs remain separate.
use super::{forma, role_named};
use std::collections::BTreeMap;

pub(super) fn scheme_rows(f: &forma::Folding) -> (u32, Vec<u32>, Vec<u64>) {
    let mut ids = BTreeMap::new();
    let mut intern = |s: &str, role: bool| {
        let key = if role {
            role_named(s)
                .map(|(id, _)| Ok(id))
                .unwrap_or_else(|| Err(s.to_owned()))
        } else {
            Err(s.to_owned())
        };
        let n = u32::try_from(ids.len()).unwrap();
        *ids.entry(key).or_insert(n)
    };
    let mut data = Vec::new();
    let mut values = Vec::new();
    for (t, d) in f.tokens.iter().zip(&f.design.tokens) {
        for v in &t.values {
            values.push(match v {
                forma::Value::Color(forma::Folded::One(h)) => h.wide().alpha.to_bits(),
                _ => u64::MAX,
            });
        }
        data.extend([
            intern(&d.name.value, false),
            intern(&t.name, false),
            intern(&d.name.value, true),
            intern(&t.name, true),
            intern(d.value.value.trim(), true),
            u32::from(!d.whens.is_empty()),
            u32::from(t.fixed),
            u32::try_from(values.len()).unwrap(),
        ]);
    }
    (ids.len() as u32, data, values)
}

use super::Expr;
pub(super) fn leaf_rows<'a>(expr: &'a Expr) -> (Vec<u32>, Vec<&'a Expr>) {
    fn visit<'a>(
        e: &'a Expr,
        ids: &mut BTreeMap<&'a str, u32>,
        nodes: &mut Vec<u32>,
        items: &mut Vec<&'a Expr>,
    ) -> u32 {
        let mut key = |k: &'a str| {
            let next = ids.len() as u32;
            *ids.entry(k).or_insert(next)
        };
        let row = match e {
            Expr::Ternary(_, a, b, _)
            | Expr::Match {
                some: a, none: b, ..
            } => [
                1,
                0,
                visit(a, ids, nodes, items),
                visit(b, ids, nodes, items),
            ],
            Expr::Let {
                name, value, body, ..
            } => [
                2,
                key(name),
                visit(value, ids, nodes, items),
                visit(body, ids, nodes, items),
            ],
            Expr::Ident(name, _) => [3, key(name), 0, 0],
            _ => [0, 0, 0, 0],
        };
        nodes.extend(row);
        items.push(e);
        (items.len() - 1) as u32
    }
    let mut nodes = vec![];
    let mut items = vec![];
    visit(expr, &mut BTreeMap::new(), &mut nodes, &mut items);
    (nodes, items)
}
