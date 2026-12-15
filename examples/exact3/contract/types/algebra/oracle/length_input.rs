use crate::{Shapes, Ty};
use contract_syntax::{Expr, File, Param, TypeExpr};
pub fn pair(t: &Ty) -> [u32; 2] {
    [
        super::tag(t),
        match t {
            Ty::BoundedList(_, n) => *n,
            _ => 0,
        },
    ]
}
pub fn tree(t: &Ty) -> Vec<u32> {
    let mut p = vec![1];
    let mut stack = vec![t];
    while let Some(t) = stack.pop() {
        p.extend(pair(t));
        match t {
            Ty::List(x) | Ty::Option(x) | Ty::BoundedList(x, _) => stack.push(x),
            Ty::Action(Some(args)) => stack.extend(args.iter().rev()),
            _ => {}
        }
    }
    p
}
pub fn file(f: &File) -> Vec<u32> {
    fn ty(p: &mut Vec<u32>, mut t: &TypeExpr) {
        loop {
            match t {
                TypeExpr::List(x, _) => {
                    p.extend([8, 0]);
                    t = x;
                }
                TypeExpr::Option(x, _) => {
                    p.extend([7, 0]);
                    t = x;
                }
                TypeExpr::BoundedList(x, n, _) => {
                    p.extend([9, n.get()]);
                    t = x;
                }
                _ => {
                    p.extend([12, 0]);
                    return;
                }
            }
        }
    }
    fn param(p: &mut Vec<u32>, a: &Param) {
        if let Some(t) = &a.ty {
            ty(p, t)
        }
    }
    let mut p = vec![2];
    for s in &f.shapes {
        for x in &s.fields {
            ty(&mut p, &x.ty)
        }
    }
    for e in &f.enums {
        for v in &e.variants {
            for x in &v.fields {
                ty(&mut p, &x.ty)
            }
        }
    }
    for m in &f.fns {
        ty(&mut p, &m.ret);
        for a in &m.params {
            param(&mut p, a)
        }
    }
    for s in &f.sources {
        ty(&mut p, &s.shape);
        for a in &s.params {
            param(&mut p, a)
        }
    }
    for c in &f.components {
        for a in c
            .props
            .iter()
            .chain(&c.injects)
            .chain(c.actions.iter().flat_map(|a| &a.params))
        {
            param(&mut p, a)
        }
        for r in &c.resources {
            if r.pages.is_some() {
                p.extend([13, 0]);
            }
            ty(&mut p, &r.shape)
        }
        for m in &c.mutations {
            ty(&mut p, &m.shape)
        }
        for s in &c.states {
            if let Expr::Typed(_, t, _) = &s.expr {
                ty(&mut p, t)
            }
        }
    }
    p
}
pub fn expression<'a>(
    mode: u32,
    n: u32,
    writer: bool,
    have: &Ty,
    x: &'a Expr,
    s: &Shapes,
) -> (Vec<u32>, String, Vec<&'a Expr>) {
    let mut p = vec![mode, n, writer as u32];
    p.extend(pair(have));
    let mut names = String::new();
    let mut queue = vec![x];
    let mut i = 0;
    while i < queue.len() {
        let mut row = [0, queue.len() as u32, 0, 0, 0, 0, u32::MAX, 0];
        match queue[i] {
            Expr::Number(v, _) => {
                row[0] = 1;
                row[3] = v.to_bits() as u32;
                row[4] = (v.to_bits() >> 32) as u32;
            }
            Expr::Ident(..) | Expr::Member(..) => row[0] = 2,
            Expr::List(args, _) => {
                row[0] = 3;
                row[2] = args.len() as u32;
                queue.extend(args);
            }
            Expr::Call(name, args, _) => {
                row[0] = 4;
                row[2] = args.len() as u32;
                row[3] = names.len() as u32;
                row[4] = name.len() as u32;
                row[5] = s.fns.contains_key(name) as u32;
                queue.extend(args);
                names.push_str(name);
            }
            _ => {}
        }
        p.extend(row);
        i += 1;
    }
    (p, names, queue)
}
