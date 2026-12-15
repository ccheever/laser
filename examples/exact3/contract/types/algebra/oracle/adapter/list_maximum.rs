use crate::{
    ag::{k, tag},
    infer, Scope, Shapes, Ty,
};
use contract_syntax::{Expr, File, Span};
#[path = "length_input.rs"]
mod input;

fn query(mode: u32, n: u32, writer: bool, t: &Ty, x: &Expr, scope: &Scope, s: &Shapes) -> u64 {
    let (mut p, names, nodes) = input::expression(mode, n, writer, t, x, s);
    let mut work = vec![0; 4 * nodes.len()];
    loop {
        let r = k::ct_ag_length(&p, names.as_bytes(), &mut work).unwrap();
        match r >> 32 {
            0 | 1 => return r,
            2 => {
                let j = r as u32 as usize;
                let t = infer(nodes[j], scope, s).unwrap_or(Ty::Unknown);
                p[11 + 8 * j..13 + 8 * j].copy_from_slice(&input::pair(&t));
            }
            _ => unreachable!(),
        }
    }
}
pub(super) fn declared_in(file: &File) -> bool {
    k::ct_ag_maximum(&input::file(file)).unwrap() == 1
}
pub(super) fn range_maximum(count: &Expr, scope: &Scope, s: &Shapes) -> Option<u32> {
    query(1, 0, false, &Ty::Unknown, count, scope, s)
        .try_into()
        .ok()
}
pub(super) fn slice_maximum(args: &[Expr]) -> Option<u32> {
    // A synthetic list lends the sibling range without assigning a call name.
    let row = Expr::List(args.to_vec(), Span::point(0, 0));
    query(
        2,
        0,
        false,
        &Ty::Unknown,
        &row,
        &Scope::default(),
        &Shapes::default(),
    )
    .try_into()
    .ok()
}
pub(super) fn fits(n: u32, x: &Expr, t: &Ty, scope: &Scope, s: &Shapes, w: bool) -> bool {
    query(0, n, w, t, x, scope, s) == 1
}
impl Ty {
    /// The maximum declared at the outer list.
    pub fn list_maximum(&self) -> Option<u32> {
        let [tag, n] = input::pair(self);
        k::ct_ag_maximum(&[0, tag, n]).unwrap().try_into().ok()
    }
    /// Whether a list maximum occurs anywhere in the type.
    pub fn contains_list_maximum(&self) -> bool {
        k::ct_ag_maximum(&input::tree(self)).unwrap() == 1
    }
}
