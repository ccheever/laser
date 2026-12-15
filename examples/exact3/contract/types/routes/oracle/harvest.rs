use crate::{Shapes, Ty};
use contract_syntax::{Expr, Span};
use std::fmt::Write;

fn hex(s: &[u8]) -> String {
    let mut text = String::new();
    for x in s {
        write!(text, "{x:02x}").unwrap();
    }
    text
}
fn record(op: &str, p: &[u32], a: &str, b: &str, c: &str, d: &str, code: u32, output: &[u8]) {
    let words = p.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
    println!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}!",
        op,
        hex(&words),
        hex(a.as_bytes()),
        hex(b.as_bytes()),
        hex(c.as_bytes()),
        hex(d.as_bytes()),
        code,
        hex(output)
    )
}
#[path = "pages_input.rs"]
mod input;
use crate::{routes, ComponentTypes, Ref, Scope};
use contract_syntax::{Attr, RouteDecl};

fn row(pattern: &str) -> RouteDecl {
    RouteDecl {
        name: "post".into(),
        pattern: pattern.into(),
        parent: None,
        tab: false,
        notfound: false,
        split: false,
        presentation: None,
        component: None,
        path_params: vec![],
        query_params: vec![],
        guard: None,
        fields: vec![],
        span: Span::point(2, 1),
    }
}
fn pages() {
    let at = Span::point(8, 2);
    let mut shapes = Shapes::default();
    shapes.map.insert("Shape".into(), vec![]);
    shapes.tagged_enums.insert("Choice".into(), vec![]);
    shapes.static_data.insert(
        "data".into(),
        (Ty::List(Box::new(Ty::String)), std::sync::Arc::from([])),
    );
    for (name, ty) in [
        ("list", Ty::List(Box::new(Ty::String))),
        (
            "bounded",
            Ty::BoundedList(Box::new(Ty::Enum(vec!["red".into()])), 1),
        ),
        ("bad", Ty::BoundedList(Box::new(Ty::Number), 3)),
        ("number", Ty::Number),
    ] {
        shapes.fns.insert(name.into(), (vec![], ty));
    }
    let mut scope = Scope::default();
    scope.push(vec![
        ("live".into(), Ref::Slot(0), Ty::String),
        ("state".into(), Ref::Slot(1), Ty::Number),
    ]);
    let call = |name: &str| Expr::Call(name.into(), vec![], at);
    let id = |n: &str| Expr::Ident(n.into(), at);
    let num = Expr::Number(1., at);
    let lit = Expr::Str("text".into(), at);
    let boolean = Expr::Bool(false, at);
    let mut cases = vec![
        num.clone(),
        lit.clone(),
        boolean.clone(),
        id("live"),
        id("lost"),
        id("data"),
        Expr::List(vec![], at),
        Expr::List(vec![lit.clone()], at),
        Expr::List(vec![num.clone()], at),
        Expr::List(vec![id("lost"), id("live"), id("state")], at),
        Expr::Call(
            "source".into(),
            vec![num.clone(), lit.clone(), boolean.clone()],
            at,
        ),
        Expr::Call(
            "source".into(),
            vec![num.clone(), id("lost"), id("state")],
            at,
        ),
        Expr::Call("source".into(), vec![call("x")], at),
    ];
    for name in [
        "list",
        "bounded",
        "bad",
        "number",
        "source",
        "exactAccount",
        "exactSignOut",
        "Shape",
        "Choice",
        "data",
        "path",
        "t",
        "formatId",
        "",
    ] {
        cases.push(call(name));
    }
    let classify = |e: &Expr| {
        let (mask, name) = input::callee(e, &shapes);
        record(
            "is_external_pages_call",
            &[mask],
            name,
            "",
            "",
            "",
            routes::is_external_pages_call(e, &shapes) as u32,
            b"",
        );
    };
    for name in contract_syntax::scope::STATUS_CALLS {
        classify(&call(name));
    }
    for f in exact_plan::Stdlib::ALL {
        classify(&call(f.name()));
    }
    for expr in cases {
        classify(&expr);
        let external = routes::is_external_pages_call(&expr, &shapes);
        let field = Attr {
            name: "pages".into(),
            value: expr.clone(),
            span: Span::point(7, 5),
            written: true,
        };
        for pattern in ["/", "/:id", "text:foo/:p/a", "/:/:q", "/:a/:b/:c"] {
            let r = row(pattern);
            let mut ct = ComponentTypes::default();
            let ans = routes::pages_source(&r, &field, &mut ct, &scope, &shapes);
            let mut p = if external {
                input::arguments(&expr)
            } else {
                vec![0, 0]
            };
            let mut pool = String::new();
            let mut display = String::new();
            let mut out = Vec::new();
            let code = match ans {
                Err(e) if e.span == field.span && e.id == "type-route-pages" => {
                    out = e.message.into_bytes();
                    1
                }
                _ if external => {
                    let Expr::Call(n, args, _) = &expr else {
                        unreachable!()
                    };
                    match ans {
                        Err(e) if e.id == "type-route-pages" => {
                            out = e.message.into_bytes();
                            16 + args
                                .iter()
                                .position(|a| {
                                    !matches!(a, Expr::Str(..) | Expr::Bool(..) | Expr::Number(..))
                                })
                                .unwrap() as u32
                        }
                        Err(e) => {
                            assert!(e.id.starts_with("type-account"));
                            continue;
                        }
                        Ok(()) => {
                            let (params, ty) = &ct.sources[n];
                            assert_eq!(*ty, Ty::List(Box::new(Ty::String)));
                            out = params
                                .iter()
                                .map(|t| match t {
                                    Ty::Number => 1,
                                    Ty::String => 2,
                                    Ty::Bool => 3,
                                    _ => unreachable!(),
                                })
                                .collect();
                            2
                        }
                    }
                }
                answer => {
                    match crate::infer(&expr, &Scope::default(), &shapes) {
                        Ok(ty) => {
                            p = input::result(&ty);
                            display = ty.to_string();
                        }
                        Err(e) if e.id == "type-unknown-name" => {
                            (p, pool) = input::lexical(&expr, &scope);
                        }
                        Err(_) => {
                            p = vec![0, 4];
                        }
                    }
                    match answer {
                        Ok(()) => 0,
                        Err(e) if e.id == "type-route-pages-impure" => {
                            out = e.message.into_bytes();
                            4
                        }
                        Err(e) if e.id == "type-route-pages" => {
                            out = e.message.into_bytes();
                            5
                        }
                        Err(_) => 3,
                    }
                }
            };
            record("pages", &p, pattern, &r.name, &display, &pool, code, &out);
        }
    }
}
pub fn run() {
    pages();
    table_cases();
    guards();
    call_cases();
    query_cases();
    path_cases();
    location_cases();
    decl_cases();
}
include!("table_cases.rs");
include!("guard_cases.rs");
include!("call_cases.rs");
include!("query_cases.rs");
include!("path_cases.rs");
include!("location_cases.rs");
include!("decl_cases.rs");
