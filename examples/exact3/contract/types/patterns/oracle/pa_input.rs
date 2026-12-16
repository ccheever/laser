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
use crate::Types;
use contract_syntax::{Expanded, File, Owner, ResourceDecl};
pub fn each(mode: u32, r: &ResourceDecl, t: &Ty) -> [u32; 4] {
    [
        mode,
        tag(t),
        r.pages.is_some() as u32,
        r.each.is_some() as u32,
    ]
}
pub fn persist(t: &Ty) -> ([u32; 4], String, String) {
    let el = match t {
        Ty::List(v) | Ty::BoundedList(v, _) | Ty::Option(v) => Some(v),
        _ => None,
    };
    (
        [0, tag(t), el.map_or(12, |v| tag(v)), t.is_complete() as u32],
        t.to_string(),
        el.map_or_else(String::new, |v| v.to_string()),
    )
}
pub fn settings(file: &File, ty: &Types, ex: &Expanded) -> Tape {
    let mut x = Tape::default();
    let ct = ty.components.first();
    x.p.extend([
        2,
        file.components
            .iter()
            .skip(1)
            .map(|c| c.persist.len() as u32)
            .sum(),
        ct.is_some() as u32,
        0,
        ex.root.persist.len() as u32,
        ct.map_or(0, |c| c.slots.len() as u32),
    ]);
    for (state, o) in ex.root.states.iter().zip(&ex.owners) {
        let [a, b] = x.word(&state.name);
        x.p.extend([a, b, (*o == Owner::Root) as u32]);
        x.p[3] += 1
    }
    for decl in &ex.root.persist {
        let pair = x.word(&decl.name);
        x.p.extend(pair)
    }
    x
}
pub fn resources(ex: &Expanded) -> Tape {
    let mut x = Tape::default();
    x.p.extend([0, ex.root.resources.len() as u32]);
    for r in &ex.root.resources {
        let [a, b] = x.word(&r.name);
        let [c, d] = x.word(&r.source);
        x.p.extend([
            a,
            b,
            c,
            d,
            r.args.len() as u32,
            r.placeholder.is_some() as u32,
            r.each.is_some() as u32,
            r.pages.is_some() as u32,
        ])
    }
    x
}

use contract_syntax::{Component, Expr, PropertyDecl, PropertyKind, Span};
pub fn header(decl: &PropertyDecl) -> (u32, &str) {
    match &decl.kind {
        PropertyKind::Always => (2, &decl.name),
        PropertyKind::Clock => (3, &decl.name),
        PropertyKind::NeverRefuses => (4, &decl.name),
        PropertyKind::After(name) => (5, name),
    }
}
pub fn names(c: &Component, mode: u32, flag: bool) -> Tape {
    let mut x = Tape::default();
    x.p.extend([mode, flag as u32, 0]);
    let mut add = |k, s: &str| {
        let [off, n] = x.word(s);
        x.p.extend([k, off, n]);
        x.p[2] += 1;
    };
    for r in &c.actions {
        add(0, &r.name)
    }
    for r in &c.states {
        add(1, &r.name)
    }
    for r in &c.mutations {
        add(2, &r.name)
    }
    for r in &c.derives {
        add(3, &r.name)
    }
    x
}
pub fn tree(c: &Component, e: &Expr, allow: bool) -> (Tape, Vec<Span>) {
    fn visit(x: &mut Tape, spans: &mut Vec<Span>, e: &Expr) {
        let (kind, name) = match e {
            Expr::Ident(s, _) => (0, s.as_str()),
            Expr::Call(s, ..) => (1, s.as_str()),
            Expr::Unary(..) => (2, ""),
            Expr::Binary(..) => (3, ""),
            Expr::Ternary(..) => (4, ""),
            Expr::Member(..) => (5, ""),
            Expr::Some(..) => (6, ""),
            Expr::Typed(..) => (7, ""),
            Expr::ParseId { .. } => (8, ""),
            Expr::List(..) => (9, ""),
            _ => (10, ""),
        };
        let [off, n] = x.word(name);
        let at = x.p.len();
        x.p.extend([kind, 0, off, n]);
        spans.push(e.span());
        for child in e.operands() {
            visit(x, spans, child)
        }
        x.p[at + 1] = spans.len() as u32;
    }
    let mut x = names(c, 0, allow);
    let mut spans = vec![];
    visit(&mut x, &mut spans, e);
    (x, spans)
}

