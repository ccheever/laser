use super::*;
use crate::calls::*;
use contract_syntax::{Action, Param, UnOp};
use input::Tape;
pub fn run() {
    let mut c = Component::default();
    for names in [
        vec![],
        vec!["@capture:"],
        vec!["@capture:1", "@capture:2", "name", "@capture:3"],
        vec!["@capture"],
        vec!["@Capture:"],
        vec!["b", "@capture:a"],
    ] {
        let a = Action {
            name: "a".into(),
            params: names
                .into_iter()
                .map(|key| Param {
                    name: key.into(),
                    ty: None,
                    span: site(1),
                })
                .collect(),
            requires: vec![],
            span: site(1),
            body: vec![],
        };
        let x = Tape::captures(std::slice::from_ref(&a), 0);
        record(
            "captures",
            &x.p,
            &x.a,
            "",
            "",
            "",
            capture_count(&a) as u32,
            &[],
        );
        c.actions.push(a);
        let x = Tape::captures(&c.actions, 1);
        let v = captures(&c);
        let bytes = v
            .iter()
            .flat_map(|a| a.iter())
            .flat_map(|&i| (i as u32).to_le_bytes())
            .collect::<Vec<_>>();
        record(
            "captures",
            &x.p,
            &x.a,
            "",
            "",
            "",
            v.is_some() as u32,
            &bytes,
        );
        let mut sc = Scope::default();
        sc.action_captures = v;
        for r in [
            Ref::Action(0),
            Ref::Action(1),
            Ref::Action(2),
            Ref::Action(7),
            Ref::Prop(1),
        ] {
            record(
                "captures",
                &input::capture_target(r, &sc),
                "",
                "",
                "",
                "",
                sc.action_captures(r) as u32,
                &[],
            )
        }
    }
    for a in types() {
        for b in types() {
            let opt = |t| Ty::Option(Box::new(t));
            let list = |t| Ty::List(Box::new(t));
            let bounded = |t| Ty::BoundedList(Box::new(t), 4);
            for (x, y) in [
                (a.clone(), b.clone()),
                (opt(list(a.clone())), opt(bounded(b.clone()))),
                (bounded(a.clone()), bounded(b.clone())),
                (list(a.clone()), opt(b.clone())),
                (opt(a.clone()), list(b.clone())),
                (a.clone(), opt(b.clone())),
                (opt(a.clone()), b),
            ] {
                for (x, y) in [(&x, &y), (&y, &x)] {
                    record(
                        "conflict",
                        &input::conflict(x, y),
                        "",
                        "",
                        "",
                        "",
                        probe_conflict(x, y) as u32,
                        &[],
                    )
                }
            }
        }
    }
    for key in [
        "",
        "exact",
        "exact-time",
        "exact-token-t",
        "exact-t",
        "xexact",
        "exact-token-α",
    ] {
        let mut sc = Scope::default();
        sc.push(vec![(key.into(), Ref::Slot(0), Ty::Number)]);
        for n in [
            "exact",
            "exact-",
            "exact-t",
            "exact-time",
            "exact-token-α-t",
            "exact-token-time",
            "Exact-A",
            "exact-A",
            "exact-token-t",
        ] {
            for (op, e, minus) in [
                (
                    UnOp::Neg,
                    Expr::Ident(n.into(), site(2)),
                    Span::at(2, 0, 1, 12),
                ),
                (UnOp::Neg, Expr::Ident(n.into(), site(2)), site(1)),
                (UnOp::Not, Expr::Ident(n.into(), site(2)), site(1)),
                (UnOp::Neg, Expr::Str(n.into(), site(2)), site(1)),
            ] {
                let x = Tape::token(op == UnOp::Neg, &e, minus, &sc);
                let err = unquoted_token(op, &e, &sc, minus);
                let (code, msg) = err.as_ref().map_or((0, ""), |e| {
                    assert_eq!(e.id, "type-unknown-name");
                    let code = if e.span == site(2) {
                        1
                    } else {
                        assert_eq!(
                            e.span,
                            Span::at(minus.line, minus.col, site(2).end_col, minus.source_id)
                        );
                        2
                    };
                    (code, e.message.as_str())
                });
                record(
                    "token",
                    &x.p,
                    if matches!(e, Expr::Ident(..)) { n } else { "" },
                    &x.a,
                    "",
                    "",
                    code,
                    msg.as_bytes(),
                )
            }
        }
    }
    more();
    unknown()
}
fn unknown() {
    let mut s = Shapes::default();
    let mut names = vec![
        "now",
        "sort",
        "findIndex",
        "reduce",
        "Number",
        "empty",
        "exactTime",
        "exactViewport",
        "exactPage",
        "exactDelivery",
        "exactSurface",
        "exactCanvasPerformance",
        "exactTransport",
        "exactMIDI",
        "exactActivities",
        "flor",
        "lengthx",
        "isEmpt",
        "foo",
        "paht",
        "pus",
        "pendnig",
        "not-a-name",
        "zz",
        "αa",
        "foα",
        "fooα",
    ];
    let long = "x".repeat(64);
    let longer = "x".repeat(65);
    names.extend([long.as_str(), longer.as_str()]);
    for i in 0..8 {
        let mut sc = Scope::default();
        match i {
            1 => {
                s.fns.insert("fob".into(), (vec![], Ty::Unit));
                s.fns.insert("x".repeat(63), (vec![], Ty::Unit));
            }
            2 => sc.push(vec![("foa#3".into(), Ref::Action(0), Ty::Action(None))]),
            3 => sc.push(vec![("foa".into(), Ref::Prop(0), Ty::Action(None))]),
            4 => sc.push(vec![
                ("foa".into(), Ref::Slot(1), Ty::Action(None)),
                ("fob".into(), Ref::Action(0), Ty::Action(None)),
            ]),
            5 => sc.push(vec![("foa".into(), Ref::Prop(0), Ty::Number)]),
            6 => {
                s.fns.insert("foa".into(), (vec![], Ty::Bool));
                s.fns.insert("length".into(), (vec![], Ty::Number));
            }
            7 => {
                s.routes = Some(crate::routes::table(&contract_syntax::RoutesDecl {
                    slot: "nav".into(),
                    fields: vec![],
                    rows: vec![],
                    redirects: vec![],
                    span: site(1),
                }))
            }
            _ => {}
        }
        let x = Tape::unknown(&sc, &s);
        for &name in &names {
            let e = unknown_function(name, &sc, &s, site(1));
            assert_eq!(e.span, site(1));
            let k = match e.id {
                "type-now-renamed" => 1,
                "type-refused-idiom" => 2,
                "type-unknown-function" => 3,
                _ => panic!(),
            };
            record("unknown", &x.p, name, &x.a, "", "", k, e.message.as_bytes())
        }
    }
}

fn more() {
    let mut s = Shapes::default();
    let sc = Scope::default();
    s.routes = Some(crate::routes::table(&contract_syntax::RoutesDecl {
        slot: "nav".into(),
        fields: vec![],
        rows: vec![],
        redirects: vec![],
        span: site(1),
    }));
    for name in ["foo", "foa", "fob", "foc", "pahtX", "exact", "zxy"] {
        s.fns.insert(name.into(), (vec![], Ty::Unit));
    }
    let x = Tape::unknown(&sc, &s);
    for name in ["fo", "foo", "paht", "zx"] {
        let e = unknown_function(name, &sc, &s, site(1));
        assert_eq!(e.id, "type-unknown-function");
        record("unknown", &x.p, name, &x.a, "", "", 3, e.message.as_bytes());
    }
}
