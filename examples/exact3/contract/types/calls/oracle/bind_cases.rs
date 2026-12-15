use super::*;
use crate::{actions::Names, calls::*, ComponentTypes};
use contract_syntax::{Action, Stmt};
use input::Tape;
fn id(name: &str, i: u32) -> Expr {
    Expr::Ident(name.into(), site(i))
}
fn call(name: &str, i: u32) -> Expr {
    Expr::Call(name.into(), vec![], site(i))
}
fn value_cases() {
    let mut sc = Scope::default();
    let mut s = Shapes::default();
    sc.push(vec![
        ("a".into(), Ref::Action(0), Ty::Action(None)),
        ("p".into(), Ref::Prop(1), Ty::Action(None)),
        ("n".into(), Ref::Slot(1), Ty::Action(None)),
        ("v".into(), Ref::Prop(2), Ty::Number),
        (
            "items".into(),
            Ref::Slot(2),
            Ty::List(Box::new(Ty::Action(None))),
        ),
        ("fn".into(), Ref::Action(1), Ty::Action(None)),
    ]);
    s.fns.insert("fn".into(), (vec![], Ty::Number));
    for t in types() {
        for t in [
            t.clone(),
            Ty::Option(Box::new(Ty::List(Box::new(Ty::BoundedList(
                Box::new(t),
                3,
            ))))),
        ] {
            let mut p = vec![4];
            input::spine(&t, &mut p);
            record("value", &p, "", "", "", "", probe_contains(&t) as u32, &[])
        }
    }
    for name in ["a", "p", "n", "v", "fn", "items", "no"] {
        for e in [
            call(name, 3),
            id(name, 3),
            Expr::List(vec![call(name, 4)], site(3)),
        ] {
            for a in [
                vec![e.clone()],
                vec![Expr::Number(1., site(1)), e.clone()],
                vec![id("bad", 1), e.clone()],
            ] {
                let refs = a.iter().collect::<Vec<_>>();
                let mut x = Tape::values(0, "", &refs, &sc, &s);
                for (i, e) in a.iter().enumerate() {
                    x.inferred(i, &crate::infer(e, &sc, &s).unwrap_or(Ty::Unknown))
                }
                let err = probe_args("action", &a, &sc, &s).err();
                let (code, msg) = err.as_ref().map_or((0, ""), |e| {
                    assert_eq!(e.id, "type-call-action-arg");
                    (
                        1 + a.iter().position(|arg| arg.span() == e.span).unwrap() as u32,
                        e.message.as_str(),
                    )
                });
                record("value", &x.p, "action", &x.a, "", "", code, msg.as_bytes());
            }
            let mut stmts = vec![
                Stmt::Let {
                    name: "y".into(),
                    expr: e.clone(),
                    span: site(1),
                },
                Stmt::Assign {
                    target: "y".into(),
                    expr: e.clone(),
                    span: site(1),
                },
                Stmt::If {
                    cond: e.clone(),
                    then: vec![],
                    otherwise: vec![],
                    span: site(1),
                },
                Stmt::Send {
                    target: "send".into(),
                    source: "source".into(),
                    args: vec![e.clone()],
                    span: site(1),
                },
                Stmt::Call {
                    action: "f".into(),
                    args: vec![e.clone()],
                    authored: 1,
                    curried: 0,
                    body: vec![],
                    binding: None,
                    span: site(1),
                },
            ];
            for cmd in ["a", "p", "v", "n", "other"] {
                stmts.push(Stmt::Command {
                    name: cmd.into(),
                    args: vec![id("v", 2), e.clone(), call("a", 7)],
                    span: site(1),
                })
            }
            for stmt in stmts {
                let (x, items) = Tape::statement(&stmt, &sc, &s);
                let err = called_for_value(&stmt, &sc, &s);
                let (code, msg) = err.as_ref().map_or((0, ""), |e| {
                    assert_eq!(e.id, "type-call-value");
                    (
                        1 + items.iter().position(|x| x.span() == e.span).unwrap() as u32,
                        e.message.as_str(),
                    )
                });
                record("value", &x.p, "", &x.a, "", "", code, msg.as_bytes())
            }
        }
    }
}
fn reply(name: &str, mut rows: [u32; 13], r: Result<(), TypeError>) {
    #[cfg(not(record_vectors))]
    {
        println!("bind {name} {rows:?} {r:?}");
        return;
    }
    #[cfg(record_vectors)]
    {
        rows[12] = 7;
        let (code, msg) = match &r {
            Ok(()) => (0, ""),
            Err(e) => match e.id {
                "syntax-call-target" => (1, e.message.as_str()),
                "type-call-arity" => (2, e.message.as_str()),
                _ => return,
            },
        };
        record("bind", &rows, name, "", "", "", code, msg.as_bytes())
    }
}
fn plan_cases() {
    let sh = Shapes::default();
    let mut sc = Scope::default();
    let mut c = Component::default();
    c.actions = vec![Action {
        name: "apply#1".into(),
        params: vec![],
        requires: vec![],
        body: vec![],
        span: site(1),
    }];
    let names = Names::new(&c);
    let mut ct = ComponentTypes::default();
    for argc in 0..4 {
        let args = (0..argc)
            .map(|i| Expr::Number(2., site(i + 1)))
            .collect::<Vec<_>>();
        for param in [
            None,
            Some(vec![]),
            Some(vec![Ty::Number]),
            Some(vec![Ty::Number; 3]),
        ] {
            let p = param.as_deref();
            reply(
                "prop#1",
                input::prop_rows(p, args.len()),
                prop_args("prop#1", p, &args, &sc, &sh, site(11)),
            )
        }
        for n in [0, 1, 3] {
            ct.actions = vec![vec![Ty::Number; n]];
            for cap in [0, 1, 4] {
                sc.action_captures = Some(vec![cap].into());
                for (action, lifted, binding, curried) in [
                    ("apply#1", false, None, 0),
                    ("apply#1", true, None, 1),
                    ("apply#1", false, Some(site(77)), 1),
                    ("apply#1", true, Some(site(7)), 2),
                    ("apply#1", false, None, 2),
                    ("unknown#5", false, None, 0),
                    ("unknown#5", true, None, 0),
                    ("@call:x", false, None, 0),
                ] {
                    let authored = args.len().saturating_sub(curried + cap);
                    let stmt = Stmt::Call {
                        action: action.into(),
                        args: args.clone(),
                        authored,
                        curried,
                        body: vec![],
                        binding,
                        span: site(11),
                    };
                    let r = check(&stmt, lifted, &names, &ct, &sc, &sh, &Bindings::default());
                    let ci = names.actions.get(action).copied();
                    let p = input::binding_rows(&stmt, lifted, ci, cap, n, 0);
                    reply(action, p, r)
                }
            }
        }
    }
    ct.actions = vec![vec![Ty::Number]];
    sc.action_captures = None;
    for at in [site(3), site(4), Span::at(3, 1, 3, 22)] {
        for component in [Ty::Number, Ty::Bool] {
            for e in [Expr::Str("x".into(), at), Expr::Ident("missing".into(), at)] {
                let stmt = Stmt::Call {
                    action: "apply#1".into(),
                    args: vec![e.clone()],
                    authored: 1,
                    curried: 0,
                    body: vec![],
                    binding: None,
                    span: site(3),
                };
                let view = [Some(std::slice::from_ref(&component))];
                let b = Bindings {
                    component_params: &view,
                    ..Default::default()
                };
                let r = check(&stmt, true, &names, &ct, &sc, &sh, &b);
                let p = [
                    at.source_id,
                    site(3).source_id,
                    at.line,
                    site(3).line,
                    probe_conflict(&component, &Ty::Number) as u32,
                    crate::infer(&e, &sc, &sh).is_ok() as u32,
                ];
                record("recheck", &p, "", "", "", "", r.is_err() as u32, &[]);
                #[cfg(not(record_vectors))]
                println!("lift {r:?}");
            }
        }
    }
    for binding in [false, true] {
        for pt in types() {
            let e = Expr::Number(1., site(4));
            let name = "apply#1";
            if let Err(err) = argument_type(name, &e, &pt, &sc, &sh, binding) {
                let mut extra = crate::enums::rejection(&pt, &e);
                let split = extra.len() as u32;
                extra.push_str(&crate::shadows::note(name, Some(sc.component()), &sh));
                record(
                    "error",
                    &[3, split, binding as u32],
                    "apply",
                    &pt.to_string(),
                    "number",
                    &extra,
                    2,
                    err.message.as_bytes(),
                )
            }
        }
    }
}
pub fn run() {
    value_cases();
    plan_cases()
}
