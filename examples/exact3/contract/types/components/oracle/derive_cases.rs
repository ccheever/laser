use super::*;
use crate::{component, ComponentTypes, Sink, Types};
use contract_syntax::{Binding, Component, Param, TypeExpr};
#[cfg(record_vectors)]
pub fn round(c: &Component, i: usize, proceed: bool) {
    record(
        "settle",
        &[
            0,
            c.derives.len() as u32,
            i as u32,
            (i != 0 && proceed) as u32,
        ],
        "",
        "",
        "",
        "",
        proceed as u32,
        &[],
    )
}
#[cfg(record_vectors)]
pub fn error(d: &Binding, message: &str, found: Option<(&str, &str, Span)>) {
    let kind = match found {
        None => 0,
        Some(("none", _, _)) => 1,
        Some(("[]", _, _)) => 2,
        _ => unreachable!(),
    };
    record(
        "derive_error",
        &[kind],
        &d.name,
        "",
        "",
        "",
        if kind == 0 { 2 } else { 3 },
        message.as_bytes(),
    )
}
fn run_case(c: &Component) {
    let t = Types::default();
    #[cfg(not(record_vectors))]
    {
        let mut sink = Sink::default();
        let out = component::check_component(c, &t, None, &mut sink);
        println!("derive {:?} {:?}", out.derives, sink.errors)
    }
    #[cfg(record_vectors)]
    {
        use component::derives::{untyped_literal_in, Dependencies};
        let graph = Dependencies::new(c);
        let x = input::dependencies(c, component::first_free);
        let mut words = vec![];
        for (i, &j) in graph.order.iter().enumerate() {
            words.push(j as u32);
            words.extend(graph.reads[i].iter().map(|&k| k as u32 + 2));
            words.push(graph.cyclic[i] as u32)
        }
        assert!(x.p.len() <= 768 && 10 * c.derives.len() + 4 * x.p[1] as usize <= 768);
        record(
            "dependencies",
            &x.p,
            &x.a,
            "",
            "",
            "",
            0,
            &words
                .into_iter()
                .flat_map(u32::to_le_bytes)
                .collect::<Vec<_>>(),
        );
        let mut ct = ComponentTypes {
            props: vec![Ty::Unknown; c.props.len() + c.injects.len()],
            slots: vec![Ty::Unknown; c.states.len()],
            derives: vec![Ty::Unknown; c.derives.len()],
            ..ComponentTypes::default()
        };
        graph.settle(c, &mut ct, &t);
        let scope = t.component_scope(c, &ct);
        for d in &c.derives {
            let tree = input::Literals::new(&d.expr, &scope, &t.shapes);
            let answer = untyped_literal_in(&d.expr, &scope, &t.shapes);
            let code = answer.map_or(0, |(key, _, span)| {
                let kind = if key == "none" { 1 } else { 2 };
                let pos = tree
                    .spans
                    .iter()
                    .enumerate()
                    .find(|&(i, s)| *s == span && tree.p[i * 4] == kind)
                    .unwrap()
                    .0;
                2 * pos as u32 + kind
            });
            record("literal", &tree.p, "", "", "", "", code, &[]);
        }
        graph.check(c, &mut ct, &t, &mut Sink::default())
    }
}
fn var(key: &str) -> Expr {
    Expr::Ident(key.into(), site(5))
}
fn lit() -> Expr {
    Expr::Bool(true, site(6))
}
fn none(i: u32) -> Expr {
    Expr::None(site(i))
}
fn list(i: u32) -> Expr {
    Expr::List(vec![], site(i))
}
fn bind(name: &str, e: Expr, line: u32) -> Binding {
    Binding {
        name: name.into(),
        expr: e,
        span: site(line),
    }
}
fn param(name: &str) -> Param {
    Param {
        name: name.into(),
        ty: Some(TypeExpr::Named("bool".into(), site(5))),
        span: site(2),
    }
}
pub fn run() {
    let mut c = contract_syntax::parse("component App\n  view\n    text \"x\"\n")
        .unwrap()
        .components
        .remove(0);
    run_case(&c);
    let pair = |a, b| Expr::Ternary(Box::new(lit()), Box::new(a), Box::new(b), site(52));
    for count in [1, 2, 3, 5, 12, 36] {
        for mode in 0..6 {
            c.derives = (0..count)
                .map(|i| {
                    let key = format!("d{i}");
                    let next = format!("d{}", i + 1);
                    let expr = if i + 1 == count {
                        match mode {
                            0 => lit(),
                            1 => var("d0"),
                            2 => var(&key),
                            3 => none(67),
                            4 => var("typo"),
                            _ => var(&format!("d{}", count / 2)),
                        }
                    } else if mode == 4 {
                        pair(var(&next), var("far"))
                    } else {
                        var(&next)
                    };
                    bind(&key, expr, 10 + i)
                })
                .collect();
            run_case(&c)
        }
    }
    for expr in [
        none(1),
        list(2),
        Expr::Some(Box::new(list(3)), site(4)),
        Expr::List(vec![none(5), none(6)], site(7)),
        Expr::List(vec![list(1), list(2)], site(8)),
        pair(none(9), none(10)),
        pair(lit(), list(11)),
        Expr::Ternary(
            Box::new(none(12)),
            Box::new(list(13)),
            Box::new(lit()),
            site(14),
        ),
        Expr::Match {
            subject: Box::new(none(15)),
            var: "v".into(),
            some: Box::new(var("v")),
            none: Box::new(list(16)),
            span: site(17),
        },
        Expr::Match {
            subject: Box::new(lit()),
            var: "v".into(),
            some: Box::new(none(18)),
            none: Box::new(list(19)),
            span: site(20),
        },
        Expr::Arrow {
            params: vec!["v".into()],
            body: Box::new(list(21)),
            span: site(22),
        },
        Expr::Call(
            "map".into(),
            vec![
                Expr::List(vec![lit()], site(23)),
                Expr::Arrow {
                    params: vec!["v".into()],
                    body: Box::new(none(24)),
                    span: site(25),
                },
            ],
            site(26),
        ),
        Expr::Let {
            name: "x".into(),
            value: Box::new(lit()),
            body: Box::new(list(28)),
            span: site(27),
        },
        Expr::Let {
            name: "x".into(),
            value: Box::new(var("missing")),
            body: Box::new(list(30)),
            span: site(29),
        },
        var("s"),
        var("x"),
        var("p"),
        var("q"),
        var("y"),
        var("oops"),
    ] {
        c.props = vec![param("p")];
        c.injects = vec![param("q")];
        c.states = vec![bind("s", none(40), 1)];
        c.derives = vec![
            bind("z", pair(var("x"), var("y")), 2),
            bind("x", expr, 3),
            bind("y", var("x"), 4),
        ];
        run_case(&c)
    }
    c.derives = vec![
        bind("solid", lit(), 3),
        bind(
            "empty",
            Expr::Let {
                name: "v".into(),
                value: Box::new(var("solid")),
                body: Box::new(none(39)),
                span: site(40),
            },
            2,
        ),
    ];
    run_case(&c);
    for name in ["x", "$aα", "", "x\0z"] {
        c.derives = vec![
            bind("y", var(name), 7),
            bind(name, lit(), 8),
            bind(name, none(46), 9),
        ];
        run_case(&c)
    }
}
