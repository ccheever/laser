use super::*;
use crate::{actions, calls, ComponentTypes};
use contract_syntax::{Action, Param, Stmt};
fn ident(s: &str, n: u32) -> Expr {
    Expr::Ident(s.into(), site(n))
}
fn local(name: &str, expr: Expr, i: u32) -> Stmt {
    Stmt::Let {
        name: name.into(),
        expr,
        span: site(i),
    }
}
fn set(name: &str, expr: Expr, i: u32) -> Stmt {
    Stmt::Assign {
        target: name.into(),
        expr,
        span: site(i),
    }
}
fn number() -> Expr {
    Expr::Number(1., site(24))
}
fn action(n: &str, body: Vec<Stmt>, i: u32) -> Action {
    Action {
        name: n.into(),
        params: vec![Param {
            name: "z".into(),
            ty: None,
            span: site(i + 30),
        }],
        requires: vec![],
        body,
        span: site(i),
    }
}
pub fn execute(c: &Component, a: &Action, sc: &Scope, sh: &Shapes, mut ct: ComponentTypes) {
    let names = actions::Names::new(c);
    let bindings = calls::Bindings {
        curried: Default::default(),
        component_params: &[],
    };
    let mut sink = Sink::default();
    let w = actions::check_body(a, sc, &names, &mut ct, sh, &bindings, &mut sink);
    #[cfg(not(record_vectors))]
    println!("body {:?} {:?} {:?} {:?}", a.name, w, ct, sink.errors);
}
pub fn run() {
    statements();
    let mut c = app();
    for (i, n) in ["a", "ø", "b", "a", "c", "d", ""].iter().enumerate() {
        c.actions.push(action(n, vec![], i as u32 + 10))
    }
    let mut sh = Shapes::default();
    sh.collections = Some(Default::default());
    let e = Expr::Match {
        subject: Box::new(Expr::None(site(1))),
        var: "x".into(),
        some: Box::new(ident("x", 4)),
        none: Box::new(ident("y", 5)),
        span: site(1),
    };
    let stmts = vec![
        local("v", e, 2),
        local("x", ident("x", 6), 3),
        set("x", ident("y", 7), 4),
        Stmt::Command {
            name: "log".into(),
            args: vec![ident("z", 8), ident("x", 9), ident("y", 10)],
            span: site(5),
        },
    ];
    for r in [
        Ref::Slot(0),
        Ref::Derive(0),
        Ref::Resource(0),
        Ref::Mutation(0),
        Ref::Action(1),
        Ref::Prop(0),
        Ref::Param(0),
        Ref::Local(0),
        Ref::Bound(0),
        Ref::Index(0),
        Ref::Item(0),
        Ref::Action(999),
    ] {
        for lifted in [false, true] {
            let mut sc = Scope::default();
            sc.push(vec![
                ("z".into(), r, Ty::Number),
                ((if lifted { "x" } else { "y" }).into(), r, Ty::Number),
            ]);
            #[cfg(record_vectors)]
            actions::probe_actions(&c, &sc, &sh, &stmts, r, lifted);
            let mut body = stmts.clone();
            body.extend([
                local("z", number(), 11),
                local("z", number(), 12),
                set("z", number(), 13),
                local("y", number(), 14),
            ]);
            execute(
                &c,
                &action(if lifted { "act#lift" } else { "act" }, body, 1),
                &sc,
                &sh,
                Default::default(),
            );
        }
    }
}
pub fn plan(a: &Action, sh: &Shapes, lifted: bool) {
    let mut v = vec![];
    for (i, s) in a.body.iter().enumerate() {
        if matches!(s, Stmt::Let { .. }) {
            v.push(16 * i as u32)
        }
    }
    for (i, s) in a.body.iter().enumerate() {
        let n = 16 * i as u32;
        v.extend([n + 12, n + 13, n + input::kind(s)]);
        if let Stmt::Command { span, .. } = s {
            if sh.named_origin_add(*span) {
                v.push(n + 14)
            }
        }
    }
    record(
        "block",
        &act_input::block(&a.body, sh),
        &a.name,
        "",
        "",
        "",
        lifted as u32,
        &v.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>(),
    )
}

