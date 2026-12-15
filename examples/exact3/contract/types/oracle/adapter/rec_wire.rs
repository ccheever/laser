#[path="ct_ty.rs"] mod ct_ty;
use crate::{Shapes, Ty};
use contract_syntax::{Expr, Span};
pub fn n(i: usize) -> u32 {
    u32::try_from(i).unwrap()
}
pub fn range(data: &mut Vec<u8>, s: &[u8]) -> [u32; 2] {
    let off = n(data.len());
    data.extend(s);
    [off, n(s.len())]
}
pub fn key(span: Span) -> [u32; 4] {
    [span.line, span.col, span.end_col, span.source_id]
}
pub fn fields(fields: &[(String, Ty)]) -> (Vec<u8>, Vec<u32>) {
    let mut data = vec![];
    let mut entries = vec![];
    for (i, (name, _)) in fields.iter().enumerate() {
        entries.extend([n(data.len()), 0, 0, n(i)]);
        data.extend(n(name.len()).to_le_bytes());
        data.extend(name.as_bytes());
    }
    (data, entries)
}
pub fn args(args: &[Expr]) -> (Vec<u8>, Vec<u32>) {
    let mut data = vec![];
    let mut rows = vec![];
    for e in args {
        let (form, s) = match e {
            Expr::NamedArg(name, ..) => (1, name.as_str()),
            _ => (0, ""),
        };
        rows.push(form);
        rows.extend(range(&mut data, s.as_bytes()));
    }
    (data, rows)
}
pub fn name(t: &Ty) -> &str {
    if let Ty::Record(s) = t {
        s
    } else {
        ""
    }
}
pub fn membership(s: &Shapes, name: &str) -> (u32, u32) {
    (
        s.declared.contains(name) as u32,
        s.fns.contains_key(name) as u32,
    )
}
pub fn child(arg: &Expr) -> &Expr {
    match arg {
        Expr::NamedArg(_, value, _) => value,
        _ => arg,
    }
}
pub fn nominal(
    shapes: &Shapes,
    file: &contract_syntax::File,
) -> (Vec<u8>, Vec<u32>, Vec<u32>, Vec<u32>) {
    let mut data = vec![];
    let mut names = vec![];
    let mut fields = vec![];
    let mut defs = vec![];
    for name in &shapes.declared {
        let f = shapes.map.get(name).map_or(&[][..], Vec::as_slice);
        names.extend(range(&mut data, name.as_bytes()));
        names.extend([n(fields.len()), n(f.len())]);
        for (key, t) in f {
            fields.extend(range(&mut data, key.as_bytes()));
            fields.extend(range(
                &mut data,
                &ct_ty::args(std::slice::from_ref(t)),
            ));
        }
    }
    for s in &file.shapes {
        defs.extend(range(&mut data, s.name.as_bytes()));
        defs.push(s.span.source_id);
    }
    (data, names, fields, defs)
}
pub fn tag(t: &Ty) -> u32 {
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
