#[path = "call_input.rs"]
mod call_input;
use crate::rt::{ask, k};

/// Whether this standard function requires a route declaration.
pub fn needs_routes(f: Stdlib) -> bool {
    let (p, s) = call_input::signature(f, 0, false);
    ask(k::ct_routes_needs_routes, &p, f.name(), &s, "", "").0 == 1
}
pub(super) fn require_table(f: Stdlib, shapes: &Shapes, span: Span) -> Result<(), TypeError> {
    let (p, s) = call_input::signature(f, 1, shapes.routes.is_some());
    let (code, message) = ask(k::ct_routes_needs_routes, &p, f.name(), &s, "", "");
    if code == 0 {
        Ok(())
    } else {
        err("type-unknown-function", message, span)
    }
}
fn dispatch(mode: u32, name: &str, args: &[Expr], scope: &Scope, s: &Shapes) -> (u32, String) {
    let first = Stdlib::from_name(name)
        .and_then(|f| f.params().first().copied())
        .unwrap_or_default();
    let mut p = [mode, s.routes.is_some() as u32, args.len() as u32, 0];
    let query = |p: &[u32]| ask(k::ct_routes_dispatch, p, name, first, "", "");
    let r = query(&p);
    if r.0 != 2 {
        return r;
    }
    p[3] = match infer(&args[0], scope, s) {
        Ok(Ty::Record(n)) if n == "Router" => 1,
        Ok(Ty::List(_) | Ty::BoundedList(..)) => 2,
        _ => 3,
    };
    query(&p)
}
pub(super) fn value_call(name: &str, args: &[Expr], scope: &Scope, s: &Shapes) -> bool {
    dispatch(0, name, args, scope, s).0 == 1
}
pub(super) fn not_the_router(
    f: Stdlib,
    args: &[Expr],
    scope: &Scope,
    s: &Shapes,
    span: Span,
) -> Result<(), TypeError> {
    let (code, msg) = dispatch(1, f.name(), args, scope, s);
    if code == 0 {
        Ok(())
    } else {
        err("type-refused-idiom", msg, span)
    }
}
pub(super) fn location(
    f: Stdlib,
    args: &[Expr],
    scope: &Scope,
    s: &Shapes,
) -> Result<(), TypeError> {
    let p = [
        2,
        0,
        args.len() as u32,
        matches!(args.get(1), Some(Expr::Str(..))) as u32,
    ];
    let (code, msg) = ask(k::ct_routes_dispatch, &p, f.name(), "", "", "");
    match code {
        0 => Ok(()),
        1 => err("type-argument", msg, args[1].span()),
        3 => check_route_location(&args[1], scope, s),
        _ => unreachable!(),
    }
}
pub(super) fn check_open_window(
    args: &[Expr],
    scope: &Scope,
    s: &Shapes,
    span: Span,
) -> Result<(), TypeError> {
    let (mut p, keys) = call_input::window(args, s.routes.is_some());
    for _ in 0..=args.len() {
        let (code, msg) = ask(k::ct_routes_window, &p, &keys, "", "", "");
        if code == 1 {
            return err("type-open-window", msg, span);
        }
        let at = (code / 4) as usize;
        let arg = &args[at - 1];
        match code % 4 {
            0 => {
                let value = match arg {
                    Expr::NamedArg(_, v, _) => v.as_ref(),
                    e => e,
                };
                p[3 * at] = match infer(value, scope, s)? {
                    Ty::Bool => 1,
                    Ty::String => 2,
                    _ => 3,
                };
            }
            2 => return err("type-open-window", msg, arg.span()),
            3 => return check_route_location(arg, scope, s),
            _ => unreachable!(),
        }
    }
    unreachable!("openWindow did not return a final decision")
}
