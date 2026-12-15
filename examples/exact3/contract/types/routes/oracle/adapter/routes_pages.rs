use crate::{
    infer, record_source,
    rt::{ask, k},
    ComponentTypes, Scope, Shapes, Ty, TypeError,
};
use contract_syntax::{Attr, Expr, RouteDecl};
#[path = "pages_input.rs"]
mod input;

/// Whether a pages expression refers to an external source.
pub fn is_external_pages_call(e: &Expr, s: &Shapes) -> bool {
    let (mask, name) = input::callee(e, s);
    match ask(
        k::ct_routes_is_external_pages_call,
        &[mask],
        name,
        "",
        "",
        "",
    )
    .0
    {
        0 => false,
        1 => true,
        _ => unreachable!(),
    }
}
pub(crate) fn pages_source(
    row: &RouteDecl,
    field: &Attr,
    ct: &mut ComponentTypes,
    root_scope: &Scope,
    s: &Shapes,
) -> Result<(), TypeError> {
    let e = &field.value;
    let mut p = if is_external_pages_call(e, s) {
        input::arguments(e)
    } else {
        vec![0, 0]
    };
    let mut pool = String::new();
    let mut display = String::new();
    let mut error = None;
    for _ in 0..2 {
        let (code, message) = ask(
            k::ct_routes_pages,
            &p,
            &row.pattern,
            &row.name,
            &display,
            &pool,
        );
        let span = match code {
            0 => return Ok(()),
            1 => field.span,
            2 => {
                let Expr::Call(name, _, _) = e else {
                    unreachable!()
                };
                let params = message
                    .bytes()
                    .map(|b| match b {
                        1 => Ty::Number,
                        2 => Ty::String,
                        3 => Ty::Bool,
                        _ => unreachable!(),
                    })
                    .collect();
                crate::account::other(name, field.span)?;
                return record_source(ct, name, params, Ty::List(Box::new(Ty::String)), field.span);
            }
            3 => return Err(error.unwrap()),
            4 => {
                return Err(TypeError {
                    id: "type-route-pages-impure",
                    message,
                    span: error.unwrap().span,
                })
            }
            5 => e.span(),
            6 => {
                match infer(e, &Scope::default(), s) {
                    Ok(t) => {
                        p = input::result(&t);
                        display = t.to_string();
                    }
                    Err(err) => {
                        if err.id == "type-unknown-name" {
                            (p, pool) = input::lexical(e, root_scope)
                        } else {
                            p = vec![0, 4]
                        }
                        error = Some(err);
                    }
                }
                continue;
            }
            16.. => {
                let Expr::Call(_, args, _) = e else {
                    unreachable!()
                };
                args[(code - 16) as usize].span()
            }
            _ => unreachable!(),
        };
        return Err(TypeError {
            id: "type-route-pages",
            message,
            span,
        });
    }
    unreachable!("missing final pages reply")
}
