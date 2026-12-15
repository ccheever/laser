// Flatten borrowed Rust fields only. IDs are byte positions in one packet.
use contract_syntax::{Expr, IdCarrier, Span, TemplatePart, ast::vnext::MatchPattern};
use contract_types::{Checked, Ty};
use std::{cell::RefCell, collections::BTreeMap};

pub struct Packet<'a> {
    pub checked: &'a Checked<'a>,
    data: RefCell<Vec<u8>>,
    pub spans: RefCell<BTreeMap<u32, Span>>,
}

impl<'a> Packet<'a> {
    pub fn new(checked: &'a Checked<'a>) -> Self {
        Self {
            checked,
            data: RefCell::new(vec![0; 4]),
            spans: Default::default(),
        }
    }
    pub fn finish(&self, root: u32) -> Vec<u8> {
        let mut bytes = self.data.take();
        bytes[..4].copy_from_slice(&root.to_le_bytes());
        bytes
    }
    fn header(&self, tag: u8, n: usize) -> u32 {
        let mut v = self.data.borrow_mut();
        let pos = u32::try_from(v.len()).unwrap();
        v.push(tag);
        v.extend(u32::try_from(n).unwrap().to_le_bytes());
        pos
    }
    pub fn s(&self, x: &str) -> u32 {
        let off = self.header(0, x.len());
        self.data.borrow_mut().extend(x.as_bytes());
        off
    }
    pub fn row(&self, tag: u8, args: &[u32]) -> u32 {
        let off = self.header(tag, args.len());
        self.data
            .borrow_mut()
            .extend(args.iter().flat_map(|a| a.to_le_bytes()));
        off
    }
    pub fn at(&self, id: u32, span: Span) -> u32 {
        self.spans.borrow_mut().insert(id, span);
        id
    }
    pub fn seq(&self, ids: impl Iterator<Item = u32>) -> u32 {
        self.row(1, &ids.collect::<Vec<_>>())
    }
    pub fn pair(&self, a: u32, b: u32) -> u32 {
        self.row(3, &[a, b])
    }
    pub fn names(&self, v: &[String]) -> u32 {
        self.seq(v.iter().map(|x| self.s(x)))
    }
    pub fn ty(&self, t: &Ty) -> u32 {
        self.row(
            2,
            &match t {
                Ty::Enum(v) => [0, self.names(v), 0],
                Ty::Id(n, c) => [1, self.s(n), matches!(c, IdCarrier::Number) as u32],
                Ty::TaggedEnum(n) => [2, self.s(n), 0],
                Ty::Number => [3, 0, 0],
                Ty::String => [4, 0, 0],
                Ty::Bool => [5, 0, 0],
                Ty::Unit => [6, 0, 0],
                Ty::Option(t) => [7, self.ty(t), 0],
                Ty::List(t) => [8, self.ty(t), 0],
                Ty::BoundedList(t, n) => [9, self.ty(t), *n],
                Ty::Record(n) => [10, self.s(n), 0],
                Ty::Action(ts) => [
                    11,
                    ts.as_ref()
                        .map_or(0, |ts| self.seq(ts.iter().map(|t| self.ty(t)))),
                    0,
                ],
                Ty::Unknown => [12, 0, 0],
            },
        )
    }
    fn number(&self, x: f64) -> u32 {
        self.row(10, &[x.to_bits() as u32, (x.to_bits() >> 32) as u32])
    }
    pub fn exprs(&self, xs: &[Expr]) -> u32 {
        self.seq(xs.iter().map(|x| self.expr(x)))
    }
    pub fn expr(&self, e: &Expr) -> u32 {
        let shapes = &self.checked.types.shapes;
        let id = match e {
            Expr::Number(x, _) => self.number(*x),
            Expr::Str(x, _) => self.row(11, &[self.s(x)]),
            Expr::Template(parts, _) => self.row(
                12,
                &[self.seq(parts.iter().map(|a| match a {
                    TemplatePart::Expr(x) => self.expr(x),
                    TemplatePart::Text(x) => self.row(11, &[self.s(x)]),
                }))],
            ),
            Expr::Bool(b, _) => self.row(13, &[*b as u32]),
            Expr::None(_) => self.row(14, &[]),
            Expr::List(v, _) => self.row(15, &[self.exprs(v)]),
            Expr::Some(v, _) => self.row(16, &[self.expr(v)]),
            Expr::Ident(n, _) => self.row(17, &[self.s(n)]),
            Expr::Member(x, f, _) => self.row(18, &[self.expr(x), self.s(f)]),
            Expr::RecordUpdate { base, fields, span } => self.row(
                19,
                &[
                    shapes.record_update_shape(*span).map_or(0, |n| self.s(&n)),
                    self.expr(base),
                    self.exprs(fields),
                ],
            ),
            Expr::Call(n, args, span) => {
                let f = exact_plan::Stdlib::from_name(n);
                let defaults = self.seq(f.iter().flat_map(|f| f.omitted(args.len())).map(
                    |d| match d {
                        exact_plan::StdlibDefault::Number(x) => self.number(*x),
                        exact_plan::StdlibDefault::Str(s) => self.row(11, &[self.s(s)]),
                    },
                ));
                self.row(
                    20,
                    &[
                        self.s(n),
                        self.exprs(args),
                        shapes.fns.contains_key(n) as u32,
                        contract_types::records::is_record_call(n, shapes) as u32,
                        shapes.reads_length_field(*span) as u32,
                        defaults,
                        f.is_some_and(|f| f.localized()) as u32,
                    ],
                )
            }
            Expr::NamedArg(n, x, _) => self.row(21, &[self.s(n), self.expr(x)]),
            Expr::Unary(op, x, _) => self.row(22, &[*op as u32, self.expr(x)]),
            Expr::Binary(op, a, b, _) => self.row(
                23,
                &[
                    *op as u32,
                    self.expr(a),
                    self.expr(b),
                    shapes.prints_id_to_string(a.span()) as u32
                        | ((shapes.prints_id_to_string(b.span()) as u32) << 1),
                ],
            ),
            Expr::Ternary(c, a, b, _) => self.row(24, &[self.expr(c), self.expr(a), self.expr(b)]),
            Expr::Match {
                subject,
                var,
                some,
                none,
                ..
            } => self.row(
                25,
                &[
                    self.expr(subject),
                    self.s(var),
                    self.expr(some),
                    self.expr(none),
                ],
            ),
            Expr::ParseId { expr, .. } => self.row(26, &[self.expr(expr)]),
            Expr::EnumVariant {
                enum_name,
                variant,
                args,
                ..
            } => self.row(27, &[self.s(enum_name), self.s(variant), self.exprs(args)]),
            Expr::EnumMatch { subject, arms, .. } => self.row(
                28,
                &[
                    self.expr(subject),
                    self.seq(arms.iter().map(|a| {
                        let body = self.expr(&a.body);
                        match &a.pattern {
                            MatchPattern::Variant {
                                variant, bindings, ..
                            } => self.row(33, &[self.s(variant), self.names(bindings), body]),
                            MatchPattern::StrLits(v) => self.row(34, &[self.names(v), body]),
                            MatchPattern::Wildcard => self.row(35, &[body]),
                        }
                    })),
                ],
            ),
            Expr::Hole(..) | Expr::OutcomeIs { .. } => self.row(29, &[]),
            Expr::Arrow { params, body, .. } => {
                self.row(30, &[self.names(params), self.expr(body)])
            }
            Expr::Let {
                name, value, body, ..
            } => self.row(31, &[self.s(name), self.expr(value), self.expr(body)]),
            Expr::Typed(x, t, _) => self.row(
                32,
                &[
                    self.expr(x),
                    self.ty(&shapes.resolve(t).unwrap_or(Ty::Unknown)),
                ],
            ),
        };
        self.at(id, e.span())
    }
    pub fn thunks(&self) -> u32 {
        self.seq(
            self.checked
                .expanded
                .thunks
                .iter()
                .map(|t| self.pair(self.s(&t.name), self.expr(&t.expr))),
        )
    }
}
