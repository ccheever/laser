use crate::{ev, Scope, Shapes, Ty, TypeError};
use contract_syntax::{Expr, Span};
pub(super) fn command_args(
    name: &str,
    args: &[Expr],
    scope: &Scope,
    s: &Shapes,
    span: Span,
) -> Result<(), TypeError> {
    ev::command(3, name, args, scope, s, &Ty::Unknown, span)
}
pub(super) fn is(name: &str) -> bool {
    ev::ask(ev::k::ct_ev_command, &[6, 0, 0, 0], name, "", "", "").0 == 1
}
