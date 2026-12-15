use crate::pack::Pack;
use contract_syntax::{Component, Expr, FnDecl, TemplatePart};
use contract_types::{Ref, Scope, Shapes};
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct Graph {
    pub p: Pack,
    pub edges: Vec<u32>,
    pub roots: Vec<u32>,
}
struct Context<'a> {
    root: &'a Component,
    scope: &'a Scope,
    shapes: &'a Shapes,
    slots: &'a [exact_plan::SlotsId],
}
impl Graph {
    fn push(&mut self, tag: u32, name: &str, kids: &[u32], link: u32) -> u32 {
        let start = crate::pack::count(self.edges.len());
        self.edges.extend(kids);
        let id = self.p.rows.len() / 6;
        let [a, b] = self.p.text(name);
        self.p
            .rows
            .extend([tag, a, b, start, crate::pack::count(kids.len()), link]);
        crate::pack::count(id)
    }
    fn scoped(&mut self, c: &Context, names: &[String], body: &Expr) -> u32 {
        let mut id = self.node(c, body);
        for n in names.iter().rev() {
            id = self.push(10, n, &[id], u32::MAX);
        }
        id
    }
    fn node(&mut self, c: &Context, e: &Expr) -> u32 {
        use Expr::*;
        let mut kids = vec![];
        match e {
            Str(s, _) => return self.push(1, s, &[], u32::MAX),
            Ident(n, _) => {
                let (tag, link) = match c.scope.lookup(n).map(|p| p.0) {
                    std::option::Option::Some(Ref::Derive(i)) => (5, i),
                    std::option::Option::Some(Ref::Slot(i)) => (6, c.slots[i as usize].0),
                    std::option::Option::Some(Ref::Resource(i)) => (7, i),
                    std::option::Option::Some(Ref::Mutation(_)) => (8, u32::MAX),
                    _ => (9, u32::MAX),
                };
                let id = self.push(tag, n, &[], link);
                if tag == 7 {
                    let source = c
                        .root
                        .resources
                        .get(link as usize)
                        .map_or("", |r| r.source.as_str());
                    let r = self.p.text(source);
                    let i = id as usize * 6;
                    self.p.rows[i + 3..i + 5].copy_from_slice(&r);
                }
                return id;
            }
            NamedArg(_, x, _) | Typed(x, ..) => {
                let id = self.node(c, x);
                return self.push(2, "", &[id], u32::MAX);
            }
            Call(n, args, _) => {
                for x in args {
                    kids.push(self.node(c, x));
                }
                return self.push(
                    if contract_types::records::is_record_call(n, c.shapes) {
                        4
                    } else {
                        3
                    },
                    n,
                    &kids,
                    u32::MAX,
                );
            }
            Template(parts, _) => {
                for x in parts {
                    if let TemplatePart::Expr(x) = x {
                        kids.push(self.node(c, x));
                    }
                }
            }
            List(xs, _) | EnumVariant { args: xs, .. } => {
                for x in xs {
                    kids.push(self.node(c, x));
                }
            }
            RecordUpdate { base, fields, .. } => {
                kids.push(self.node(c, base));
                for x in fields {
                    kids.push(self.node(c, x));
                }
            }
            Some(x, _)
            | Member(x, ..)
            | Unary(_, x, _)
            | ParseId { expr: x, .. }
            | OutcomeIs { subject: x, .. } => kids.push(self.node(c, x)),
            Binary(_, a, b, _) => kids.extend([self.node(c, a), self.node(c, b)]),
            Ternary(a, b, d, _) => kids.extend([self.node(c, a), self.node(c, b), self.node(c, d)]),
            Match {
                subject,
                var,
                some,
                none,
                ..
            } => kids.extend([
                self.node(c, subject),
                self.scoped(c, std::slice::from_ref(var), some),
                self.node(c, none),
            ]),
            EnumMatch {
                subject,
                outcome,
                arms,
                ..
            } => {
                kids.push(self.node(c, subject));
                if let std::option::Option::Some(x) = outcome.as_ref().and_then(|o| o.gate.as_ref())
                {
                    kids.push(self.node(c, x));
                }
                for arm in arms {
                    kids.push(self.scoped(c, arm.pattern.bindings(), &arm.body));
                }
            }
            Arrow { params, body, .. } => kids.push(self.scoped(c, params, body)),
            Let {
                name, value, body, ..
            } => kids.extend([
                self.node(c, value),
                self.scoped(c, std::slice::from_ref(name), body),
            ]),
            Number(..) | Bool(..) | None(..) | Hole(..) => {}
        }
        self.push(0, "", &kids, u32::MAX)
    }
    pub fn project(
        root: &Component,
        scope: &Scope,
        shapes: &Shapes,
        slots: &[exact_plan::SlotsId],
        fns: &BTreeMap<&str, (&FnDecl, &Expr)>,
        args: &[Expr],
        gate: Option<&Expr>,
    ) -> Self {
        let c = Context {
            root,
            scope,
            shapes,
            slots,
        };
        let mut g = Self::default();
        for x in args.iter().chain(gate) {
            let id = g.node(&c, x);
            g.roots.push(id);
        }
        let ds: Vec<_> = root.derives.iter().map(|d| g.node(&c, &d.expr)).collect();
        let mut functions = BTreeMap::new();
        for (name, (decl, body)) in fns {
            let params: Vec<_> = decl.params.iter().map(|p| p.name.clone()).collect();
            functions.insert(*name, g.scoped(&c, &params, body));
        }
        for r in g.p.rows.chunks_exact_mut(6) {
            if r[0] == 5 {
                r[5] = ds[r[5] as usize];
            }
            if r[0] == 3 || r[0] == 4 {
                let name =
                    std::str::from_utf8(&g.p.data[r[1] as usize..(r[1] + r[2]) as usize]).unwrap();
                r[5] = functions.get(name).copied().unwrap_or(u32::MAX);
            }
        }
        g
    }
}
