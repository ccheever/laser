use contract_syntax::{TypeExpr as T, scope::Scope, *};
use std::collections::HashMap;

pub const NONE: u32 = u32::MAX;

#[derive(Default)]
pub struct Doc {
    pub bytes: Vec<u8>,
    pub rows: Vec<u32>,
    pub edges: Vec<u32>,
    pub cells: Vec<u64>,
    pub spans: HashMap<u32, Span>,
    pub original: HashMap<u32, Expr>,
}

impl Doc {
    pub fn row(&mut self, kind: u32, tag: u32, fields: &[u32]) -> u32 {
        let id = self.rows.len() / 4;
        self.rows
            .extend([kind, tag, self.cells.len() as u32, fields.len() as u32]);
        self.cells.extend(fields.iter().map(|x| *x as u64));
        id as u32
    }
    pub fn text(&mut self, s: &str) -> u32 {
        let id = self.rows.len() / 4;
        self.rows
            .extend([0, 0, self.bytes.len() as u32, s.len() as u32]);
        self.bytes.extend(s.as_bytes());
        id as u32
    }
    pub fn list(&mut self, items: &[u32]) -> u32 {
        let id = self.rows.len() / 4;
        self.rows
            .extend([0, 2, self.edges.len() as u32, items.len() as u32]);
        self.edges.extend(items);
        id as u32
    }
    pub fn map<A>(&mut self, items: &[A], mut f: impl FnMut(&mut Self, &A) -> u32) -> u32 {
        let ids: Vec<_> = items.iter().map(|x| f(self, x)).collect();
        self.list(&ids)
    }
    pub fn ty(&mut self, t: &T) -> u32 {
        let at = self.span(match t {
            T::Enum(_, s)
            | T::Id(_, _, s)
            | T::Option(_, s)
            | T::List(_, s)
            | T::Named(_, s)
            | T::BoundedList(_, _, s)
            | T::Infer(s)
            | T::Action(_, s) => *s,
        });
        let (tag, fields) = match t {
            T::Enum(v, _) => (0, vec![self.map(v, |d, s| d.text(s)), at]),
            T::Id(s, k, _) => (
                1,
                vec![self.text(s), u32::from(*k == IdCarrier::Number), at],
            ),
            T::Named(s, _) => (2, vec![self.text(s), at]),
            T::Option(t, _) => (3, vec![self.ty(t), at]),
            T::List(t, _) => (4, vec![self.ty(t), at]),
            T::BoundedList(t, n, _) => (5, vec![self.ty(t), n.get(), at]),
            T::Action(ps, _) => (
                6,
                vec![ps.as_ref().map_or(NONE, |v| self.map(v, Self::ty)), at],
            ),
            T::Infer(_) => (7, vec![at]),
        };
        self.row(38, tag, &fields)
    }
}
impl Doc {
    pub fn field(&mut self, f: &contract_syntax::Field) -> u32 {
        let name = self.text(&f.name);
        let ty = self.ty(&f.ty);
        let at = self.span(f.span);
        self.row(37, 0, &[name, ty, at])
    }
    pub fn shape(&mut self, s: &contract_syntax::ShapeDecl) -> u32 {
        let name = self.text(&s.name);
        let fields = self.map(&s.fields, Self::field);
        let at = self.span(s.span);
        self.row(33, 0, &[name, fields, at])
    }
}
impl Doc {
    pub fn span(&mut self, s: Span) -> u32 {
        let id = self.row(2, 0, &[s.line, s.col, s.end_col, s.source_id, 0]);
        self.spans.insert(id, s);
        id
    }
    pub fn expr(&mut self, e: &Expr) -> u32 {
        use Expr::*;
        let s = self.span(e.span());
        let (tag, v) = match e {
            Number(..) => (0, vec![0, s]),
            Str(name, _) => (1, vec![self.text(name), s]),
            Template(parts, _) => (
                2,
                vec![
                    self.map(parts, |d, p| match p {
                        TemplatePart::Text(s) => {
                            let a = d.text(s);
                            d.row(59, 0, &[a])
                        }
                        TemplatePart::Expr(_) => d.row(59, 1, &[NONE]),
                    }),
                    s,
                ],
            ),
            Bool(v, _) => (3, vec![*v as u32, s]),
            None(_) => (4, vec![s]),
            List(xs, _) => (5, vec![self.map(xs, Self::expr), s]),
            Some(v, _) => (6, vec![self.expr(v), s]),
            Ident(n, _) => (7, vec![self.text(n), s]),
            Call(n, xs, _) => (10, vec![self.text(n), self.map(xs, Self::expr), s]),
            NamedArg(n, v, _) => (11, vec![self.text(n), self.expr(v), s]),
            Unary(op, v, _) => (12, vec![*op as u32, self.expr(v), s]),
            _ => (19, vec![s]),
        };
        let id = self.row(58, tag, &v);
        if let Number(n, _) = e {
            let idx = self.cells.len() - 2;
            self.cells[idx] = n.to_bits();
        }
        self.original.insert(id, e.clone());
        id
    }
    pub fn module(&mut self, m: &ModuleDecl) -> u32 {
        let mut v = [NONE; 21];
        v[0] = self.text(&m.name);
        v[1] = self.text(&m.declared);
        v[2] = self.text(&m.package);
        v[4] = m.kind as u32;
        v[5] = self.map(&m.options, Self::field);
        v[6] = self.map(&m.words, |d, w| {
            let v = [
                d.text(&w.platform),
                d.text(&w.package),
                d.map(&w.words, Self::field),
            ];
            d.row(140, 0, &v)
        });
        v[7] = m.answers.as_ref().map_or(NONE, |x| self.ty(x));
        v[8] = self.map(&m.args, Self::ty);
        v[12] = m.handler.as_ref().map_or(NONE, |x| self.text(x));
        v[14] = self.text(&m.request);
        v[19] = self.text(&m.substitute);
        v[20] = self.span(m.span);
        self.row(139, 0, &v)
    }
    fn stmt(&mut self, stmt: &Stmt) -> u32 {
        let (tag, v) = match stmt {
            Stmt::Command { name, args, span } => (
                2,
                vec![
                    self.text(name),
                    self.map(args, Self::expr),
                    self.span(*span),
                ],
            ),
            Stmt::Send {
                target,
                source,
                args,
                span,
            } => (
                3,
                vec![
                    self.text(target),
                    self.text(source),
                    self.map(args, Self::expr),
                    self.span(*span),
                ],
            ),
            Stmt::If {
                then, otherwise, ..
            } => (
                7,
                vec![
                    NONE,
                    self.map(then, Self::stmt),
                    self.map(otherwise, Self::stmt),
                    NONE,
                ],
            ),
            Stmt::Match { some, none, .. } => {
                let body = self.map(&some.1, Self::stmt);
                (
                    8,
                    vec![
                        NONE,
                        self.row(0, 3, &[NONE, body]),
                        self.map(none, Self::stmt),
                        NONE,
                    ],
                )
            }
            Stmt::MatchArms { arms, .. } => (
                9,
                vec![
                    NONE,
                    NONE,
                    self.map(arms, |d, a| {
                        let body = d.map(&a.body, Self::stmt);
                        d.row(83, 0, &[NONE, body, NONE])
                    }),
                    NONE,
                ],
            ),
            Stmt::Call { body, .. } => (
                10,
                vec![
                    NONE,
                    NONE,
                    self.map(body, Self::stmt),
                    NONE,
                    NONE,
                    NONE,
                    NONE,
                ],
            ),
            _ => (0, vec![NONE; 3]),
        };
        self.row(51, tag, &v)
    }
    fn node(&mut self, node: &Node) -> u32 {
        use Node::*;
        let (tag, v) = match node {
            Element {
                tag,
                attrs,
                children,
                ..
            } => (
                0,
                vec![
                    self.text(tag),
                    NONE,
                    self.map(attrs, |d, a| {
                        let v = [
                            d.text(&a.name),
                            d.expr(&a.value),
                            d.span(a.span),
                            a.written as u32,
                        ];
                        d.row(55, 0, &v)
                    }),
                    self.map(children, Self::node),
                    NONE,
                    0,
                ],
            ),
            Use { children, .. } => (1, vec![NONE, NONE, self.map(children, Self::node), NONE]),
            When {
                then, otherwise, ..
            } => (
                3,
                vec![
                    NONE,
                    NONE,
                    self.map(then, Self::node),
                    self.map(otherwise, Self::node),
                    NONE,
                ],
            ),
            Each { body, .. } => (
                4,
                vec![
                    NONE,
                    NONE,
                    NONE,
                    NONE,
                    NONE,
                    self.map(body, Self::node),
                    NONE,
                ],
            ),
            Match { some, none, .. } => {
                let body = self.map(&some.1, Self::node);
                (
                    5,
                    vec![
                        NONE,
                        NONE,
                        self.row(0, 3, &[NONE, body]),
                        self.map(none, Self::node),
                        NONE,
                    ],
                )
            }
            MatchArms { arms, .. } => (
                6,
                vec![
                    NONE,
                    NONE,
                    NONE,
                    self.map(arms, |d, a| {
                        let body = d.map(&a.body, Self::node);
                        d.row(82, 0, &[NONE, body, NONE])
                    }),
                    NONE,
                ],
            ),
            Let { body, .. } => (9, vec![NONE, NONE, self.map(body, Self::node), NONE]),
            WithStyle { body, .. } => (10, vec![NONE, self.map(body, Self::node), NONE]),
            Section { body, .. } => (11, vec![NONE, NONE, NONE, self.map(body, Self::node), NONE]),
            _ => (2, vec![NONE]),
        };
        self.row(54, tag, &v)
    }
    pub fn component(&mut self, c: &Component) -> u32 {
        let mut v = [NONE; 21];
        v[8] = self.map(&c.resources, |d, r| {
            let mut x = [NONE; 12];
            x[0] = d.text(&r.name);
            x[1] = d.text(&r.source);
            x[2] = d.map(&r.args, Self::expr);
            x[3] = r.identity.map_or(NONE, |i| d.row(0, 4, &[i as u32]));
            x[4] = d.ty(&r.shape);
            x[5] = r.placeholder.as_ref().map_or(NONE, |p| {
                let a = [d.text(&p.source), NONE, d.span(p.span)];
                d.row(45, 0, &a)
            });
            x[11] = d.span(r.span);
            d.row(42, 0, &x)
        });
        v[9] = self.map(&c.mutations, |d, m| {
            let x = [d.text(&m.name), d.ty(&m.shape), NONE, NONE, NONE, NONE];
            d.row(46, 0, &x)
        });
        v[10] = self.map(&c.actions, |d, a| {
            let x = [
                d.text(&a.name),
                d.map(&a.params, |d, p| {
                    let y = [
                        d.text(&p.name),
                        p.ty.as_ref().map_or(NONE, |t| d.ty(t)),
                        d.span(p.span),
                    ];
                    d.row(48, 0, &y)
                }),
                NONE,
                d.map(&a.body, Self::stmt),
                d.span(a.span),
            ];
            d.row(49, 0, &x)
        });
        v[16] = self.map(&c.view, Self::node);
        self.row(39, 0, &v)
    }
    pub fn file(&mut self, file: &File) -> u32 {
        let mut v = [NONE; 29];
        v[5] = self.map(&file.shapes, Self::shape);
        v[22] = self.map(&file.modules, Self::module);
        v[26] = self.map(&file.components, Self::component);
        self.row(20, 0, &v)
    }
    pub fn input(&mut self, file: &File, scopes: &[Scope]) -> u32 {
        let file_id = self.file(file);
        let scope_ids = self.map(scopes, |d, s| {
            let mut pairs: Vec<_> = s.names.iter().collect();
            pairs.sort_by_key(|((k, n), _)| (*k as u32, n.as_str()));
            let names = d.map(&pairs, |d, ((kind, n), v)| {
                let name = d.text(n);
                let key = d.row(0, 3, &[*kind as u32, name]);
                let val = d.text(v);
                d.row(0, 3, &[key, val])
            });
            let mut v = [NONE; 11];
            v[0] = names;
            d.row(154, 0, &v)
        });
        self.row(0, 3, &[file_id, scope_ids])
    }
}
