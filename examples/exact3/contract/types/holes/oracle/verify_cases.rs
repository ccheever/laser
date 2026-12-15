fn observation(op: &str, p: &[u32], s: [&str; 4], sink: &Sink, span: Span) {
    let ids = [
        "",
        "type-assert-mismatch",
        "type-unknown-prop",
        "type-unknown-action",
        "type-missing-prop",
        "type-preview-prop",
        "type-mismatch",
        "type-action-signature",
        "type-action-arity",
        "type-child-resource",
        "type-route-resource-keep",
        "type-route-resource-state",
    ];
    let mut found = sink
        .errors
        .iter()
        .filter(|e| e.span == span && ids.contains(&e.id));
    let (code, msg) = found
        .next()
        .map(|e| {
            (
                ids.iter().position(|id| *id == e.id).unwrap() as u32,
                e.message.as_str(),
            )
        })
        .unwrap_or((0, ""));
    assert!(found.next().is_none(), "{:?}", sink.errors);
    crate::harvest::record(op, p, s[0], s[1], s[2], s[3], code, msg.as_bytes())
}
pub(crate) fn verify_cases() {
    use crate::harvest::{record, site};
    use crate::ho_input::{query, tag};
    use contract_syntax::ast::vnext::{AssertDecl, AssertScenarioDecl, AssertStep, PreviewDecl};
    use contract_syntax::{Action, Attr, Binding, Param, ResourceDecl};
    let sp = site(4);
    let arg = site(5);
    let num = Expr::Number(7., arg);
    let string = Expr::Str("x".into(), arg);
    let vals = [
        num.clone(),
        string.clone(),
        Expr::Bool(true, arg),
        Expr::Hole(arg),
    ];
    let base = contract_syntax::parse("component App:\n  view:\n    text(\"ok\")\n").unwrap();
    let ex = contract_syntax::expand(&base).unwrap();
    let mut t = Types::default();
    let mut ct = crate::ComponentTypes::default();
    ct.name = "App".into();
    t.components.push(ct);
    for mode in 0..2 {
        for lhs in &vals {
            for rhs in [
                None,
                Some(num.clone()),
                Some(string.clone()),
                Some(Expr::Bool(true, arg)),
            ] {
                let mut f = base.clone();
                if mode == 0 {
                    f.names.vnext_mut().asserts.push(AssertDecl {
                        lhs: lhs.clone(),
                        rhs: rhs.clone(),
                        span: sp,
                    })
                } else {
                    f.names
                        .vnext_mut()
                        .assert_scenarios
                        .push(AssertScenarioDecl {
                            component: "App".into(),
                            args: vec![],
                            steps: vec![AssertStep::Expect {
                                lhs: lhs.clone(),
                                rhs: rhs.clone(),
                                span: sp,
                            }],
                            span: site(7),
                        })
                }
                let mut sink = Sink::default();
                check_file(&f, &t, &ex, &mut sink);
                let resolve = |x: &Expr| infer(x, &Scope::default(), &t.shapes).unwrap();
                let l = resolve(lhs);
                let r = rhs.as_ref().map(resolve);
                let p = [
                    mode,
                    r.is_some() as u32,
                    tag(&l),
                    r.as_ref().is_some_and(|v| l.unify(v).is_some()) as u32,
                ];
                observation(
                    "review",
                    &p,
                    [
                        &l.to_string(),
                        &r.map(|v| v.to_string()).unwrap_or_default(),
                        "",
                        "",
                    ],
                    &sink,
                    sp,
                );
            }
        }
    }
    let param = |name: &str, ty| Param {
        name: name.into(),
        ty,
        span: site(6),
    };
    let attr = |name: &str, value: Expr| Attr {
        name: name.into(),
        value,
        span: arg,
        written: true,
    };
    for preview in [false, true] {
        for want in [Ty::String, Ty::Number, Ty::Action(None)] {
            for value in [None, Some(num.clone()), Some(string.clone())] {
                for default in [true, false] {
                    let mut f = base.clone();
                    let mut t = t.clone();
                    f.components[0].props.push(param("x", None));
                    t.components[0].props.push(want.clone());
                    let args: Vec<_> = value.clone().map(|x| attr("x", x)).into_iter().collect();
                    let v = f.names.vnext_mut();
                    if default {
                        v.prop_defaults
                            .insert(("App".into(), "x".into()), num.clone());
                    }
                    if preview {
                        v.previews.push(PreviewDecl {
                            name: "p".into(),
                            options: vec![],
                            provides: vec![],
                            body: vec![Node::Use {
                                name: "App".into(),
                                args,
                                children: vec![],
                                span: sp,
                            }],
                            span: sp,
                        });
                    } else {
                        v.assert_scenarios.push(AssertScenarioDecl {
                            component: "App".into(),
                            args,
                            steps: vec![],
                            span: sp,
                        });
                    }
                    let mut sink = Sink::default();
                    check_file(&f, &t, &ex, &mut sink);
                    observation(
                        "review",
                        &[
                            4 + preview as u32,
                            value.is_some() as u32,
                            tag(&want),
                            default as u32,
                        ],
                        ["App", "x", "", ""],
                        &sink,
                        sp,
                    );
                    if let Some(x) = value.as_ref() {
                        let s = Scope::default();
                        let got = infer(x, &s, &t.shapes).unwrap();
                        let accepted = if preview {
                            crate::checks::accepts_expr(&want, x, &got, &s, &t.shapes)
                        } else {
                            got.unify(&want).is_some()
                        };
                        observation(
                            "review",
                            &[6 + preview as u32, 0, tag(&want), accepted as u32],
                            ["App", "x", &want.to_string(), &got.to_string()],
                            &sink,
                            arg,
                        )
                    }
                }
            }
        }
    }
    for count in [0, 1, 2, 11] {
        for n in [0, 1, 2, 12] {
            let mut f = base.clone();
            let mut t = t.clone();
            f.components[0].actions.push(Action {
                name: "run".into(),
                params: vec![],
                requires: vec![],
                body: vec![],
                span: sp,
            });
            t.components[0].actions.push(vec![Ty::Number; n]);
            let v = f.names.vnext_mut();
            v.assert_scenarios.push(AssertScenarioDecl {
                component: "App".into(),
                args: vec![attr("unknown", num.clone())],
                steps: vec![
                    AssertStep::Do {
                        action: "missing".into(),
                        args: vec![],
                        span: site(8),
                    },
                    AssertStep::Do {
                        action: "run".into(),
                        args: vec![Expr::Str("x".into(), site(9)); count],
                        span: sp,
                    },
                ],
                span: site(6),
            });
            let mut sink = Sink::default();
            check_file(&f, &t, &ex, &mut sink);
            observation(
                "review",
                &[2, 0, 0, 0],
                ["App", "unknown", "", ""],
                &sink,
                arg,
            );
            observation(
                "review",
                &[3, 0, 0, 0],
                ["App", "missing", "", ""],
                &sink,
                site(8),
            );
            observation(
                "action",
                &[4, n as u32, count as u32, 0],
                ["App", "run", "", ""],
                &sink,
                sp,
            );
            if n == count && n != 0 {
                observation(
                    "review",
                    &[8, 0, 3, 0],
                    ["App", "run", "number", "string"],
                    &sink,
                    site(9),
                )
            }
        }
    }
    let number = || TypeExpr::Named("number".into(), sp);
    for n in [0, 1, 2, 12] {
        for given in [0, 1, 2, 11] {
            for matching in [false, true] {
                for event in ["press", "input", "resize", ""] {
                    let mut f = base.clone();
                    let mut t = t.clone();
                    let mut c = f.components[0].clone();
                    c.name = "C".into();
                    let want = vec![Ty::Number; n];
                    let label = Ty::Action(Some(want.clone())).to_string();
                    c.props.push(param(
                        "on",
                        Some(TypeExpr::Action(Some(vec![number(); n]), sp)),
                    ));
                    let mut ct = crate::ComponentTypes::default();
                    ct.props.push(Ty::Action(Some(want.clone())));
                    let args: Vec<_> = (0..given)
                        .map(|i| {
                            if matching {
                                Expr::Number(4., site(100 + i as u32))
                            } else {
                                Expr::Str("x".into(), site(100 + i as u32))
                            }
                        })
                        .collect();
                    let call = Expr::Call("on".into(), args.clone(), sp);
                    if event.is_empty() {
                        c.actions.push(Action {
                            name: "go".into(),
                            params: vec![],
                            requires: vec![],
                            body: vec![Stmt::Command {
                                name: "on".into(),
                                args,
                                span: sp,
                            }],
                            span: arg,
                        });
                        ct.actions.push(vec![]);
                    } else {
                        if !crate::payload::is_handler(event, &call) {
                            continue;
                        }
                        c.view = vec![Node::Element {
                            tag: "button".into(),
                            positional: vec![],
                            attrs: vec![attr(event, call)],
                            children: vec![],
                            span: sp,
                            instance: 0,
                        }];
                    }
                    f.components.push(c);
                    t.components.push(ct);
                    let mut sink = Sink::default();
                    check_file(&f, &t, &ex, &mut sink);
                    let ok = if event.is_empty() {
                        given == n
                    } else {
                        crate::payload::handler_accepts(
                            contract_syntax::typed_event(event, None),
                            given,
                            &want,
                        )
                    };
                    observation(
                        "action",
                        &[
                            if event.is_empty() { 3 } else { 1 },
                            n as u32,
                            given as u32,
                            ok as u32,
                        ],
                        ["on", &label, event, ""],
                        &sink,
                        sp,
                    );
                    if ok {
                        for i in 0..given.min(n) {
                            observation(
                                "action",
                                &[2, (i + 1) as u32, 0, matching as u32],
                                [
                                    "on",
                                    "number",
                                    if matching { "number" } else { "string" },
                                    "",
                                ],
                                &sink,
                                site(100 + i as u32),
                            );
                        }
                    }
                }
            }
        }
    }
    for width in [1, 2] {
        for ty in [
            Ty::Action(None),
            Ty::Bool,
            Ty::Action(Some(vec![])),
            Ty::Action(Some(vec![Ty::String])),
            Ty::Action(Some(vec![Ty::Number])),
            Ty::Action(Some(vec![Ty::Number, Ty::String])),
            Ty::Action(Some(vec![Ty::Number, Ty::Number])),
        ] {
            let mut f = base.clone();
            let mut t = t.clone();
            let mut c = f.components[0].clone();
            c.name = "C".into();
            c.props.push(param(
                "on",
                Some(TypeExpr::Action(Some(vec![number(); width]), sp)),
            ));
            f.components[0].view = vec![Node::Use {
                name: "C".into(),
                args: vec![attr("on", Expr::Ident("handler".into(), arg))],
                children: vec![],
                span: sp,
            }];
            f.components.push(c);
            let mut ex = ex.clone();
            ex.root.states.push(Binding {
                name: "handler".into(),
                expr: num.clone(),
                span: sp,
            });
            t.components[0].slots.push(ty.clone());
            let want = Ty::Action(Some(vec![Ty::Number; width]));
            let mut ct = crate::ComponentTypes::default();
            ct.props.push(want.clone());
            t.components.push(ct);
            let mut sink = Sink::default();
            check_file(&f, &t, &ex, &mut sink);
            let mut p = vec![0, width as u32, u32::MAX, tag(&ty)];
            if let Ty::Action(Some(v)) = &ty {
                p[2] = v.len() as u32;
                for a in v {
                    p.push(Ty::Number.unify(a).is_some() as u32)
                }
            }
            observation(
                "action",
                &p,
                ["on", &want.to_string(), &ty.to_string(), ""],
                &sink,
                arg,
            );
        }
    }
    for names in [vec![], vec![""], vec!["a", "é", "a", "ab", "b", "é", "a"]] {
        for key in ["a", "b", "é", "ab", "", "c"] {
            for last in [false, true] {
                let t = query(names.iter().copied(), last);
                let value = if last {
                    names.iter().rposition(|n| *n == key)
                } else {
                    names.iter().position(|n| *n == key)
                };
                record(
                    "lookup",
                    &t.p,
                    &t.a,
                    key,
                    "",
                    "",
                    value.map_or(0, |v| v as u32 + 1),
                    &[],
                );
            }
        }
    }
    for n in 0..=4 {
        for mask in 0..(1 << n) {
            let params: Vec<_> = (0..n)
                .map(|i| {
                    TypeExpr::Named(
                        if mask & (1 << i) == 0 {
                            "number"
                        } else {
                            "Bad"
                        }
                        .into(),
                        site(40 + i),
                    )
                })
                .collect();
            let mut p = vec![0];
            p.extend(params.iter().map(|x| t.shapes.resolve(x).is_err() as u32));
            let code = match t.shapes.resolve_action_ty(&params) {
                Ok(Ty::Action(Some(v))) => {
                    assert_eq!(v.len(), n as usize);
                    0
                }
                Err(e) => (0..n).find(|i| site(40 + i) == e.span).unwrap() + 1,
                _ => unreachable!(),
            };
            record("plan", &p, "", "", "", "", code, &[]);
        }
    }
    for route in [false, true] {
        for source in ["exactAccount", "feed"] {
            for keep in [false, true] {
                for name in ["local", "indirect", "constant", "absent", "next", "zz"] {
                    let mut f = base.clone();
                    let mut t = t.clone();
                    let mut c = f.components[0].clone();
                    c.name = "Child".into();
                    let binding = |key: &str, expr| Binding {
                        name: key.into(),
                        expr,
                        span: sp,
                    };
                    c.states.push(binding("local", num.clone()));
                    c.derives.push(binding("constant", num.clone()));
                    c.derives
                        .push(binding("indirect", Expr::Ident("local".into(), sp)));
                    c.derives
                        .push(binding("next", Expr::Ident("indirect".into(), sp)));
                    if name == "zz" {
                        c.derives = vec![binding("zz", Expr::Ident("param".into(), site(48)))];
                    }
                    c.resources.push(ResourceDecl {
                        name: "data".into(),
                        source: source.into(),
                        identity: None,
                        args: vec![
                            Expr::Ident(
                                if name == "zz" { "zz" } else { "constant" }.into(),
                                site(50),
                            ),
                            Expr::Ident(if name == "zz" { "local" } else { name }.into(), site(51)),
                        ],
                        shape: number(),
                        placeholder: None,
                        each: None,
                        pages: None,
                        gate: None,
                        keep,
                        transient: false,
                        span: site(55),
                    });
                    if route {
                        t.shapes.route_components.insert(c.name.clone());
                    }
                    f.components.push(c);
                    let c = &f.components[1];
                    let r = &c.resources[0];
                    let mut sink = Sink::default();
                    check_children(&f, &mut t, &mut sink);
                    let device = contract_syntax::inline::reads_device(r);
                    if route {
                        observation(
                            "resource",
                            &[1, 1, device as u32, keep as u32],
                            ["", &r.name, "", ""],
                            &sink,
                            r.span,
                        );
                        if !device {
                            let (a, ids) = crate::ho_input::access(c, r);
                            let code = sink
                                .errors
                                .iter()
                                .find(|e| e.id == "type-route-resource-state")
                                .map_or(0, |e| {
                                    ids.iter().position(|(_, sp)| *sp == e.span).unwrap() + 1
                                });
                            record("resource", &a.p, &a.a, "", "", "", code as u32, &[]);
                            if code != 0 {
                                let (bad, span) = ids[code - 1];
                                observation(
                                    "resource",
                                    &[2, 1],
                                    ["", &r.name, bad, ""],
                                    &sink,
                                    span,
                                );
                            }
                        }
                    }
                    if !route && !exact_plan::host_owned_source(source) {
                        observation(
                            "resource",
                            &[1, 0, device as u32, keep as u32],
                            ["", &r.name, "", ""],
                            &sink,
                            r.span,
                        );
                    }
                    if !route || !keep {
                        observation(
                            "resource",
                            &[
                                0,
                                route as u32,
                                contract_syntax::inline::device_fact(r) as u32,
                                exact_plan::host_owned_source(source) as u32,
                            ],
                            [source, "App", "Child", "data"],
                            &sink,
                            r.span,
                        );
                    }
                }
            }
        }
    }
}
