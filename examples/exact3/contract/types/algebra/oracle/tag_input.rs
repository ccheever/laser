use crate::{Shapes, Ty};
use contract_syntax::{File, Span, TypeExpr};
use std::collections::BTreeMap;
fn text(p: &mut Vec<u32>, pool: &mut String, s: &str) {
    p.extend([pool.len() as u32, s.len() as u32]);
    pool.push_str(s)
}
pub fn rows<'a>(
    s: &'a Shapes,
    name: &str,
    mode: u32,
    argc: usize,
) -> (Vec<u32>, String, Vec<&'a Ty>) {
    let variants = s.tagged_enums.get(name);
    let mut p = vec![mode, variants.is_some() as u32, argc as u32, 0, 0];
    let mut pool = String::new();
    let mut fields = vec![];
    for (v, xs) in variants.into_iter().flatten() {
        text(&mut p, &mut pool, v);
        p.push(xs.len() as u32);
        for (n, t) in xs {
            text(&mut p, &mut pool, n);
            text(&mut p, &mut pool, &t.to_string());
            fields.push(t)
        }
    }
    (p, pool, fields)
}
pub fn graph(f: &File, s: &Shapes) -> (Vec<u32>, String, Vec<Span>) {
    let mut nodes = vec![];
    for a in &f.shapes {
        nodes.push((&a.name, a.fields.iter().collect::<Vec<_>>()));
    }
    for a in &f.enums {
        nodes.push((&a.name, a.variants.iter().flat_map(|v| &v.fields).collect()));
    }
    let ids: BTreeMap<_, _> = nodes
        .iter()
        .enumerate()
        .map(|(i, (n, _))| (n.as_str(), i as u32))
        .collect();
    let mut p = vec![nodes.len() as u32, f.shapes.len() as u32];
    let mut pool = String::new();
    let mut edges = vec![];
    let mut spans = vec![];
    for (name, fields) in nodes {
        text(&mut p, &mut pool, name);
        p.extend([spans.len() as u32, fields.len() as u32]);
        for field in fields {
            let mut t = &field.ty;
            while let TypeExpr::Option(x, _)
            | TypeExpr::List(x, _)
            | TypeExpr::BoundedList(x, _, _) = t
            {
                t = x
            }
            let target = match t {
                TypeExpr::Named(n, _) => ids.get(n.as_str()),
                TypeExpr::Action(None, _) => ids.get("action"),
                _ => None,
            };
            let resolved = target
                .and_then(|_| s.resolve_unbounded(t).ok())
                .map_or(12, |t| super::tag(&t));
            spans.push(field.span);
            edges.extend([target.copied().unwrap_or(u32::MAX), resolved]);
            text(&mut edges, &mut pool, &field.name);
        }
    }
    p.extend(edges);
    (p, pool, spans)
}
