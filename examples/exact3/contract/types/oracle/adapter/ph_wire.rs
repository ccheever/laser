// The only external shape operation is the tagged enum projection from
// tagged_enums.rs. Names and all arities cross unchanged.
use crate::{Shapes, Ty};
use contract_syntax::{Expr, Span, TemplatePart, UnOp};
pub fn n(i: usize) -> u32 {
    u32::try_from(i).unwrap()
}
#[derive(Default)]
pub struct Wire {
    pub data: Vec<u8>,
    pub rows: Vec<u32>,
    pub spans: Vec<Span>,
}
impl Wire {
    fn text(&mut self, p: usize, s: &str) {
        self.rows[p] = n(self.data.len());
        self.rows[p + 1] = n(s.len());
        self.data.extend(s.as_bytes());
    }
    fn reserve(&mut self, p: usize, len: usize) -> usize {
        let first = self.rows.len();
        self.rows[p + 5] = n(first);
        self.rows[p + 6] = n(len);
        self.rows.resize(first + 11 * len, 0);
        self.spans.resize(self.rows.len() / 11, self.spans[0]);
        first
    }
    fn ty(&mut self, p: usize, t: &Ty) {
        self.text(p + 3, &t.to_string());
        let tag = match t {
            Ty::Enum(xs) => {
                let q = self.reserve(p, xs.len());
                for (i, s) in xs.iter().enumerate() {
                    self.rows[q + 11 * i] = 15;
                    self.text(q + 11 * i + 1, s);
                }
                0
            }
            Ty::Id(s, c) => {
                self.text(p + 1, s);
                self.rows[p + 7] = *c as u32;
                1
            }
            Ty::TaggedEnum(s) => {
                self.text(p + 1, s);
                2
            }
            Ty::Number => 3,
            Ty::String => 4,
            Ty::Bool => 5,
            Ty::Unit => 6,
            Ty::Option(x) | Ty::List(x) | Ty::BoundedList(x, _) => {
                let q = self.reserve(p, 1);
                self.ty(q, x);
                match t {
                    Ty::Option(_) => 7,
                    Ty::List(_) => 8,
                    Ty::BoundedList(_, k) => {
                        self.rows[p + 7] = *k;
                        9
                    }
                    _ => unreachable!(),
                }
            }
            Ty::Record(s) => {
                self.text(p + 1, s);
                10
            }
            Ty::Action(_) => 11,
            Ty::Unknown => 12,
        };
        self.rows[p] = tag;
    }
    fn shape(&mut self, tag: u32, name: &str, fields: &[(String, Ty)]) {
        let p = self.rows.len();
        self.rows.resize(p + 11, 0);
        self.spans.push(self.spans[0]);
        self.rows[p] = tag;
        self.text(p + 1, name);
        let q = self.reserve(p, fields.len());
        for (i, (s, t)) in fields.iter().enumerate() {
            self.text(q + i * 11 + 9, s);
            self.ty(q + i * 11, t);
        }
    }
    fn exprs(&mut self, p: usize, args: &[Expr]) {
        let q = self.reserve(p, args.len());
        for (i, a) in args.iter().enumerate() {
            self.expr(q + i * 11, a);
        }
    }
    fn expr(&mut self, p: usize, x: &Expr) {
        self.spans[p / 11] = x.span();
        let tag = match x {
            Expr::Number(v, _) => {
                self.rows[p + 7] = v.to_bits() as u32;
                self.rows[p + 8] = (v.to_bits() >> 32) as u32;
                16
            }
            Expr::Str(s, _) => {
                self.text(p + 1, s);
                17
            }
            Expr::Bool(b, _) => {
                self.rows[p + 7] = *b as u32;
                18
            }
            Expr::None(_) => 19,
            Expr::Some(v, _) => {
                self.exprs(p, std::slice::from_ref(v.as_ref()));
                20
            }
            Expr::List(xs, _) => {
                self.exprs(p, xs);
                21
            }
            Expr::Call(s, xs, _) => {
                self.text(p + 1, s);
                self.exprs(p, xs);
                22
            }
            Expr::NamedArg(s, v, _) => {
                self.text(p + 1, s);
                self.exprs(p, std::slice::from_ref(v.as_ref()));
                23
            }
            Expr::Unary(UnOp::Neg, v, _) => {
                self.exprs(p, std::slice::from_ref(v.as_ref()));
                24
            }
            Expr::Template(parts, _) => {
                let q = self.reserve(p, parts.len());
                for (i, part) in parts.iter().enumerate() {
                    let j = q + i * 11;
                    match part {
                        TemplatePart::Text(s) => {
                            self.rows[j] = 26;
                            self.text(j + 1, s)
                        }
                        TemplatePart::Expr(_) => self.rows[j] = 27,
                    }
                }
                25
            }
            _ => 27,
        };
        self.rows[p] = tag;
    }
    pub fn pack(ty: &Ty, args: &[Expr], shapes: &Shapes, path: &str, span: Span) -> Self {
        let mut w = Self {
            spans: vec![span; 2],
            rows: vec![0; 22],
            data: vec![],
        };
        w.ty(0, ty);
        w.rows[11] = 22;
        w.text(12, path);
        w.exprs(11, args);
        for (name, fields) in &shapes.map {
            w.shape(13, name, fields);
        }
        for name in shapes.tagged_enums.keys() {
            w.shape(14, name, &shapes.enum_record_fields(name).unwrap());
        }
        w
    }
}
