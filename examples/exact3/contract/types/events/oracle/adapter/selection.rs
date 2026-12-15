use crate::{ev, Scope, Shapes, Ty, TypeError};
use contract_syntax::{Expr, Span};
pub(super) fn declare(s: &mut Shapes) {
    ev::declare(2, s)
}
pub(super) fn declare_host_shapes(s: &mut Shapes) {
    ev::declare(3, s)
}
pub(super) fn range_text_args(
    args: &[Expr],
    scope: &Scope,
    s: &Shapes,
    span: Span,
) -> Result<(), TypeError> {
    ev::command(0, "", args, scope, s, &Ty::Unknown, span)
}
pub(super) fn selection_range_args(
    args: &[Expr],
    scope: &Scope,
    s: &Shapes,
    span: Span,
) -> Result<(), TypeError> {
    ev::command(1, "", args, scope, s, &Ty::Unknown, span)
}
pub(super) fn popover_args(
    name: &str,
    args: &[Expr],
    scope: &Scope,
    s: &Shapes,
    span: Span,
) -> Result<(), TypeError> {
    ev::command(2, name, args, scope, s, &Ty::Unknown, span)
}
/// Optional host record for this event.
pub fn event_record(attr: &str) -> Option<&'static str> {
    let idx = ev::ask(ev::k::ct_ev_record, &[], attr, "", "", "").0;
    if idx == 0 {
        None
    } else {
        Some(ev::TERMS[idx as usize])
    }
}
