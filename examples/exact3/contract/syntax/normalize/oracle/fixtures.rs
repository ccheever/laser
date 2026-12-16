fn sp(n: u32) -> Span {
    Span::at(n, n + 2, n + 4, 17)
}
fn id(name: &str) -> Expr {
    Expr::Ident(name.into(), sp(2))
}
fn string(s: &str) -> Expr {
    Expr::Str(s.into(), sp(3))
}
fn flag() -> Expr {
    Expr::Bool(true, sp(5))
}
fn attr(s: &str, value: Expr) -> Attr {
    Attr {
        name: s.into(),
        value,
        written: true,
        span: sp(11),
    }
}
fn elem(s: &str, attrs: Vec<Attr>, children: Vec<Node>) -> Node {
    Node::Element {
        tag: s.into(),
        positional: vec![],
        attrs,
        children,
        span: sp(12),
        instance: 7,
    }
}
fn file(nodes: Vec<Node>) -> File {
    let mut f = File::default();
    f.components.push(Component {
        name: "A".into(),
        view: nodes,
        span: sp(13),
        ..Component::default()
    });
    f
}
fn named(s: &str) -> TypeExpr {
    TypeExpr::Named(s.into(), sp(4))
}
fn param(s: &str) -> Param {
    Param {
        name: s.into(),
        span: sp(6),
        ty: Some(named("T")),
    }
}
fn binding(s: &str, expr: Expr) -> Binding {
    Binding {
        name: s.into(),
        expr,
        span: sp(7),
    }
}
fn style(s: &str, attrs: Vec<Attr>) -> StyleDecl {
    StyleDecl {
        name: s.into(),
        base: None,
        attrs,
        reduced_motion: vec![],
        params: vec![],
        span: sp(8),
    }
}
fn res(s: &str, source: &str, shape: TypeExpr) -> ResourceDecl {
    ResourceDecl {
        name: s.into(),
        source: source.into(),
        shape,
        args: vec![],
        identity: None,
        placeholder: None,
        each: None,
        pages: None,
        transient: false,
        keep: false,
        gate: None,
        span: sp(14),
    }
}
fn member(s: &str, key: &str) -> Expr {
    Expr::Member(Box::new(id(s)), key.into(), sp(16))
}
fn test_out(s: &str, variant: OutcomeVariant) -> Expr {
    Expr::OutcomeIs {
        subject: Box::new(id(s)),
        variant,
        span: sp(19),
    }
}
fn tern(a: Expr, b: Expr) -> Expr {
    Expr::Ternary(Box::new(flag()), Box::new(a), Box::new(b), sp(25))
}
fn sec(name: &str, attrs: Vec<Attr>, body: Vec<Node>) -> Node {
    Node::Section {
        name: name.into(),
        attrs,
        when: None,
        body,
        span: sp(22),
    }
}
fn each() -> Node {
    Node::Each {
        tag: 3,
        var: "r".into(),
        index: Some("m".into()),
        list: member("r", "ok"),
        key: member("m", "ok"),
        body: vec![elem("text", vec![attr("x", member("r", "err"))], vec![])],
        span: sp(33),
    }
}
fn pattern() -> MatchPattern {
    MatchPattern::Variant {
        qualifier: None,
        variant: "Ok".into(),
        bindings: vec!["_".into(), "m".into()],
    }
}
fn fixtures() -> Vec<File> {
    let mut cases = vec![File::default(), file(vec![Node::Empty(sp(1))])];
    for root in ["A", "B", "C", "Missing", "β"] {
        let mut f = file(vec![]);
        for s in ["B", "B", "C"] {
            f.components.push(Component {
                name: s.into(),
                ..Default::default()
            });
        }
        f.names.vnext_mut().app = Some(AppDecl {
            root: root.into(),
            capabilities: vec![],
            span: sp(1),
        });
        cases.push(f);
    }
    for source in ["exactTime", "exactAccount", "declared", "other"] {
        let mut f = file(vec![]);
        f.names
            .vnext_mut()
            .source_shapes
            .insert("declared".into(), named("T"));
        f.components[0]
            .resources
            .push(res("r", source, TypeExpr::Infer(sp(28))));
        cases.push(f);
    }
    for kind in [
        "checkbox",
        "range",
        "time",
        "datetime-local",
        "date",
        "text",
        "search",
        "email",
        "url",
        "tel",
        "password",
        "CHECKBOX",
        "bad",
        "é",
        "",
        "dynamic",
    ] {
        let mut attrs = vec![attr("bind", id("n"))];
        if kind != "" {
            attrs.insert(
                0,
                attr(
                    "type",
                    if kind == "dynamic" {
                        id("t")
                    } else {
                        string(kind)
                    },
                ),
            );
        }
        let mut f = file(vec![
            elem("input", attrs, vec![]),
            elem("select", vec![attr("bind", id("a"))], vec![]),
            elem("textarea", vec![attr("bind", id("n"))], vec![]),
        ]);
        f.components[0].states = vec![binding("n", flag()), binding("a", flag())];
        cases.push(f);
    }
    for name in ["value", "change", "input", "checked", "class"] {
        let mut f = file(vec![elem(
            "input",
            vec![attr("bind", id("n")), attr(name, id("x"))],
            vec![],
        )]);
        f.components[0].states = vec![binding("n", flag())];
        cases.push(f);
    }
    for (tag, expr) in [
        ("view", flag()),
        ("input", flag()),
        ("input", id("missing")),
    ] {
        cases.push(file(vec![elem(tag, vec![attr("bind", expr)], vec![])]));
    }
    for name in [
        "color",
        "font-size",
        "font-weight",
        "font-family",
        "font-style",
        "line-height",
        "letter-spacing",
        "text-align",
        "color-scheme",
        "direction",
        "accent-color",
        "width",
        "",
    ] {
        cases.push(file(vec![Node::WithStyle {
            attrs: vec![attr(name, flag())],
            body: vec![Node::Empty(sp(12))],
            span: sp(10),
        }]));
    }
    for name in [
        "header",
        "sticky",
        "footer",
        "loading",
        "loading-more",
        "error",
        "error-more",
        "rows",
        "other",
        "empty",
        "grid",
    ] {
        for virt in [false, true] {
            let mut section = sec(name, vec![], vec![elem("item", vec![], vec![])]);
            if let Node::Section { when, .. } = &mut section {
                *when = Some(flag());
            }
            let body = vec![
                section,
                sec("rows", vec![], vec![each()]),
                sec("empty", vec![], vec![Node::Hole(sp(6))]),
            ];
            cases.push(file(vec![elem(
                "list",
                vec![
                    attr("virtualized", Expr::Bool(virt, sp(8))),
                    attr("estimated-item-height", flag()),
                    attr("listStyle", id("a")),
                    attr("foo", flag()),
                ],
                body,
            )]));
        }
    }
    cases.push(file(vec![elem(
        "list",
        vec![],
        vec![sec("empty", vec![], vec![Node::Hole(sp(3))])],
    )]));
    for col in [0., 1., 2., 2.5, 64., 65., -1., f64::INFINITY, f64::NAN] {
        let body = vec![
            sec(
                "grid",
                vec![
                    attr("columns", Expr::Number(col, sp(1))),
                    attr("gap", flag()),
                ],
                vec![each()],
            ),
            sec("empty", vec![], vec![Node::Hole(sp(6))]),
        ];
        cases.push(file(vec![elem("list", vec![], body)]));
    }
    for key in ["reachend", "reach-margin", "other"] {
        let mut a = attr(key, flag());
        a.span = Span::default();
        cases.push(file(vec![elem(
            "list",
            vec![a],
            vec![sec("grid", vec![attr("columns", flag())], vec![])],
        )]));
    }
    for i in 0..7 {
        let mut f = file(vec![elem(
            "F",
            vec![attr("v", id("x"))],
            vec![Node::Empty(sp(2)), each()],
        )]);
        let body = match i {
            0 => vec![elem("F", vec![], vec![])],
            1 => vec![Node::Children { span: sp(5) }],
            2 => vec![elem("box", vec![], vec![Node::Children { span: sp(5) }])],
            3 => vec![Node::MatchArms {
                tag: 0,
                subject: id("q"),
                outcome: None,
                arms: vec![ViewMatchArm {
                    pattern: pattern(),
                    body: vec![Node::Children { span: sp(9) }],
                    span: sp(3),
                }],
                span: sp(4),
            }],
            _ => vec![elem("text", vec![attr("val", id("v"))], vec![])],
        };
        let params = match i {
            4 => vec![param("missing")],
            5 => vec![param("v")],
            _ => vec![],
        };
        f.names.vnext_mut().fragments.insert(
            ("A".into(), "F".into()),
            FragmentDecl {
                name: "F".into(),
                body,
                params,
                span: sp(2),
            },
        );
        cases.push(f);
    }
    for depth in [0, 1, 63, 64, 65, 66] {
        for reverse in [false, true] {
            let mut f = file(vec![]);
            for i in 0..=depth {
                let mut s = style(&format!("S{i}"), vec![attr("color", string("blue"))]);
                if i > 0 {
                    s.base = Some(format!("S{}", i - 1));
                }
                f.styles.push(s);
            }
            if reverse {
                f.styles.reverse();
            }
            cases.push(f);
        }
    }
    for parent in ["X", "A", "B", "C"] {
        let mut f = file(vec![]);
        let mut a = style("A", vec![]);
        a.base = Some(parent.into());
        let mut b = style("B", vec![]);
        b.base = Some("A".into());
        let mut c = style("C", vec![]);
        c.params.push(param("p"));
        f.styles = vec![a, b, c];
        cases.push(f);
    }
    let call = |s: &str, args: Vec<Expr>| Expr::Call(s.into(), args, sp(9));
    for e in [
        flag(),
        id("Missing"),
        id("P"),
        call("A", vec![]),
        call("Missing", vec![flag()]),
        call("P", vec![]),
        call("P", vec![flag()]),
        id("A"),
        Expr::None(sp(2)),
        tern(id("A"), id("B")),
        tern(id("B"), id("A")),
        tern(id("B"), id("C")),
        tern(id("B"), Expr::None(sp(3))),
        tern(tern(id("C"), id("B")), id("C")),
    ] {
        for base in [false, true] {
            let value = if base {
                Expr::List(vec![id("B"), e.clone()], sp(12))
            } else {
                e.clone()
            };
            let mut f = file(vec![elem(
                "view",
                vec![attr(STYLE_LIST_ATTR, value), attr("size", flag())],
                vec![],
            )]);
            let mut p = style(
                "P",
                vec![
                    attr("height", id("p")),
                    attr("font", id("q")),
                    attr(
                        "color",
                        Expr::Arrow {
                            params: vec!["p".into()],
                            body: Box::new(id("p")),
                            span: sp(17),
                        },
                    ),
                ],
            );
            p.params.push(param("p"));
            f.styles = vec![
                style("A", vec![attr(":hover color", string("white"))]),
                style("B", vec![attr("a", flag()), attr("b", id("x"))]),
                style(
                    "C",
                    vec![
                        attr("a", flag()),
                        attr("c", string("blue")),
                        attr("b", id("y")),
                    ],
                ),
                p,
            ];
            cases.push(f);
        }
    }
    for key in [":hover color", ":focus-visible x", ":active color", "color"] {
        for applied in [false, true] {
            let mut f = file(vec![elem(
                "text",
                vec![attr("class", id(if applied { "A" } else { "Z" }))],
                vec![],
            )]);
            let mut s = style("A", vec![attr("color", string("white"))]);
            s.reduced_motion = vec![attr(key, flag()), attr("opacity", flag())];
            f.styles = vec![s];
            cases.push(f);
        }
    }
    regenerate_outcomes(&mut cases);
    cases
}
fn regenerate_outcomes(cases: &mut Vec<File>) {
    use OutcomeVariant::*;
    let mut seed = 0x5eeda11u32;
    for mask in 0..24 {
        let mut f = file(vec![
            each(),
            Node::MatchArms {
                tag: 0,
                subject: id("r"),
                outcome: None,
                span: sp(5),
                arms: vec![ViewMatchArm {
                    pattern: pattern(),
                    body: vec![elem("text", vec![attr("x", member("m", "ok"))], vec![])],
                    span: sp(5),
                }],
            },
        ]);
        let mut fields = vec![];
        if mask & 1 != 0 {
            fields.push(Field {
                name: "ok".into(),
                ty: named("bool"),
                span: sp(2),
            });
        }
        if mask & 2 != 0 {
            fields.push(Field {
                name: "err".into(),
                ty: named("bool"),
                span: sp(2),
            });
        }
        f.shapes = vec![ShapeDecl {
            name: "T".into(),
            fields,
            span: sp(5),
        }];
        let c = &mut f.components[0];
        let mut r = res("r", "source", named("T"));
        if mask & 4 != 0 {
            r.gate = Some(test_out("m", Idle));
        }
        if mask & 8 != 0 {
            r.pages = Some(ResourcePages {
                cursor: "m".into(),
                cursor_ty: named("T"),
                page: "r".into(),
                params: vec![],
                prev: Some("m".into()),
                next: member("r", "err"),
                max_pages: 3,
                span: sp(22),
            });
            r.args = vec![member("m", "ok"), member("r", "ok")];
        }
        c.resources.push(r);
        c.mutations.push(MutationDecl {
            name: "m".into(),
            shape: named("T"),
            mode: MutationMode::Queue,
            refreshes: vec![],
            then: None,
            span: sp(1),
        });
        let mut exprs = vec![];
        for name in ["r", "m", "u"] {
            for key in ["ok", "err", "other"] {
                exprs.push(member(name, key));
            }
            for variant in [Pending, Failed, Ok, Idle] {
                exprs.push(test_out(name, variant));
            }
        }
        exprs.push(Expr::EnumMatch {
            subject: Box::new(id("m")),
            outcome: None,
            arms: vec![EnumMatchArm {
                pattern: pattern(),
                body: member("m", "err"),
                span: sp(2),
            }],
            span: sp(1),
        });
        exprs.push(Expr::Arrow {
            params: vec!["r".into()],
            body: Box::new(member("r", "ok")),
            span: sp(11),
        });
        exprs.push(Expr::Match {
            subject: Box::new(member("r", "err")),
            var: "m".into(),
            some: Box::new(member("m", "ok")),
            none: Box::new(member("m", "ok")),
            span: sp(3),
        });
        for _ in 0..3 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let name = ["r", "m", "unused"][seed as usize % 3];
            exprs.push(Expr::Let {
                name: name.into(),
                value: Box::new(member(name, "err")),
                body: Box::new(test_out(name, Ok)),
                span: sp(seed),
            });
        }
        if mask >= 16 {
            c.derives.push(binding("__gate_r", flag()));
        }
        c.states.push(binding("a", Expr::List(exprs, sp(3))));
        c.provides.push(binding("q", member("m", "ok")));
        c.actions.push(Action {
            name: "do".into(),
            params: vec![param("r")],
            requires: vec![],
            span: sp(0),
            body: vec![
                Stmt::Let {
                    name: "m".into(),
                    expr: member("m", "err"),
                    span: sp(7),
                },
                Stmt::Assign {
                    target: "a".into(),
                    expr: member("m", "ok"),
                    span: sp(1),
                },
                Stmt::MatchArms {
                    subject: id("r"),
                    outcome: None,
                    arms: vec![StmtMatchArm {
                        pattern: pattern(),
                        body: vec![],
                        span: sp(8),
                    }],
                    span: sp(2),
                },
            ],
        });
        cases.push(f);
    }
}