fn statements() {
    use contract_syntax::{
        Binding, MatchPattern, MutationDecl, ResourceDecl, StmtMatchArm, TypeExpr,
    };
    let mut c = app();
    let span = site(15);
    let shape = TypeExpr::Named("number".into(), span);
    let mut sh = Shapes::default();
    sh.route_components.insert(c.name.clone());
    sh.route_slot = Some("route".into());
    sh.static_data
        .insert("fixed".into(), (Ty::Number, Default::default()));
    sh.effects.insert("publish".into());
    sh.ambiguous.insert(site(98));
    let mut sc = Scope::default();
    sc.push(vec![
        ("page".into(), Ref::Resource(0), Ty::Number),
        ("off".into(), Ref::Resource(1), Ty::Number),
        ("one".into(), Ref::Slot(0), Ty::Number),
        ("cb".into(), Ref::Prop(0), Ty::Action(None)),
        ("blur".into(), Ref::Prop(1), Ty::Action(None)),
        ("implicit".into(), Ref::Local(0), Ty::Unknown),
        ("router".into(), Ref::Local(1), Ty::Record("Router".into())),
        ("record".into(), Ref::Local(2), Ty::Record("Other".into())),
    ]);
    sc.paginated = vec![0].into();
    c.resources.push(ResourceDecl {
        name: "page".into(),
        source: "api".into(),
        args: vec![],
        identity: None,
        shape: shape.clone(),
        placeholder: None,
        each: None,
        pages: None,
        transient: false,
        keep: false,
        gate: None,
        span,
    });
    let mut ct = ComponentTypes::default();
    for n in ["reply", "one"] {
        c.mutations.push(MutationDecl {
            name: n.into(),
            shape: shape.clone(),
            mode: Default::default(),
            refreshes: vec![],
            then: None,
            span,
        });
        ct.mutations.push(Ty::Number);
    }
    for (n, t) in [
        ("one", Ty::Unknown),
        ("two", Ty::Number),
        ("ids", Ty::Id("N".into(), IdCarrier::Number)),
        ("sizes", Ty::BoundedList(Box::new(Ty::Number), 2)),
        ("choice", Ty::Enum(vec!["v".into()])),
    ] {
        c.states.push(Binding {
            name: n.into(),
            expr: number(),
            span,
        });
        ct.slots.push(t)
    }
    let mut run =
        |body: Vec<Stmt>, sh: &Shapes| execute(&c, &action("check", body, 10), &sc, sh, ct.clone());
    for name in [
        "one", "two", "reply", "route", "fixed", "ids", "choice", "sizes", "none",
    ] {
        for e in [
            number(),
            Expr::None(span),
            Expr::Str("v".into(), span),
            Expr::List(vec![number()], span),
            ident("router", 2),
            ident("record", 3),
            ident("implicit", 4),
        ] {
            run(vec![set(name, e, 5)], &sh)
        }
    }
    for name in ["blur", "cb", "one", "publish", "abc"] {
        for i in [22, 98] {
            run(
                vec![Stmt::Command {
                    name: name.into(),
                    args: vec![],
                    span: site(i),
                }],
                &sh,
            )
        }
    }
    for name in ["reply", "missing"] {
        for source in [
            "api",
            "startActivity",
            "updateActivity",
            "endActivity",
            "exactSignIn",
            "exactSignOut",
        ] {
            for args in [vec![], vec![number()]] {
                run(
                    vec![Stmt::Send {
                        target: name.into(),
                        source: source.into(),
                        args,
                        span,
                    }],
                    &sh,
                )
            }
        }
    }
    for n in ["one", "page", "off", "nothing"] {
        run(
            vec![
                Stmt::Retry {
                    target: n.into(),
                    span,
                },
                Stmt::Refresh {
                    target: n.into(),
                    span,
                },
                Stmt::More {
                    target: n.into(),
                    span,
                },
            ],
            &sh,
        );
    }
    for cond in [number(), Expr::Bool(false, span), ident("missing", 8)] {
        run(
            vec![Stmt::If {
                cond,
                then: vec![set("one", number(), 8)],
                otherwise: vec![set("two", number(), 9)],
                span,
            }],
            &sh,
        );
    }
    for collections in [false, true] {
        sh.collections = collections.then(Default::default);
        for subject in [
            number(),
            Expr::Some(Box::new(number()), span),
            Expr::None(span),
        ] {
            run(
                vec![Stmt::Match {
                    subject: subject.clone(),
                    some: ("v".into(), vec![set("one", ident("v", 3), 3)]),
                    none: vec![set("two", number(), 4)],
                    span,
                }],
                &sh,
            );
            for count in 0..=3 {
                let arms = (0..count)
                    .map(|n| StmtMatchArm {
                        pattern: MatchPattern::Wildcard,
                        span: site(30 + n),
                        body: vec![set("one", number(), 31)],
                    })
                    .collect();
                run(
                    vec![Stmt::MatchArms {
                        subject: subject.clone(),
                        outcome: None,
                        arms,
                        span,
                    }],
                    &sh,
                );
            }
        }
    }
    for count in 0..5 {
        let outcome = Some(Box::new(contract_syntax::ast::vnext::OutcomeSubject {
            name: "one".into(),
            is_mutation: false,
            gate: None,
        }));
        let arms = (0..count)
            .map(|i| StmtMatchArm {
                pattern: match i {
                    0 => MatchPattern::Variant {
                        qualifier: None,
                        variant: "Ok".into(),
                        bindings: vec!["value".into()],
                    },
                    1 => MatchPattern::StrLits(vec![]),
                    _ => MatchPattern::Wildcard,
                },
                body: vec![set("one", number(), 31 + i)],
                span: site(51 + i),
            })
            .collect();
        run(
            vec![Stmt::MatchArms {
                subject: number(),
                outcome,
                arms,
                span,
            }],
            &sh,
        )
    }
    let served=contract_syntax::parse("type Note = {\n  id: string\n  title: string }\ncollection notes: Note key id from get()\n  order served\ncomponent Notes\n  view\n    text \"ok\"\n").unwrap();
    let checked = crate::check(&served, |_| false).unwrap();
    run(
        vec![Stmt::Refresh {
            target: "notes".into(),
            span: Span::at(8, 1, 1, 0),
        }],
        &checked.types.shapes,
    );
    let f=contract_syntax::parse("type Note = {\n  id: string\n  title: string }\ncollection notes: Note key id origin:\n  order (id)\ncomponent Notes\n  action save\n    write saved = notes.put(Note(id=\"a\", title=\"b\"))\n  view\n    text \"ok\"\n").unwrap();
    let checked = crate::check(&f, |_| false).unwrap();
    let component = &checked.expanded.root;
    for r in [
        Ref::Local(1),
        Ref::Param(0),
        Ref::Action(0),
        Ref::Resource(2),
    ] {
        let mut scope = Scope::default();
        scope.push(vec![("notes".into(), r, Ty::Number)]);
        execute(
            component,
            &component.actions[0],
            &scope,
            &checked.types.shapes,
            checked.types.components[0].clone(),
        );
    }
}
