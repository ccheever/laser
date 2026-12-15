pub(crate) fn site_cases() {
    use crate::harvest::{record, site};
    use contract_syntax::ast::vnext::{AssertDecl, AssertScenarioDecl, PreviewDecl};
    use contract_syntax::{
        Action, Attr, Binding, RequiresClause, ResourceDecl, ResourcePages, TypeExpr,
    };
    let mut f = contract_syntax::parse(
        "fn abc() -> number:\n  42\ncomponent App:\n  view:\n    text(\"ok\")\n",
    )
    .unwrap();
    let ex = contract_syntax::expand(&f).unwrap();
    let mut t = Types::default();
    let span = site(100);
    let h = |i| Expr::Hole(site(i));
    let attr = |i| Attr {
        name: "a".into(),
        value: h(i),
        span,
        written: true,
    };
    let binding = |i| Binding {
        name: "x".into(),
        expr: h(i),
        span,
    };
    let number = || TypeExpr::Named("number".into(), span);
    f.fns[0].body = h(20);
    let v = f.names.vnext_mut();
    v.prop_defaults.insert(("App".into(), "a".into()), h(23));
    v.asserts.push(AssertDecl {
        lhs: h(27),
        rhs: None,
        span,
    });
    v.assert_scenarios.push(AssertScenarioDecl {
        component: "App".into(),
        args: vec![attr(24)],
        steps: vec![],
        span,
    });
    v.previews.push(PreviewDecl {
        name: "p".into(),
        options: vec![attr(25)],
        provides: vec![binding(26)],
        body: vec![],
        span,
    });
    let c = &mut f.components[0];
    c.states.push(binding(0));
    c.states.push(Binding {
        name: "y".into(),
        expr: Expr::Typed(Box::new(h(30)), number(), span),
        span,
    });
    c.derives.push(binding(1));
    c.resources.push(ResourceDecl {
        name: "r".into(),
        source: "s".into(),
        identity: None,
        args: vec![h(3)],
        shape: number(),
        placeholder: None,
        each: None,
        pages: Some(ResourcePages {
            cursor: "cursor".into(),
            cursor_ty: number(),
            page: "p".into(),
            params: vec![],
            prev: None,
            next: h(2),
            max_pages: 2,
            span,
        }),
        gate: Some(h(4)),
        keep: false,
        transient: false,
        span,
    });
    c.actions.push(Action {
        name: "act".into(),
        params: vec![],
        requires: vec![RequiresClause { expr: h(5), span }],
        body: vec![
            Stmt::Let {
                name: "tmp".into(),
                expr: h(6),
                span,
            },
            Stmt::Assign {
                target: "x".into(),
                expr: h(7),
                span,
            },
            Stmt::Send {
                target: "r".into(),
                source: "s".into(),
                args: vec![h(8)],
                span,
            },
            Stmt::If {
                cond: h(9),
                then: vec![],
                otherwise: vec![],
                span,
            },
            Stmt::Match {
                subject: h(10),
                some: ("it".into(), vec![]),
                none: vec![],
                span,
            },
            Stmt::MatchArms {
                subject: h(16),
                outcome: None,
                arms: vec![],
                span,
            },
        ],
        span,
    });
    c.view = vec![
        Node::Element {
            tag: "box".into(),
            positional: vec![
                h(11),
                Expr::EnumVariant {
                    enum_name: "E".into(),
                    variant: "V".into(),
                    args: vec![h(21)],
                    span,
                },
                Expr::RecordUpdate {
                    base: Box::new(Expr::Ident("u".into(), span)),
                    fields: vec![Expr::NamedArg("z".into(), Box::new(h(22)), span)],
                    span,
                },
            ],
            attrs: vec![attr(29)],
            children: vec![Node::Hole(site(28))],
            span,
            instance: 0,
        },
        Node::Use {
            name: "App".into(),
            args: vec![attr(12)],
            children: vec![],
            span,
        },
        Node::When {
            tag: 0,
            cond: h(13),
            then: vec![],
            otherwise: vec![],
            span,
        },
        Node::Each {
            tag: 0,
            var: "x".into(),
            index: Some("idx".into()),
            list: h(14),
            key: h(15),
            body: vec![],
            span,
        },
        Node::WithStyle {
            attrs: vec![attr(17)],
            body: vec![],
            span,
        },
        Node::Section {
            name: "s".into(),
            attrs: vec![attr(18)],
            when: Some(h(19)),
            body: vec![],
            span,
        },
    ];
    t.shapes.tagged_enums.insert(
        "E".into(),
        vec![(
            "V".into(),
            vec![("one".into(), Ty::Number), ("two".into(), Ty::String)],
        )],
    );
    for vt in [Ty::Number, Ty::Unknown] {
        let mut ct = crate::ComponentTypes::default();
        ct.slots = vec![vt.clone(), Ty::Number];
        ct.derives = vec![vt.clone()];
        ct.actions = vec![vec![]];
        ct.resources = vec![Ty::Number];
        t.components = vec![ct];
        let mut sink = Sink::default();
        collect_and_report(&f, &t, &ex, &[site(0)], &mut sink);
        for op in 0..=30 {
            let info = &sink.holes[&site(op)];
            let (a, b) = match op {
                0 | 1 | 7 | 26 => ("x", ""),
                2 | 3 | 4 => ("r", ""),
                5 => ("act", ""),
                6 => ("tmp", ""),
                8 => ("s", ""),
                11 => ("box", ""),
                12 | 23 | 24 => ("App", "a"),
                17 | 18 | 25 => ("a", ""),
                20 => ("abc", ""),
                21 => ("E", "V"),
                22 => ("with", "z"),
                29 => ("box", "a"),
                30 => ("y", ""),
                _ => ("", ""),
            };
            let tag = match op {
                0 | 1 | 7 => Some(crate::ho_input::tag(&vt)),
                2 => Some(7),
                20 | 21 | 30 => Some(3),
                _ => None,
            };
            let code = match info.expected.as_str() {
                "any" => 0,
                "bool" => 2,
                "string" if op == 29 => 8,
                "string" => 3,
                "T[]" => 5,
                "option<T>" => 6,
                "number | string" => 4,
                "node" => 9,
                "style value" => 7,
                _ => 10,
            };
            record(
                "site",
                &[op, tag.is_some() as u32, tag.unwrap_or(12)],
                a,
                b,
                "",
                "",
                code,
                info.context.as_bytes(),
            );
        }
    }
    let mut holes = Default::default();
    let w = HoleWalker {
        file: &f,
        types: &t,
        holes: &mut holes,
    };
    let outcome = OutcomeSubject {
        name: "q".into(),
        is_mutation: false,
        gate: None,
    };
    for subj in [None, Some(Ty::TaggedEnum("E".into())), Some(Ty::Bool)] {
        for o in [Some(&outcome), None] {
            for v in ["Ok", "Failed", "V", "Pending"] {
                for name in ["_", "x"] {
                    let names = vec![name.to_string(), "y".into(), "z".into()];
                    let pattern = MatchPattern::Variant {
                        variant: v.into(),
                        qualifier: None,
                        bindings: names.clone(),
                    };
                    let s = w.bind_match_arm_scope(&Scope::default(), subj.as_ref(), o, &pattern);
                    for (i, key) in names.iter().enumerate() {
                        let code = match s.lookup(key) {
                            None => 0,
                            Some((_, Ty::Unknown)) => 3,
                            Some((_, Ty::Record(_))) => 2,
                            Some(_) if o.is_some() => 1,
                            _ => 4,
                        };
                        record(
                            "bind",
                            &[
                                o.is_some() as u32,
                                i as u32,
                                subj.is_some() as u32,
                                if v == "V" && matches!(subj, Some(Ty::TaggedEnum(_))) {
                                    2
                                } else {
                                    0
                                },
                            ],
                            v,
                            key,
                            "",
                            "",
                            code,
                            &[],
                        )
                    }
                }
            }
        }
    }
}
