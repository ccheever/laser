use crate::Ty;
use contract_syntax::Expr;
pub fn syntax(e: &Expr) -> (u32, u32) {
    match e {
        Expr::Str(..) => (1, 0),
        Expr::Some(..) => (2, 1),
        Expr::List(xs, _) => (3, xs.len() as u32),
        Expr::Ternary(..) => (4, 2),
        Expr::Match { .. } => (5, 2),
        Expr::Let { .. } => (6, 1),
        Expr::Call(_, xs, _) => (7, xs.len() as u32),
        _ => (0, 0),
    }
}
pub fn max(t: &Ty) -> u32 {
    if let Ty::BoundedList(_, n) = t {
        *n
    } else {
        0
    }
}
pub fn members(values: &[String], mode: u32) -> (Vec<u32>, String) {
    let mut pool = String::new();
    let mut p = vec![mode];
    for s in values {
        pool.push_str(s);
        p.push(pool.len() as u32)
    }
    (p, pool)
}
pub fn assignment(init: bool, w: &Ty, h: &Ty, x: &Expr) -> [u32; 7] {
    let (form, n) = syntax(x);
    [
        init as u32,
        super::tag(w),
        max(w),
        super::tag(h),
        max(h),
        form,
        n,
    ]
}
