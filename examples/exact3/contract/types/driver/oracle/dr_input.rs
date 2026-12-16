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

use crate::{Ref, Scope};
pub(crate) fn reference(r: Ref) -> (u32, u32) {
    match r {
        Ref::Slot(i) => (0, i),
        Ref::Derive(i) => (1, i),
        Ref::Resource(i) => (2, i),
        Ref::Mutation(i) => (3, i),
        Ref::Action(i) => (4, i),
        Ref::Prop(i) => (5, i),
        Ref::Param(i) => (6, i),
        Ref::Item(i) => (7, i),
        Ref::Index(i) => (8, i),
        Ref::Bound(i) => (9, i),
        Ref::Local(i) => (10, i),
    }
}
pub(crate) fn frame_rows(s: &Scope, key: Option<&str>) -> Vec<u32> {
    let mut p = Vec::with_capacity(1 + 4 * s.frames.len());
    p.push(key.is_some() as u32);
    for f in &s.frames {
        let x = key.and_then(|name| f.find(name));
        let (k, i) = x.map(|j| reference(f.names[j].1)).unwrap_or_default();
        let row = x.map_or(0, |n| u32::try_from(n + 1).expect("binding exceeds K range"));
        p.extend([f.region as u32, row, k, i]);
    }
    p
}
pub(crate) fn span(s: contract_syntax::Span) -> [u32; 4] {
    [s.line, s.col, s.end_col, s.source_id]
}
