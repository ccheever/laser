pub(crate) fn tag(t: &Ty) -> u32 {
    match t {
        Ty::Enum(_) => 0,
        Ty::Id(..) => 1,
        Ty::TaggedEnum(_) => 2,
        Ty::Number => 3,
        Ty::String => 4,
        Ty::Bool => 5,
        Ty::Unit => 6,
        Ty::Option(_) => 7,
        Ty::List(_) => 8,
        Ty::BoundedList(..) => 9,
        Ty::Record(_) => 10,
        Ty::Action(_) => 11,
        Ty::Unknown => 12,
    }
}
use crate::Ty;

#[derive(Default)]
pub struct Tape {
    pub p: Vec<u32>,
    pub a: String,
}
impl Tape {
    pub fn word(&mut self, s: &str) -> [u32; 2] {
        let at = self.a.len() as u32;
        self.a.push_str(s);
        [at, s.len() as u32]
    }
}
pub fn pair(op: u32, x: (f64, f64, bool, u32), y: (f64, f64, bool, u32)) -> [u32; 11] {
    let mut p = [0; 11];
    p[0] = op;
    for (out, (lo, hi, s, seq)) in p[1..].chunks_exact_mut(5).zip([x, y]) {
        out[0] = s as u32 | seq << 1;
        out[1] = lo.to_bits() as u32;
        out[2] = (lo.to_bits() >> 32) as u32;
        out[3] = hi.to_bits() as u32;
        out[4] = (hi.to_bits() >> 32) as u32;
    }
    p
}

use contract_syntax::{BinOp, Expr, UnOp};
pub fn cmp(op: BinOp) -> u32 {
    match op {
        BinOp::Ge => 1,
        BinOp::Gt => 2,
        BinOp::Le => 3,
        BinOp::Lt => 4,
        BinOp::Eq => 5,
        BinOp::Ne => 6,
        _ => 0,
    }
}
pub fn child(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Member(x, ..) => Some(x),
        Expr::Call(_, args, _) => args.first(),
        _ => None,
    }
}
pub fn guard<'a>(
    e: &'a Expr,
    truth: bool,
    strip: fn(&Expr) -> &Expr,
) -> ([u32; 14], &'a str, &'a str, &'a str) {
    let mut p = [0; 14];
    p[1] = truth as u32;
    let mut name = "";
    let (x, y) = match e {
        Expr::Unary(UnOp::Not, ..) => {
            p[0] = 1;
            (None, None)
        }
        Expr::Binary(op, x, y, _) => {
            p[0] = match op {
                BinOp::And => 2,
                BinOp::Or => 3,
                _ => 5,
            };
            p[2] = cmp(*op);
            (Some(x.as_ref()), Some(y.as_ref()))
        }
        Expr::Call(n, args, _) => {
            p[0] = 4;
            name = n;
            p[3] = args.len() as u32;
            (args.first(), None)
        }
        _ => (None, None),
    };
    let mut names = [""; 2];
    for (j, v) in [x, y].into_iter().enumerate() {
        let Some(item) = v.map(strip) else { continue };
        let i = 4 + j * 5;
        let (kind, n, field, bits) = match item {
            Expr::Ident(..) => (1, 0, "", 0),
            Expr::Str(s, _) => (2, s.len(), "", 0),
            Expr::List(xs, _) => (2, xs.len(), "", 0),
            Expr::Member(_, f, _) => (3, 0, f.as_str(), 0),
            Expr::Call(f, args, _) => (4, args.len(), f.as_str(), 0),
            Expr::Number(n, _) => (5, 0, "", n.to_bits()),
            _ => (0, 0, "", 0),
        };
        names[j] = field;
        p[i..i + 5].copy_from_slice(&[
            kind,
            n as u32,
            matches!(child(item).map(strip), Some(Expr::Ident(..))) as u32,
            bits as u32,
            (bits >> 32) as u32,
        ])
    }
    (p, name, names[0], names[1])
}

