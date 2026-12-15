use super::*;
use crate::{component, Ref, Scope};
use contract_syntax::{Action, Binding, Component, MutationDecl, Param, ResourceDecl, TypeExpr};
fn var(key: &str) -> Expr {
    Expr::Ident(key.into(), site(4))
}
fn call(key: &str) -> Expr {
    Expr::Call(key.into(), vec![], site(5))
}
fn lit() -> Expr {
    Expr::Bool(true, site(6))
}
fn bind(name: &str, expr: Expr) -> Binding {
    Binding {
        name: name.into(),
        expr,
        span: site(1),
    }
}
fn named(key: &str) -> TypeExpr {
    TypeExpr::Named(key.into(), site(3))
}
fn prop(key: &str) -> Param {
    Param {
        name: key.into(),
        ty: Some(named("bool")),
        span: site(3),
    }
}
fn action(key: &str) -> Action {
    Action {
        name: key.into(),
        params: vec![],
        body: vec![],
        requires: vec![],
        span: site(7),
    }
}
fn root() -> Component {
    contract_syntax::parse("component Root\n  view\n    text \"x\"\n")
        .unwrap()
        .components
        .remove(0)
}
fn member(x: Expr, name: &str) -> Expr {
    Expr::Member(Box::new(x), name.into(), site(5))
}
fn members(e: &Expr, name: &str) {
    #[cfg(record_vectors)]
    {
        let t = input::member(e);
        let path = component::member_path(e, name);
        record(
            "path",
            &t.p,
            &t.a,
            name,
            "",
            "",
            path.is_some() as u32,
            path.as_deref().unwrap_or("").as_bytes(),
        )
    }
}
fn free(e: &Expr) {
    use std::cell::RefCell;
    let visits = RefCell::new(Vec::new());
    component::first_free(
        e,
        &|key| {
            visits
                .borrow_mut()
                .push((key.to_string(), 1usize, key.as_ptr() as usize));
            false
        },
        &mut |key| {
            visits
                .borrow_mut()
                .push((key.to_string(), 0usize, key.as_ptr() as usize));
            false
        },
    );
    let visits = visits.into_inner();
    #[cfg(record_vectors)]
    {
        let x = input::Free::new(e);
        let mut it = x.keys.iter().enumerate();
        let mut out = vec![];
        for (key, kind, ptr) in visits {
            let (index, _) = it
                .find(|(_, item)| item.0 == key && item.0.as_ptr() as usize == ptr)
                .unwrap();
            out.extend_from_slice(&((2 * index + kind) as u32).to_le_bytes())
        }
        record("free", &x.data.p, &x.data.a, "", "", "", 0, &out)
    }
    #[cfg(not(record_vectors))]
    println!(
        "visits {:?}",
        visits.iter().map(|x| (&x.0, x.1)).collect::<Vec<_>>()
    );
}
fn starts() {
    let mut c = root();
    let sh = Shapes::default();
    c.resources.push(ResourceDecl {
        name: "r#2".into(),
        source: "api".into(),
        args: vec![],
        identity: None,
        shape: named("bool"),
        placeholder: None,
        each: None,
        pages: None,
        transient: false,
        keep: false,
        gate: None,
        span: site(3),
    });
    c.mutations.push(MutationDecl {
        name: "m#3".into(),
        shape: named("bool"),
        mode: Default::default(),
        refreshes: vec![],
        then: None,
        span: site(4),
    });
    c.actions = vec![
        action("fire"),
        action("pending"),
        action("pendingMore"),
        action("failed"),
        action("failureMore"),
    ];
    c.derives = vec![bind("d", lit())];
    c.states = vec![bind("start#2", lit()), bind("later", lit())];
    for key in [
        "r#2",
        "m#3",
        "fire",
        "pending",
        "pendingMore",
        "failed",
        "failureMore",
        "d",
        "start#2",
        "later",
        "other",
        "☃",
    ] {
        for call_mode in [false, true] {
            for known in [false, true] {
                let mut scope = Scope::default();
                if known {
                    scope.push(vec![(key.into(), Ref::Prop(0), Ty::Bool)])
                }
                c.states[0].expr = if call_mode { call(key) } else { var(key) };
                let err = component::initializer_scope(&c, 0, &scope, &sh);
                #[cfg(record_vectors)]
                {
                    let x = input::initial(&c, 0, key, call_mode, &scope, &sh);
                    let msg = err.as_ref().map(|e| e.message.as_str()).unwrap_or("");
                    let code = if err.is_none() {
                        0
                    } else {
                        match key {
                            "r#2" => 1,
                            "d" => 2,
                            "m#3" => 3,
                            "start#2" => 5,
                            "later" => 6,
                            _ => 4,
                        }
                    };
                    record(
                        "initial",
                        &x.p,
                        &x.a,
                        key,
                        &c.states[0].name,
                        "",
                        code,
                        msg.as_bytes(),
                    )
                }
                #[cfg(not(record_vectors))]
                println!("init {err:?}")
            }
        }
    }
    for name in ["r#2", "other", "x", "雪"] {
        let m = |key| member(var(name), key);
        let many = Expr::List(
            vec![
                m("a"),
                member(m("b"), "cc"),
                m("long"),
                member(m("last"), "雪"),
            ],
            site(1),
        );
        for e in [
            m("a"),
            many,
            m(""),
            Expr::List(vec![m("aaa"), m("bbb")], site(5)),
            member(lit(), "title"),
        ] {
            members(&e, "r#2");
            members(&e, name);
            free(&e);
            c.states[0].expr = e;
            let sc = Scope::default();
            let r = component::initializer_scope(&c, 0, &sc, &sh);
            #[cfg(record_vectors)]
            if let Some(err) = r {
                let path = component::member_path(&c.states[0].expr, "r#2").unwrap();
                let x = input::initial(&c, 0, "r#2", false, &sc, &sh);
                record(
                    "initial",
                    &x.p,
                    &x.a,
                    "r#2",
                    &c.states[0].name,
                    &path,
                    1,
                    err.message.as_bytes(),
                )
            }
            #[cfg(not(record_vectors))]
            println!("resource {r:?}")
        }
    }
    let items = |v: Vec<Expr>| Expr::List(v, site(3));
    for name in ["x", "y", "snow"] {
        let body = items(vec![
            var("x"),
            call("y"),
            call("x"),
            var("y"),
            var("unbound"),
        ]);
        let inner = Expr::Arrow {
            params: vec![name.into(), "unbound".into()],
            body: Box::new(body.clone()),
            span: site(1),
        };
        free(&items(vec![inner.clone(), body.clone()]));
        free(&Expr::Let {
            name: name.into(),
            value: Box::new(body.clone()),
            body: Box::new(inner.clone()),
            span: site(5),
        });
        free(&Expr::Match {
            subject: Box::new(var("r")),
            var: name.into(),
            some: Box::new(inner),
            none: Box::new(body),
            span: site(8),
        })
    }
}

