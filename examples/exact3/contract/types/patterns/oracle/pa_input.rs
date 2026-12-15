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