pub type Fact = (f64, f64, bool, u32);
pub const RAW: Fact = (0., 0., false, 0);
pub fn eval(op: u32, x: Fact, y: Fact) -> Vec<u32> {
    let mut p = pair(op, x, y).to_vec();
    p.resize(17, 0);
    p
}
pub fn arg(p: &mut Vec<u32>, x: Fact) {
    p.extend_from_slice(&pair(0, x, RAW)[1..6])
}
pub fn operand<'a>(p: &mut [u32], e: &'a Expr, t: Option<&Ty>) -> &'a [u8] {
    p[12] = t.map(tag).unwrap_or(12);
    if let Some(Ty::BoundedList(_, k)) = t {
        p[15] = *k;
    }
    match e {
        Expr::Str(s, _) => {
            p[13] = 1;
            s.as_bytes()
        }
        Expr::List(items, _) => {
            p[13] = 2;
            p[14] = items.len() as u32;
            &[]
        }
        _ => &[],
    }
}
pub fn project(fields: &[Expr], kind: bool, ty: bool) -> Tape {
    let mut t = Tape::default();
    t.p.extend([kind as u32, ty as u32]);
    for e in fields {
        if let Expr::NamedArg(k, ..) = e {
            let [at, n] = t.word(k);
            t.p.extend([1, at, n]);
        } else {
            t.p.extend([0, 0, 0])
        }
    }
    t
}
pub fn relation(a: &Expr, b: &Expr, strip: fn(&Expr) -> &Expr) -> u32 {
    let mut flags = 0;
    if let Expr::Unary(UnOp::Neg, x, _) = a {
        flags |= 4;
        flags |= (strip(x) == b) as u32
    }
    if let Expr::Unary(UnOp::Neg, x, _) = b {
        flags |= ((strip(x) == a) as u32) << 1
    }
    flags
}
pub fn binary(op: BinOp) -> u32 {
    match op {
        BinOp::Add => 6,
        BinOp::Sub => 7,
        BinOp::Mul => 8,
        BinOp::Div => 9,
        BinOp::Rem => 10,
        _ => 0,
    }
}
pub fn form(e: &Expr) -> u32 {
    match e {
        Expr::Str(..) => 1,
        Expr::Template(..) => 2,
        _ => 0,
    }
}

use crate::Shapes;
use contract_syntax::ast::vnext::{
    RefinementKind as Kind, RefinementTarget as Target, ScalarRefinement as Refinement,
};
use std::collections::BTreeMap;
pub fn requirement(kind: &Kind, f: Fact, hole: bool) -> Vec<u32> {
    let (op, lo, hi) = match kind {
        Kind::Range { min, max } => (1, *min, *max),
        Kind::NonEmpty => (2, 0., 0.),
    };
    let mut p = pair(op, f, (lo, hi, false, 0)).to_vec();
    p.push(hole as u32);
    p
}
pub fn ingress(shapes: &Shapes, ty: &Ty, refs: &[&Refinement]) -> Vec<u32> {
    fn vertex(mut t: &Ty) -> Option<(bool, &str)> {
        while let Ty::List(x) | Ty::Option(x) | Ty::BoundedList(x, ..) = t {
            t = x;
        }
        match t {
            Ty::Record(k) => Some((false, k)),
            Ty::TaggedEnum(k) => Some((true, k)),
            _ => None,
        }
    }
    let mut vertices = BTreeMap::new();
    let mut ids = BTreeMap::new();
    let mut positions = vec![];
    let mut edges = vec![];
    for (k, fields) in &shapes.map {
        vertices.insert(
            (false, k.as_str()),
            fields
                .iter()
                .filter_map(|(_, t)| vertex(t))
                .collect::<Vec<_>>(),
        );
    }
    for (k, variants) in &shapes.tagged_enums {
        vertices.insert(
            (true, k.as_str()),
            variants
                .iter()
                .flat_map(|(_, fields)| fields.iter().filter_map(|(_, t)| vertex(t)))
                .collect(),
        );
    }
    for r in refs {
        if let Target::ShapeField { shape, .. } = &r.target {
            vertices.entry((false, shape)).or_default();
        }
    }
    for (i, &k) in vertices.keys().enumerate() {
        ids.insert(k, i as u32);
    }
    let count = vertices.len() as u32;
    let mut p = vec![
        count,
        vertex(ty)
            .and_then(|k| ids.get(&k).copied())
            .unwrap_or(count),
        refs.len() as u32,
    ];
    let start = count + 4 + 2 * refs.len() as u32;
    for v in vertices.values() {
        positions.push(start + edges.len() as u32);
        edges.extend(v.iter().filter_map(|k| ids.get(k).copied()));
    }
    positions.push(start + edges.len() as u32);
    p.extend(positions);
    let mut desc = BTreeMap::new();
    for r in refs {
        let Target::ShapeField { shape, .. } = &r.target else {
            unreachable!()
        };
        let n = desc.len() as u32;
        p.extend([
            ids[&(false, shape.as_str())],
            *desc.entry(r.target.describe()).or_insert(n),
        ]);
    }
    p.extend(edges);
    p
}

