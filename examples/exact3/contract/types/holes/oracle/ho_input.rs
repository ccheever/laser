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

use crate::Shapes;
use contract_syntax::{Expr, Sequence, UnOp};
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

pub(crate) fn message(candidates: &[String], scope: &[(String, String)]) -> Tape {
    let mut t = Tape::default();
    t.p.push(candidates.len() as u32);
    for name in candidates {
        t.a.push_str(name);
        t.p.push(name.len() as u32)
    }
    for (name, ty) in scope {
        t.a.push_str(name);
        t.a.push_str(ty);
        t.p.extend([name.len() as u32, ty.len() as u32]);
    }
    t
}

// Numeric tags mirror the Expected variants. Payload and unification
// answers are borrowed from the adjacent event and type modules.
pub(crate) struct Goal<'a>(
    pub u32,
    pub Option<&'a Ty>,
    pub &'a str,
    pub Option<&'a str>,
);
impl Goal<'_> {
    pub(crate) fn description(&self) -> Tape {
        let mut t = Tape::default();
        t.p.extend([self.0, self.1.map(tag).unwrap_or(12)]);
        if let Some(ty) = self.1 {
            t.a = ty.to_string()
        }
        if self.0 == 7 {
            for (_, ty) in crate::payload::handler_parameters(self.2, self.3) {
                t.p.push(ty.len() as u32);
                t.a.push_str(ty)
            }
        }
        t
    }
    pub(crate) fn scope<'s>(
        &self,
        s: &'s crate::Scope,
    ) -> (Tape, Vec<&'s (String, crate::Ref, Ty)>) {
        use crate::Ref;
        let rows: Vec<_> = s.frames.iter().flat_map(|f| f.names.iter()).collect();
        let mut t = Tape::default();
        t.p.extend([rows.len() as u32, s.frames.len() as u32]);
        for (name, r, ty) in &rows {
            let pair = t.word(name);
            let kind = match r {
                Ref::Action(_) => 4,
                Ref::Prop(_) => 5,
                _ => 0,
            };
            t.p.extend([pair[0], pair[1], kind, tag(ty)]);
        }
        let params = |ty: &Ty| match ty {
            Ty::Action(Some(v)) => v.len() as u32,
            _ => u32::MAX,
        };
        t.p.extend([
            self.0,
            self.1.map(tag).unwrap_or(12),
            self.1.map(params).unwrap_or(u32::MAX),
        ]);
        for f in &s.frames {
            t.p.push(f.names.len() as u32)
        }
        let j = t.p.len();
        t.p.resize(j + rows.len(), 0);
        for (i, (_, _, ty)) in rows.iter().enumerate() {
            t.p[j + i] = t.p.len() as u32;
            let unified = self.1.is_some_and(|v| ty.unify(v).is_some());
            let accept = if let Ty::Action(Some(v)) = ty {
                crate::payload::handler_accepts(self.2, 0, v)
            } else {
                false
            };
            t.p.extend([params(ty), unified as u32, accept as u32]);
            if let (Some(Ty::Action(Some(want))), Ty::Action(Some(got))) = (self.1, ty) {
                t.p.extend(
                    want.iter()
                        .zip(got)
                        .map(|(a, b)| a.unify(b).is_some() as u32),
                );
            }
        }
        (t, rows)
    }
}

pub(crate) fn span(s: contract_syntax::Span) -> [u32; 4] {
    [s.line, s.col, s.end_col, s.source_id]
}
pub(crate) fn publication(
    visited: &[contract_syntax::Span],
    requested: &[contract_syntax::Span],
) -> Vec<u32> {
    let mut p = vec![visited.len() as u32];
    for &s in visited.iter().chain(requested) {
        p.extend(span(s))
    }
    p
}
pub(crate) fn suppression(
    id: &str,
    at: contract_syntax::Span,
    requested: &[contract_syntax::Span],
    known: &[contract_syntax::Span],
    decls: &[(contract_syntax::Span, &Expr)],
) -> Tape {
    let mut t = Tape::default();
    t.a = id.into();
    t.p.extend(span(at));
    t.p.extend([requested.len() as u32, known.len() as u32]);
    for &s in requested.iter().chain(known) {
        t.p.extend(span(s))
    }
    for &(site, expr) in decls {
        t.p.extend(span(site));
        t.p.extend(span(expr.span()));
        let at = t.p.len();
        t.p.push(0);
        for e in expr.walk() {
            if let Expr::Hole(s) = e {
                t.p.extend(span(*s))
            }
        }
        t.p[at] = t.p.len() as u32;
    }
    t
}

pub(crate) fn query<'s>(names: impl IntoIterator<Item = &'s str>, last: bool) -> Tape {
    let mut t = Tape::default();
    t.p.push(last as u32);
    for s in names {
        let pair = t.word(s);
        t.p.extend(pair)
    }
    t
}
pub(crate) fn access<'a>(
    c: &contract_syntax::Component,
    r: &'a contract_syntax::ResourceDecl,
) -> (Tape, Vec<(&'a str, contract_syntax::Span)>) {
    let mut t = Tape::default();
    t.p.extend([3, 1, 0, 0, 0]);
    let name = |t: &mut Tape, key: &str| {
        let pair = t.word(key);
        t.p.extend(pair)
    };
    for st in &c.states {
        name(&mut t, &st.name)
    }
    t.p[2] = t.p.len() as u32;
    for (d, x) in contract_syntax::inline::resolved_derives(c).unwrap_or_default() {
        name(&mut t, &d.name);
        let j = t.p.len();
        t.p.push(0);
        for node in x.walk() {
            if let Expr::Ident(id, ..) = node {
                name(&mut t, id)
            }
        }
        t.p[j] = t.p.len() as u32;
    }
    t.p[3] = t.p.len() as u32;
    for key in r.request_reads() {
        name(&mut t, &key)
    }
    t.p[4] = t.p.len() as u32;
    let mut ids = vec![];
    for e in r
        .args
        .iter()
        .chain(&r.gate)
        .chain(r.pages.iter().map(|q| &q.next))
    {
        for x in e.walk() {
            if let Expr::Ident(id, sp) = x {
                name(&mut t, id);
                ids.push((id.as_str(), *sp))
            }
        }
    }
    (t, ids)
}
