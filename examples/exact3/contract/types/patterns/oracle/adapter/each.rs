use crate::{
    infer,
    pa::{k, text},
    pa_input::{each, tag},
    Ref, Scope, Shapes, Ty, TypeError,
};
use contract_syntax::{ResourceDecl, Span};
fn check(p: &[u32], name: &str, item: &str, t: &Ty, span: Span) -> Result<u32, TypeError> {
    let (op, message) = text(k::ct_patterns_each, p, name, item, &t.to_string(), "");
    let id = match op {
        6 => "type-resource-for-list",
        7 => "type-cannot-infer",
        9 | 10 => "type-resource-for-key",
        11 => "type-when-not-bool",
        _ => return Ok(op),
    };
    Err(TypeError { id, message, span })
}
pub(crate) fn args_scope(
    r: &ResourceDecl,
    sc: &Scope,
    sh: &Shapes,
) -> (Option<Scope>, Vec<TypeError>) {
    let mut errors = Vec::new();
    match text(
        k::ct_patterns_each,
        &each(2, r, &Ty::Unknown),
        "",
        "",
        "",
        "",
    )
    .0
    {
        0 => return (None, errors),
        4 => {
            let pages = r.pages.as_ref().unwrap();
            let token = sh.page_cursor(pages).unwrap_or_else(|e| {
                errors.push(e);
                Ty::Unknown
            });
            return (Some(sc.page_args(pages, &token)), errors);
        }
        5 => {}
        _ => unreachable!(),
    }
    let decl = r.each.as_ref().unwrap();
    let item = infer(&decl.list, sc, sh)
        .and_then(|t| {
            let code = check(
                &[3, tag(&t), t.is_complete() as u32],
                &r.name,
                &decl.item,
                &t,
                decl.list.span(),
            )?;
            match (code, t) {
                (8, Ty::List(v) | Ty::BoundedList(v, _)) => Ok(*v),
                _ => unreachable!(),
            }
        })
        .unwrap_or_else(|e| {
            errors.push(e);
            Ty::Unknown
        });
    let mut scope = sc.clone();
    scope.push(vec![(decl.item.clone(), Ref::Param(0), item.clone())]);
    let (key, span) = match &decl.key {
        Some(e) => (infer(e, &scope, sh), e.span()),
        None => (Ok(item), decl.span),
    };
    if let Err(e) = key.and_then(|t| {
        check(
            &[4, tag(&t), decl.key.is_some() as u32],
            &r.name,
            &decl.item,
            &t,
            span,
        )
    }) {
        errors.push(e)
    }
    (Some(scope), errors)
}
pub(super) fn visible(r: &ResourceDecl, reply: Ty) -> Ty {
    match text(k::ct_patterns_each, &each(0, r, &reply), "", "", "", "").0 {
        0 => reply,
        1 => Ty::BoundedList(Box::new(reply), r.pages.as_ref().unwrap().max_pages),
        2 => Ty::List(Box::new(reply)),
        _ => unreachable!(),
    }
}
pub(crate) fn answer(r: &ResourceDecl, read: &Ty) -> Ty {
    match (
        text(k::ct_patterns_each, &each(1, r, read), "", "", "", "").0,
        read,
    ) {
        (0, t) => t.clone(),
        (3, Ty::List(v) | Ty::BoundedList(v, _)) => v.as_ref().clone(),
        _ => unreachable!(),
    }
}
pub(crate) fn gate(r: &ResourceDecl, sc: &Scope, sh: &Shapes) -> Result<(), TypeError> {
    if let Some(e) = &r.gate {
        let t = infer(e, sc, sh)?;
        check(&[5, tag(&t)], &r.name, "", &t, e.span())?;
    }
    Ok(())
}
