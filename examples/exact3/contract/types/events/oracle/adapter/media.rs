use crate::{ev, Scope, Shapes, Ty, TypeError};
use contract_syntax::{Expr, Span};
pub(super) fn command_args(
    name: &str,
    args: &[Expr],
    scope: &Scope,
    s: &Shapes,
    span: Span,
) -> Result<(), TypeError> {
    ev::command(4, name, args, scope, s, &Ty::Unknown, span)
}