use crate::{match_arms::MatchKind, Shapes};
use contract_syntax::ast::vnext::{MatchPattern, OutcomeSubject};
use std::collections::BTreeSet;
pub fn subject(t: &Ty, o: Option<&OutcomeSubject>, sh: &Shapes) -> ([u32; 5], String) {
    let en = if let Ty::TaggedEnum(n) = t {
        n.clone()
    } else {
        String::new()
    };
    (
        [
            1,
            tag(t),
            o.is_some() as u32,
            o.map_or(false, |o| o.is_mutation) as u32,
            sh.tagged_enums.contains_key(&en) as u32,
        ],
        en,
    )
}
pub fn kind_id(kind: &MatchKind) -> u32 {
    match kind {
        MatchKind::Unknown => 0,
        MatchKind::Outcome { .. } => 1,
        MatchKind::TaggedEnum(_) => 2,
        MatchKind::StringEnum(_) => 3,
        MatchKind::String => 4,
    }
}
pub fn arm<'a>(
    kind: &'a MatchKind,
    pat: &'a MatchPattern,
    sh: &Shapes,
    prior: &BTreeSet<String>,
    wild: bool,
    loose: bool,
) -> (Tape, &'a str, &'a str, &'a str) {
    let mut x = Tape::default();
    x.p.extend([
        kind_id(kind),
        0,
        0,
        wild as u32,
        loose as u32,
        0,
        0,
        0,
        prior.len() as u32,
        0,
    ]);
    fn row(x: &mut Tape, name: &str, n: usize) {
        let [a, b] = x.word(name);
        x.p.extend([a, b, n as u32])
    }
    let b = match kind {
        MatchKind::Outcome {
            name,
            is_mutation,
            has_gate,
            ..
        } => {
            x.p[1] = *is_mutation as u32;
            x.p[2] = *has_gate as u32;
            name.as_str()
        }
        MatchKind::TaggedEnum(n) => {
            if let Some(rows) = sh.tagged_enums.get(n) {
                for (key, fields) in rows {
                    row(&mut x, key, fields.len());
                    x.p[7] += 1
                }
            }
            n.as_str()
        }
        MatchKind::StringEnum(keys) => {
            for k in keys {
                row(&mut x, k, 0);
                x.p[7] += 1
            }
            ""
        }
        _ => "",
    };
    for k in prior {
        row(&mut x, k, 0)
    }
    let (c, d, names) = match pat {
        MatchPattern::Variant {
            qualifier,
            variant,
            bindings,
        } => {
            x.p[5] = 2;
            x.p[6] = qualifier.is_some() as u32;
            (
                variant.as_str(),
                qualifier.as_deref().unwrap_or(""),
                bindings.as_slice(),
            )
        }
        MatchPattern::StrLits(keys) => {
            x.p[5] = 1;
            ("", "", keys.as_slice())
        }
        MatchPattern::Wildcard => ("", "", &[][..]),
    };
    x.p[9] = names.len() as u32;
    for k in names {
        row(&mut x, k, 0)
    }
    (x, b, c, d)
}

pub fn reference(r: Option<crate::Ref>) -> u32 {
    use crate::Ref::*;
    match r {
        None => 0,
        Some(Slot(_)) => 1,
        Some(Derive(_)) => 2,
        Some(Resource(_)) => 3,
        Some(Mutation(_)) => 4,
        Some(Action(_)) => 5,
        Some(Prop(_)) => 6,
        Some(Param(_)) => 7,
        Some(Item(_)) => 8,
        Some(Index(_)) => 9,
        Some(Bound(_)) => 10,
        Some(Local(_)) => 11,
    }
}

