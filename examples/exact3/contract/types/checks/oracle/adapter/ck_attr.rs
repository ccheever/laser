fn check_surface(a: &Attr, scope: &Scope, s: &Shapes) -> Result<Vec<Ty>, TypeError> {
    attr_query(a, scope, s, true)
}
pub(super) fn check_attr(a: &Attr, scope: &Scope, s: &Shapes) -> Result<(), TypeError> {
    attr_query(a, scope, s, false).map(drop)
}
fn attr_query(a: &Attr, scope: &Scope, s: &Shapes, surface: bool) -> Result<Vec<Ty>, TypeError> {
    use crate::arg_input::{Args, ATTR_IDS};
    let mut q = Args::attr(a, scope, s, surface);
    let mut checked = vec![];
    loop {
        let (n, out) = crate::ck::ask(
            k::ct_checks_attr,
            &q.p,
            a.name.as_bytes(),
            &q.names,
            scope.component(),
            q.owner.as_bytes(),
        );
        match n {
            0 => {
                assert!(out
                    .iter()
                    .copied()
                    .eq(checked.iter().map(|ty| input::tag(ty) as u8)));
                return Ok(checked);
            }
            200 => return style_value(&a.value, scope, s).map(|_| vec![]),
            201 => return glass_group_value(&a.value, scope, s).map(|_| vec![]),
            202 => {
                let Expr::Call(name, args, span) = &a.value else {
                    unreachable!()
                };
                let Some((target, Ty::Action(params))) = scope.lookup(name) else {
                    unreachable!()
                };
                return crate::component::action_call(
                    name,
                    target,
                    params.as_deref(),
                    args,
                    *span,
                    scope,
                    s,
                )
                .map(|_| vec![]);
            }
            n if n >> 31 != 0 => {
                let i = (n & 0x7fff_ffff) as usize;
                let ty = infer(q.items[i], scope, s)?;
                q.reply(i, &ty, s);
                if surface {
                    checked.push(ty)
                }
            }
            _ => {
                let site = (n >> 8) as usize;
                return Err(TypeError {
                    id: ATTR_IDS[(n & 255) as usize],
                    message: String::from_utf8(out).unwrap(),
                    span: if site == 0 {
                        a.span
                    } else {
                        q.items[site - 1].span()
                    },
                });
            }
        }
    }
}
