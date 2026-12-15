use crate::{
    err,
    ev::{ask, k},
    Scope, Shapes, TypeError,
};
use contract_syntax::{Expr, Span};
use exact_plan::Stdlib;
pub(super) fn declare(shapes: &mut Shapes) {
    crate::ev::declare(1, shapes)
}
pub(super) fn check_call(
    f: Stdlib,
    args: &[Expr],
    scope: &Scope,
    span: Span,
) -> Result<(), TypeError> {
    let (form, text) = match args.first() {
        None => (0, ""),
        Some(Expr::Str(s, _)) => (1, s.as_str()),
        _ => (2, ""),
    };
    let (code, message) = ask(
        k::ct_ev_geometry,
        &[scope.in_action() as u32, form],
        f.name(),
        text,
        "",
        "",
    );
    match code {
        0 => Ok(()),
        1 => err("type-geometry-outside-action", message, span),
        2 => err("type-measure-literal-id", message, args[0].span()),
        3 => err("type-data-selector", message, args[0].span()),
        _ => unreachable!(),
    }
}