use contract_syntax::{Binding, Node};
pub struct Graph<'a> {
    pub x: Tape,
    pub nodes: Vec<&'a Node>,
    pub bindings: Vec<&'a Binding>,
    pub wants: Vec<(usize, usize)>,
}
impl<'a> Graph<'a> {
    fn provide(&mut self, rows: &'a [Binding]) -> u32 {
        let off = self.x.p.len() as u32;
        for b in rows {
            let [at, len] = self.x.word(&b.name);
            self.x.p.extend([at, len, self.bindings.len() as u32]);
            self.bindings.push(b)
        }
        off
    }
    fn block(&mut self, rows: &'a [Node]) -> u32 {
        let mut first = 0;
        let mut prev = None;
        for node in rows {
            let at = self.x.p.len();
            self.x.p.extend([0, self.nodes.len() as u32, 0, 0, 0, 0]);
            self.nodes.push(node);
            if let Some(j) = prev {
                self.x.p[j] = at as u32
            } else {
                first = at as u32
            }
            prev = Some(at + 2);
            let (kind, sub, b, c) = match node {
                Node::Use { name, children, .. } => {
                    let [b, c] = self.x.word(name);
                    (1, self.block(children), b, c)
                }
                Node::Children { .. } => (2, 0, 0, 0),
                Node::Element { children: body, .. }
                | Node::Section { body, .. }
                | Node::WithStyle { body, .. } => (3, self.block(body), 0, 0),
                Node::When {
                    then, otherwise, ..
                } => (4, self.block(then), self.block(otherwise), 0),
                Node::Each { body, .. } => (5, self.block(body), 0, 0),
                Node::Match { some, none, .. } => (6, self.block(&some.1), self.block(none), 0),
                Node::MatchArms { arms, .. } => {
                    let start = self.x.p.len();
                    self.x.p.resize(start + arms.len(), 0);
                    for (j, arm) in arms.iter().enumerate() {
                        let body = self.block(&arm.body);
                        self.x.p[start + j] = body
                    }
                    (8, start as u32, arms.len() as u32, 0)
                }
                Node::Let { body, .. } => (10, self.block(body), 0, 0),
                Node::Empty(_) | Node::Hole(_) | Node::Slot { .. } => (0, 0, 0, 0),
            };
            self.x.p[at] = kind;
            self.x.p[at + 3..at + 6].copy_from_slice(&[sub, b, c])
        }
        first
    }
}
pub fn graph<'a>(
    nodes: &'a [Node],
    provides: &'a [Binding],
    types: &Types,
    file: &'a File,
    closed: &BTreeSet<String>,
) -> Graph<'a> {
    let mut g = Graph {
        x: Tape::default(),
        nodes: vec![],
        bindings: vec![],
        wants: vec![],
    };
    let size = 6 + 9 * file.components.len();
    g.x.p.resize(size, 0);
    g.x.p[0] = file.components.len() as u32;
    g.x.p[1] = provides.len() as u32;
    g.x.p[4] = closed.len() as u32;
    g.x.p[5] = size as u32;
    for name in closed {
        let key = g.x.word(name);
        g.x.p.extend(key)
    }
    g.x.p[2] = g.provide(provides);
    g.x.p[3] = g.block(nodes);
    for (i, comp) in file.components.iter().enumerate() {
        let [a, b] = g.x.word(&comp.name);
        let gifts = g.provide(&comp.provides);
        let asks = g.x.p.len() as u32;
        for (j, param) in comp.injects.iter().enumerate() {
            let index = comp.props.len() + j;
            let [off, len] = g.x.word(&param.name);
            let ty = types
                .components
                .get(i)
                .and_then(|ct| ct.props.get(index))
                .map_or(12, tag);
            g.x.p.extend([off, len, g.wants.len() as u32, ty]);
            g.wants.push((i, index));
        }
        let block = g.block(&comp.view);
        let row = 6 + 9 * i;
        g.x.p[row..row + 9].copy_from_slice(&[
            a,
            b,
            comp.slot as u32,
            comp.provides.len() as u32,
            gifts,
            comp.injects.len() as u32,
            asks,
            block,
            comp.props.len() as u32,
        ]);
    }
    g
}
