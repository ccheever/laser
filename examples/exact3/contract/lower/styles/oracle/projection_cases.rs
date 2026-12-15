use super::*;
use contract_syntax::state::state_of;
use std::cell::RefCell;
use tags::AttrTarget;

mod data {
    use crate::values::four_sided;
    include!("projection_input.rs");
}
include!("class_longhands.rs");

// The callbacks are independent producers. Record the operation and
// index even if it fails or the caller later discards the expansion.
thread_local! {
    static TRACE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}
fn component(op: u8, e: &Expr, i: usize) -> Result<Expr, ()> {
    let bad = matches!(e, Expr::Ident(..)) && i == 1;
    TRACE.with(|r| {
        r.borrow_mut()
            .extend([op, i as u8, if bad { 3 } else { 2 }])
    });
    if bad {
        Err(())
    } else {
        Ok(Expr::Number(i as f64, Span::point(902, 12)))
    }
}
pub(super) fn flex(e: &Expr, i: usize) -> Result<Expr, ()> {
    component(3, e, i)
}
pub(super) fn shorthand(e: &Expr, _: &str, i: usize) -> Result<Expr, ()> {
    component(2, e, i)
}
pub(super) fn sides(name: &str, e: &Expr) -> Result<Option<Vec<Expr>>, ()> {
    let result = super::side_cases::sides(name, e).map_err(|_| ());
    let (n, reply) = match &result {
        Ok(Some(v)) => (v.len() as u8, 2),
        Ok(None) => (0, 1),
        Err(()) => (0, 3),
    };
    TRACE.with(|r| r.borrow_mut().extend([1, n, reply]));
    result
}

fn check(name: &str, value: Expr) {
    let span = Span::point(44, 71);
    let a = Attr {
        name: name.to_string(),
        value,
        span,
        written: false,
    };
    let (kind, four, kinds) = data::inputs(&a);
    let rows = crate::anatomy::rows_of(&a);
    let mut input = vec![kind as u8, four as u8, rows.len() as u8, kinds.len() as u8];
    input.extend(rows.iter().map(|id| *id as u8));
    input.extend(kinds);
    let result = longhands(&a);
    let trace = TRACE.with(|r| r.take());
    let from_service = trace.last() == Some(&2);
    input.extend(trace);
    let mut out = vec![];
    let mut op = 0;
    if let Some(expanded) = result {
        op = if from_service { 5 } else { 4 };
        for (i, item) in expanded.iter().enumerate() {
            assert_eq!(item.span, span);
            assert!(!item.written);
            if !from_service {
                assert_eq!(item.value, a.value);
            } else if kind == 4 || kind == 5 {
                assert_eq!(item.value, Expr::Number(i as f64, Span::point(902, 12)));
            }
            out.push(item.name.len() as u8);
            out.extend(item.name.as_bytes());
        }
    }
    emit("class_project", name, &input, op, &out);
}

pub fn run() {
    let span = Span::point(114, 3);
    let lit = |s: &str| Expr::Str(s.into(), span);
    let id = || Expr::Ident("v".into(), span);
    let tern = |a, b| Expr::Ternary(Box::new(id()), Box::new(a), Box::new(b), span);
    for &(name, _, _) in contract_lower::style_names::STYLE_NAMES {
        check(name, lit("4px"));
        check(&format!(":hover {name}"), Expr::Number(12., span));
    }
    for name in [
        "margin",
        "margin-inline",
        "border-radius",
        "padding",
        "gap",
        "overflow",
        "font",
        "border",
        "columns",
        "text-decoration",
        "outline",
        "flex",
        "color",
        "id",
        "resize",
        "list-style",
        "listStyle",
        "unknown",
    ] {
        for prefix in ["", ":active ", ":hover ", ":invalid "] {
            for e in [
                lit("none"),
                lit("1px"),
                lit("1px 2px"),
                lit("1 2 3 4 5"),
                id(),
                Expr::None(span),
                Expr::Bool(false, span),
                tern(id(), lit("none")),
                tern(lit("1px"), tern(Expr::Number(1., span), Expr::None(span))),
            ] {
                check(&format!("{prefix}{name}"), e);
            }
        }
    }
}
