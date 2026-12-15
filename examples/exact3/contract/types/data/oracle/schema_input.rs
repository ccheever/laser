use crate::{Shapes, Ty};
use contract_syntax::ast::vnext::{RefinementKind, RefinementTarget, ScalarRefinement};
use contract_syntax::{Expr, IdCarrier, Span, UnOp};
#[derive(Default)]
pub struct Loan {
    pub p: Vec<u32>,
    pub names: String,
    pub bytes: Vec<u8>,
}
impl Loan {
    fn text(&mut self, n: &str) -> [u32; 2] {
        let start = self.names.len() as u32;
        self.names.push_str(n);
        [start, n.len() as u32]
    }
    fn reserve(&mut self, n: usize) -> usize {
        let start = self.p.len();
        self.p.resize(start + n, 0);
        start
    }
    fn ty(&mut self, t: &Ty) -> u32 {
        let mut name = "";
        let mut child = 0;
        let mut table = 0;
        let tag = match t {
            Ty::Number => 0,
            Ty::Bool => 1,
            Ty::String => 2,
            Ty::Unit => 3,
            Ty::Enum(values) => {
                table = self.p.len() as u32;
                child = values.len() as u32;
                for val in values {
                    let entry = self.text(val);
                    self.p.extend(entry)
                }
                4
            }
            Ty::Id(n, carrier) => {
                name = n;
                match carrier {
                    IdCarrier::String => 5,
                    IdCarrier::Number => 6,
                }
            }
            Ty::Option(inner) => {
                child = self.ty(inner);
                7
            }
            Ty::List(inner) => {
                child = self.ty(inner);
                8
            }
            Ty::BoundedList(inner, max) => {
                child = self.ty(inner);
                table = *max;
                9
            }
            Ty::Record(n) => {
                name = n;
                10
            }
            Ty::TaggedEnum(n) => {
                name = n;
                11
            }
            Ty::Action(params) => {
                if let Some(args) = params {
                    child = args.len() as u32;
                    let offset = self.reserve(args.len());
                    table = offset as u32;
                    for (i, a) in args.iter().enumerate() {
                        let ix = self.ty(a);
                        self.p[offset + i] = ix
                    }
                } else {
                    child = u32::MAX
                }
                12
            }
            Ty::Unknown => 13,
        };
        let [a, b] = self.text(&t.to_string());
        let [c, d] = self.text(name);
        let at = self.p.len() as u32;
        self.p.extend([tag, a, b, c, d, child, table]);
        at
    }
    fn fields(&mut self, at: usize, n: &str, fields: &[(String, Ty)]) {
        let [a, b] = self.text(n);
        let start = self.reserve(3 * fields.len());
        self.p[at..at + 4].copy_from_slice(&[a, b, fields.len() as u32, start as u32]);
        for (i, (name, t)) in fields.iter().enumerate() {
            let [a, b] = self.text(name);
            let index = self.ty(t);
            let j = start + 3 * i;
            self.p[j..j + 3].copy_from_slice(&[a, b, index]);
        }
    }
    pub fn new(mode: u32, name: &str, t: &Ty, s: &Shapes, refs: &[ScalarRefinement]) -> Self {
        let mut v = Self::default();
        let [a, b] = v.text(name);
        v.p.extend([
            mode,
            0,
            s.map.len() as u32,
            s.tagged_enums.len() as u32,
            s.static_data.len() as u32,
            refs.len() as u32,
            0,
            a,
            b,
        ]);
        let mut at = v.reserve(4 * (s.map.len() + s.tagged_enums.len()) + 5 * s.static_data.len());
        v.p[1] = v.ty(t);
        for (n, fields) in &s.map {
            v.fields(at, n, fields);
            at += 4
        }
        for (n, variants) in &s.tagged_enums {
            let [a, b] = v.text(n);
            let start = v.reserve(4 * variants.len());
            v.p[at..at + 4].copy_from_slice(&[a, b, variants.len() as u32, start as u32]);
            for (i, (name, fields)) in variants.iter().enumerate() {
                v.fields(start + 4 * i, name, fields)
            }
            at += 4
        }
        for (n, (ty, bytes)) in &s.static_data {
            let [a, b] = v.text(n);
            let id = v.ty(ty);
            v.p[at..at + 5].copy_from_slice(&[a, b, id, v.bytes.len() as u32, bytes.len() as u32]);
            v.bytes.extend_from_slice(bytes);
            at += 5;
        }
        v.p[6] = v.p.len() as u32;
        for r in refs {
            let (tag, n, m) = match &r.target {
                RefinementTarget::ShapeField { shape, field } => {
                    (1, shape.as_str(), field.as_str())
                }
                RefinementTarget::Data { name } => (2, name.as_str(), ""),
                _ => (0, "", ""),
            };
            let [a, b] = v.text(n);
            let [c, d] = v.text(m);
            let (kind, lo, hi) = match r.kind {
                RefinementKind::Range { min, max } => (1, min.to_bits(), max.to_bits()),
                RefinementKind::NonEmpty => (2, 0, 0),
            };
            v.p.extend([
                tag,
                a,
                b,
                c,
                d,
                kind,
                lo as u32,
                (lo >> 32) as u32,
                hi as u32,
                (hi >> 32) as u32,
            ]);
        }
        v
    }
}
#[derive(Default)]
pub struct Tree {
    pub a: Vec<u8>,
    pub sites: Vec<(u32, Span)>,
}
impl Tree {
    fn name(&mut self, s: &str) {
        self.a.extend((s.len() as u32).to_le_bytes());
        self.a.extend(s.as_bytes())
    }
    pub fn push(&mut self, e: &Expr) {
        let at = self.a.len();
        self.sites.push((at as u32, e.span()));
        match e {
            Expr::None(_) => self.a.push(0),
            Expr::Bool(b, _) => self.a.push(1 + *b as u8),
            Expr::Number(n, _) => {
                self.a.push(3);
                self.a.extend(n.to_le_bytes());
            }
            Expr::Str(s, _) => {
                self.a.push(4);
                self.name(s);
            }
            Expr::Ident(n, _) => {
                self.a.push(7);
                self.name(n);
            }
            Expr::List(items, _) | Expr::Call(_, items, _) => {
                let call = matches!(e, Expr::Call(..));
                self.a.push(if call { 12 } else { 5 });
                self.a.extend([0; 4]);
                self.a.extend((items.len() as u32).to_le_bytes());
                if let Expr::Call(n, ..) = e {
                    self.name(n)
                }
                for item in items {
                    if call {
                        self.sites.push((self.a.len() as u32, item.span()));
                        if let Expr::NamedArg(key, v, _) = item {
                            self.a.push(1);
                            self.name(key);
                            self.push(v);
                            continue;
                        }
                        self.a.push(0)
                    }
                    self.push(item)
                }
                self.finish(at)
            }
            Expr::Unary(UnOp::Neg, arg, _)
            | Expr::Unary(UnOp::Not, arg, _)
            | Expr::Some(arg, _) => {
                self.a.push(match e {
                    Expr::Unary(UnOp::Neg, ..) => 8,
                    Expr::Unary(UnOp::Not, ..) => 9,
                    _ => 10,
                });
                self.a.extend([0; 4]);
                self.push(arg);
                self.finish(at)
            }
            _ => self.a.push(11),
        }
    }
    fn finish(&mut self, at: usize) {
        let n = (self.a.len() - at) as u32;
        self.a[at + 1..at + 5].copy_from_slice(&n.to_le_bytes());
    }
}

pub fn namespaces(s: &Shapes) -> (Vec<u32>, String) {
    let mut lengths = vec![];
    let mut pool = String::new();
    for n in s
        .declared
        .iter()
        .chain(s.map.keys())
        .chain(s.tagged_enums.keys())
        .chain(s.fns.keys())
        .chain(s.static_data.keys())
    {
        lengths.push(n.len() as u32);
        pool.push_str(n);
    }
    (lengths, pool)
}
pub fn source(q: &mut Loan, d: &contract_syntax::ast::vnext::DataDecl) {
    use contract_syntax::ast::vnext::StaticDataFormat;
    let (tag, n) = match &d.loaded {
        None => (0, 0),
        Some(v) => (
            match v.format {
                StaticDataFormat::Text => 2,
                StaticDataFormat::Json => 1,
            },
            v.text.len() as u32,
        ),
    };
    q.p.extend([d.inline_expr.is_some() as u32, tag, n])
}