pub fn target_packet(
    mode: u32,
    shape: bool,
    function: bool,
    has_refined_fields: bool,
    rows: &[[u32; 5]],
) -> Vec<u32> {
    let mut p = vec![
        mode,
        shape as u32,
        function as u32,
        has_refined_fields as u32,
    ];
    for row in rows {
        p.extend(row)
    }
    p
}

use contract_syntax::{Node, TemplatePart};
#[derive(Clone, Copy)]
pub enum Syntax<'a> {
    Expression(&'a Expr),
    View(&'a Node),
    Block,
}
#[derive(Default)]
pub struct Tree<'a> {
    pub p: Vec<u32>,
    pub items: Vec<Syntax<'a>>,
}
impl<'a> Tree<'a> {
    fn begin(&mut self, x: Syntax<'a>) -> usize {
        let at = self.p.len();
        self.items.push(x);
        self.p.extend([0, 0]);
        at
    }
    fn end(&mut self, at: usize, tag: u32) {
        self.p[at] = tag;
        self.p[at + 1] = self.items.len() as u32;
    }
    pub fn expr(&mut self, x: &'a Expr) {
        let at = self.begin(Syntax::Expression(x));
        let tag = match x {
            Expr::Typed(v, ..)
            | Expr::ParseId { expr: v, .. }
            | Expr::Some(v, ..)
            | Expr::Unary(_, v, _)
            | Expr::Member(v, ..)
            | Expr::NamedArg(_, v, _)
            | Expr::OutcomeIs { subject: v, .. } => {
                self.expr(v);
                0
            }
            Expr::Binary(_, a, b, _) => {
                self.expr(a);
                self.expr(b);
                0
            }
            Expr::List(xs, _) | Expr::EnumVariant { args: xs, .. } => {
                for v in xs {
                    self.expr(v)
                }
                0
            }
            Expr::Template(xs, _) => {
                for p in xs {
                    if let TemplatePart::Expr(v) = p {
                        self.expr(v)
                    }
                }
                0
            }
            Expr::Ternary(cond, t, f, _) => {
                self.expr(cond);
                self.expr(t);
                self.expr(f);
                1
            }
            Expr::Let { value, body, .. } => {
                self.expr(value);
                self.expr(body);
                2
            }
            Expr::Match {
                subject,
                some,
                none,
                ..
            } => {
                self.expr(subject);
                self.expr(some);
                self.expr(none);
                3
            }
            Expr::EnumMatch { subject, arms, .. } => {
                self.expr(subject);
                for arm in arms {
                    self.expr(&arm.body)
                }
                4
            }
            Expr::Arrow { body, .. } => {
                self.expr(body);
                5
            }
            Expr::Call(_, args, _) => {
                for e in args {
                    self.expr(e)
                }
                8
            }
            Expr::RecordUpdate { base, fields, .. } => {
                self.expr(base);
                for e in fields {
                    self.expr(e)
                }
                9
            }
            _ => 0,
        };
        self.end(at, tag)
    }
    pub fn nodes(&mut self, nodes: &'a [Node]) {
        let root = self.begin(Syntax::Block);
        for n in nodes {
            let at = self.begin(Syntax::View(n));
            let tag = match n {
                Node::Use { args, children, .. } => {
                    for a in args {
                        self.expr(&a.value)
                    }
                    self.nodes(children);
                    7
                }
                Node::Element {
                    positional,
                    attrs,
                    children,
                    ..
                } => {
                    for v in positional {
                        self.expr(v)
                    }
                    for a in attrs {
                        self.expr(&a.value)
                    }
                    self.nodes(children);
                    0
                }
                Node::WithStyle { attrs, body, .. } | Node::Section { attrs, body, .. } => {
                    for a in attrs {
                        self.expr(&a.value)
                    }
                    self.nodes(body);
                    0
                }
                Node::When {
                    cond,
                    then,
                    otherwise,
                    ..
                } => {
                    self.expr(cond);
                    self.nodes(then);
                    self.nodes(otherwise);
                    1
                }
                Node::Let { value, body, .. } => {
                    self.expr(value);
                    self.nodes(body);
                    2
                }
                Node::Each {
                    list, key, body, ..
                } => {
                    self.expr(list);
                    self.expr(key);
                    self.nodes(body);
                    6
                }
                Node::Match {
                    subject,
                    some,
                    none,
                    ..
                } => {
                    self.expr(subject);
                    self.nodes(&some.1);
                    self.nodes(none);
                    3
                }
                Node::MatchArms { subject, arms, .. } => {
                    self.expr(subject);
                    for a in arms {
                        self.nodes(&a.body)
                    }
                    4
                }
                _ => 0,
            };
            self.end(at, tag)
        }
        self.end(root, 0)
    }
}
