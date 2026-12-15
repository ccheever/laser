use super::Collections;
use contract_syntax::{Expr, File, Node, Span};
use std::collections::BTreeMap;
#[derive(Default)]
pub struct Loan<'a> {
    pub p: Vec<u32>,
    pub pool: String,
    pub each: Vec<(&'a str, Span)>,
    ids: BTreeMap<Span, u32>,
}
impl<'a> Loan<'a> {
    fn id(&mut self, s: Span) -> u32 {
        let i = self.ids.len() as u32;
        *self.ids.entry(s).or_insert(i)
    }
    fn row(&mut self, kind: u32, x: u32, y: u32, z: u32, s: &str) {
        self.p
            .extend([kind, x, y, z, self.pool.len() as u32, s.len() as u32]);
        self.pool.push_str(s)
    }
    pub fn new(x: &Collections, f: &'a File) -> Self {
        let mut out = Self::default();
        out.p
            .extend([0, x.declarations.len() as u32, x.reads.len() as u32]);
        for at in &x.reads {
            let i = out.id(*at);
            out.p.push(i);
        }
        for d in &x.declarations {
            let id = out.id(d.span);
            out.row(0, id, d.span.source_id, 0, &d.name);
        }
        for node in f.components.iter().flat_map(|c| Node::walk(&c.view)) {
            match node {
                Node::Element {
                    tag,
                    attrs,
                    children,
                    ..
                } => {
                    out.row(1, 0, 0, 0, tag);
                    for a in attrs {
                        let t = match a.value {
                            Expr::Bool(v, _) => 1 + v as u32,
                            Expr::Number(..) => 3,
                            _ => 0,
                        };
                        out.row(2, t, 0, 0, &a.name);
                    }
                    for child in children {
                        let i = out.id(child.span());
                        out.row(3, i, 0, 0, "");
                    }
                }
                Node::Each {
                    list: Expr::Ident(name, at),
                    span,
                    ..
                } => {
                    out.each.push((name, *at));
                    let i = out.id(*span);
                    let r = out.id(*at);
                    out.row(4, i, r, at.source_id, name);
                }
                _ => {}
            }
        }
        out.p[0] = out.ids.len() as u32;
        out
    }
}
