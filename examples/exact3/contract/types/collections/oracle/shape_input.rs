use crate::{Shapes, Ty};
use contract_syntax::CollectionDecl;
fn kind(t: &Ty) -> u32 {
    match t {
        Ty::String => 1,
        Ty::Number => 2,
        Ty::Bool => 3,
        Ty::Enum(_) => 4,
        Ty::Id(..) => 5,
        Ty::Option(inner) => match inner.as_ref() {
            Ty::String => 6,
            Ty::Number => 7,
            Ty::Bool => 8,
            _ => 9,
        },
        _ => 10,
    }
}
pub fn keys(d: &CollectionDecl, s: &Shapes) -> [u32; 7] {
    let ty = |n: &str| s.field(&d.shape, n).map_or(0, |(_, v)| kind(v));
    [
        d.served.is_some() as u32,
        s.declared.contains(&d.shape) as u32,
        s.map.get(&d.shape).map_or(0, Vec::len) as u32,
        ty(&d.key),
        d.second_key.is_some() as u32,
        d.second_key.as_ref().map_or(0, |(n, _)| ty(n)),
        ty(&d.order),
    ]
}
pub fn field(t: &Ty, d: &CollectionDecl) -> ([u32; 3], String) {
    (
        [d.served.is_some() as u32, kind(t), d.name.len() as u32],
        format!("{}{}", d.name, d.span),
    )
}
