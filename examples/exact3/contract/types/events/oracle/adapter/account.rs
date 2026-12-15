use crate::{
    err,
    ev::{ask, k, resource_input as input},
    Shapes, Ty, TypeError,
};
use contract_syntax::{File, ResourceDecl, Span};
pub(crate) fn partition(file: &File) -> Result<(), TypeError> {
    let (p, pool) = input::partition(file);
    let (code, msg) = ask(k::ct_ev_account, &p, "", &pool, "", "");
    if code == 0 {
        return Ok(());
    }
    err(
        "type-account-partition",
        msg,
        file.collections()[(code >> 4) as usize - 1]
            .partition
            .unwrap()
            .span,
    )
}
fn run(name: &str, p: &[u32], pool: &str, span: Span) -> Result<(), TypeError> {
    let (code, msg) = ask(k::ct_ev_account, p, name, pool, "", "");
    let id = match code {
        0 => return Ok(()),
        2 => "type-account-resource",
        3 => "type-account-send",
        4 => "type-account-keep",
        5 => "type-account-shape",
        _ => unreachable!(),
    };
    err(id, msg, span)
}
pub(crate) fn other(name: &str, span: Span) -> Result<(), TypeError> {
    run(name, &[1, 0], "", span)
}
pub(crate) fn resource(r: &ResourceDecl, t: &Ty, s: &Shapes) -> Result<(), TypeError> {
    let (p, pool) = input::fields(Some(r), t, s);
    run(&r.source, &p, &pool, r.span)
}
pub(crate) fn fields(name: &str, t: &Ty, s: &Shapes, span: Span) -> Result<(), TypeError> {
    let (p, pool) = input::fields(None, t, s);
    run(name, &p, &pool, span)
}
