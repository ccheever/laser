use crate::{Scope, Shapes, Ty};
use contract_syntax::Expr;

pub fn callee<'a>(expr: &'a Expr, s: &Shapes) -> (u32, &'a str) {
    match expr {
        Expr::Call(n, _, _) => (
            1 | ((s.fns.contains_key(n) as u32) << 1)
                | ((s.static_data.contains_key(n) as u32) << 2)
                | ((s.map.contains_key(n) as u32) << 3)
                | ((s.tagged_enums.contains_key(n) as u32) << 4),
            n,
        ),
        _ => (0, ""),
    }
}

pub fn arguments(expr: &Expr) -> Vec<u32> {
    let mut v = vec![1];
    if let Expr::Call(_, args, _) = expr {
        for arg in args {
            v.push(match arg {
                Expr::Number(..) => 1,
                Expr::Str(..) => 2,
                Expr::Bool(..) => 3,
                _ => 0,
            })
        }
    }
    v
}

pub fn result(t: &Ty) -> Vec<u32> {
    let (kind, elem) = match t {
        Ty::List(e) => (1, e.as_ref()),
        Ty::BoundedList(e, _) => (2, e.as_ref()),
        _ => return vec![0, 3, 0],
    };
    vec![
        0,
        kind,
        match elem {
            Ty::String => 1,
            Ty::Enum(_) => 2,
            Ty::Unknown => 3,
            _ => 0,
        },
    ]
}

// A row lends one identifier or one binding and the enclosing binding index.
// Both kinds use byte offsets into the same pool. No scope test is resolved here.
pub fn lexical(e: &Expr, scope: &Scope) -> (Vec<u32>, String) {
    fn push(p: &mut Vec<u32>, pool: &mut String, parent: u32, kind: u32, name: &str) -> u32 {
        let at = p.len() as u32;
        p.extend([parent, kind, pool.len() as u32, name.len() as u32]);
        pool.push_str(name);
        at
    }
    fn walk(p: &mut Vec<u32>, pool: &mut String, e: &Expr, scope: &Scope, parent: u32) {
        if let Expr::Ident(n, _) = e {
            push(p, pool, parent, 1 + u32::from(scope.lookup(n).is_some()), n);
        }
        for (child, binds) in e.scoped_operands() {
            let mut up = parent;
            for name in binds.iter() {
                up = push(p, pool, up, 0, name);
            }
            walk(p, pool, child, scope, up);
        }
    }
    let mut p = vec![0, 5];
    let mut pool = String::new();
    walk(&mut p, &mut pool, e, scope, 0);
    (p, pool)
}
