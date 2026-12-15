use crate::{ev, Scope, Shapes, Ty, TypeError};
use contract_syntax::{Expr, Span};
pub(crate) fn send(
    name: &str,
    args: &[Expr],
    scope: &Scope,
    s: &Shapes,
    result: &Ty,
    span: Span,
) -> Result<(), TypeError> {
    ev::command(5, name, args, scope, s, result, span)
}
/// Optional update argument type selected by K.
pub fn option_type(name: &str, index: usize) -> Option<Ty> {
    match ev::ask(
        ev::k::ct_ev_command,
        &[7, index.try_into().unwrap_or(u32::MAX), 0, 0],
        name,
        "",
        "",
        "",
    )
    .0
    {
        0 => None,
        3 => Some(Ty::Option(Box::new(Ty::Number))),
        4 => Some(Ty::Option(Box::new(Ty::String))),
        _ => unreachable!(),
    }
}