fn states() {
    let sh = Shapes::default();
    let mut scope = Scope::default();
    scope.push_region(Some((
        "limited".into(),
        Ref::Item(0),
        Ty::BoundedList(Box::new(Ty::Bool), 3),
    )));
    let state = "a$b☃";
    for e in [
        lit(),
        var("bad"),
        var("limited"),
        Expr::Some(Box::new(var("limited")), site(8)),
        Expr::List(vec![lit()], site(5)),
        Expr::None(site(4)),
        Expr::Some(Box::new(Expr::List(vec![lit()], site(3))), site(6)),
    ] {
        for t in ["", "bool", "string", "number", "missing"] {
            let s = bind(
                state,
                if t == "" {
                    e.clone()
                } else {
                    Expr::Typed(Box::new(e.clone()), named(t), site(5))
                },
            );
            let result = component::state_type(&s, &scope, &sh);
            #[cfg(record_vectors)]
            {
                if let Expr::Typed(_, ty, _) = &s.expr {
                    let what = format!("state `{state}`");
                    record("state", &[0, 1], state, "", "", "", 1, what.as_bytes());
                    if sh.resolve_value(ty, &what).is_ok() && crate::infer(&e, &scope, &sh).is_ok()
                    {
                        record(
                            "state",
                            &[2, result.is_ok() as u32],
                            "",
                            "",
                            "",
                            "",
                            result.is_err() as u32,
                            &[],
                        )
                    }
                } else {
                    record("state", &[0, 0], state, "", "", "", 0, &[]);
                    if let Ok(ty) = crate::infer(&s.expr, &scope, &sh) {
                        let reply = input::wrappers(result.as_ref().unwrap());
                        record(
                            "state",
                            &input::wrappers(&ty),
                            "",
                            "",
                            "",
                            "",
                            0,
                            &reply[1..reply.len() - 1]
                                .iter()
                                .map(|&k| k as u8)
                                .collect::<Vec<_>>(),
                        )
                    }
                }
            }
            #[cfg(not(record_vectors))]
            println!("state {result:?}")
        }
    }
}
fn currying() {
    let sh = Shapes::default();
    for captures in [0, 1, 2, 3] {
        let mut c = root();
        let mut a = action("act");
        a.params = (0..captures).map(|_| prop("@capture:x")).collect();
        c.actions.push(a);
        let t = crate::Types::default();
        let ct = crate::ComponentTypes {
            actions: vec![vec![Ty::Bool; captures]],
            ..Default::default()
        };
        let sc = t.component_scope(&c, &ct);
        for count in 0..5 {
            let args = vec![lit(); count];
            for n in 0..5 {
                let params = vec![Ty::Bool; n];
                for p in [None, Some(&params[..])] {
                    let target = Ref::Action(0);
                    let name = "act";
                    let result = component::action_call(name, target, p, &args, site(3), &sc, &sh);
                    #[cfg(record_vectors)]
                    {
                        let (code, bytes) = match &result {
                            Ok(Ty::Action(None)) => (0, vec![0; args.len()]),
                            Ok(Ty::Action(Some(left))) => {
                                (1, vec![1; p.unwrap().len() - left.len()])
                            }
                            Err(e) if e.id == "type-arity" => (2, e.message.as_bytes().to_vec()),
                            other => panic!("{other:?}"),
                        };
                        record(
                            "curry",
                            &input::curry(p, &args, sc.action_captures(target)),
                            contract_syntax::inline::calls::shown(name),
                            &crate::shadows::note(name, Some(sc.component()), &sh),
                            "",
                            "",
                            code,
                            &bytes,
                        )
                    }
                    #[cfg(not(record_vectors))]
                    println!("action {result:?}")
                }
            }
        }
    }
}
pub fn run() {
    starts();
    states();
    currying()
}
