use crate::{
    arg_input::Args,
    arms,
    ck::{k, text},
    ck_input::tag,
    disagree, infer, Ref, Scope, Shapes, Ty, TypeError,
};
use contract_syntax::Expr;

pub(super) fn glass_group_value(e: &Expr, scope: &Scope, s: &Shapes) -> Result<Ty, TypeError> {
    value(e, scope, s, true)
}
pub(super) fn style_value(e: &Expr, scope: &Scope, s: &Shapes) -> Result<Ty, TypeError> {
    value(e, scope, s, false)
}
fn value(e: &Expr, scope: &Scope, s: &Shapes, glass: bool) -> Result<Ty, TypeError> {
    let mut q = Args::expr(e);
    q.p[2] = glass as u32;
    q.p[3..6].fill(u32::MAX);
    let ask = |q: &Args| text(k::ct_checks_value, &q.p, "", &q.names, "", "").0;
    match ask(&q) {
        3 => Ok(Ty::Number),
        12 => Ok(Ty::Unknown),
        100 => infer(e, scope, s),
        mode @ (101 | 102) => {
            let Expr::Let {
                name,
                value: source,
                body,
                ..
            } = e
            else {
                unreachable!()
            };
            let t = match mode {
                101 => infer(source, scope, s)?,
                _ => glass_group_value(source, scope, s)?,
            };
            let mut inner = scope.clone();
            inner.push(vec![(name.clone(), Ref::Local(0), t)]);
            value(body, &inner, s, glass)
        }
        103 => {
            let (x, y) = arms(
                e,
                scope,
                s,
                if glass {
                    glass_group_value
                } else {
                    style_value
                },
            )?;
            let joined = x.unify(&y);
            q.p[4] = tag(&x);
            q.p[5] = tag(&y);
            q.p[13] = joined.as_ref().map_or(13, tag);
            match ask(&q) {
                13 => Err(disagree(e, &x, &y)),
                12 => Ok(Ty::Unknown),
                _ => Ok(joined.unwrap()),
            }
        }
        _ => unreachable!(),
    }
}
