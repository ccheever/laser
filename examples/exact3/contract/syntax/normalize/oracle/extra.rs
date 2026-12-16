fn routes(parent: Option<usize>) -> RoutesDecl {
    RoutesDecl {
        slot: "nav".into(),
        fields: vec![],
        redirects: vec![],
        span: sp(2),
        rows: vec![RouteDecl {
            name: "route".into(),
            pattern: "/".into(),
            parent,
            tab: false,
            notfound: false,
            split: false,
            presentation: None,
            component: Some("A".into()),
            path_params: vec![],
            query_params: vec![],
            guard: None,
            fields: vec![],
            span: sp(4),
        }],
    }
}
fn extra() -> Vec<File> {
    let mut cases = Vec::new();
    let mut f = file(vec![elem(
        "view",
        vec![attr("x", Expr::Typed(Box::new(flag()), named("T"), sp(3)))],
        vec![],
    )]);
    f.names.vnext_mut().enum_vocabs.insert(
        "T".into(),
        EnumVocab {
            values: vec!["abc".into(), "Ω".into()],
            default: None,
            span: sp(8),
        },
    );
    f.components[0].props = vec![
        param("a"),
        Param {
            name: "b".into(),
            ty: Some(named("other")),
            span: sp(5),
        },
    ];
    f.components[0]
        .resources
        .push(res("r", "fetch", TypeExpr::Infer(sp(28))));
    let complex = TypeExpr::Option(
        Box::new(TypeExpr::Action(
            Some(vec![
                TypeExpr::List(Box::new(named("T")), sp(2)),
                named("string"),
                TypeExpr::Action(None, sp(1)),
            ]),
            sp(2),
        )),
        sp(3),
    );
    f.sources = vec![SourceDecl {
        name: "fetch".into(),
        shape: complex,
        profile: SourceProfile::Shape,
        params: vec![param("q")],
        lines: vec![],
        span: sp(3),
    }];
    f.shapes = vec![ShapeDecl {
        name: "Data".into(),
        fields: vec![Field {
            name: "t".into(),
            ty: named("T"),
            span: sp(6),
        }],
        span: sp(1),
    }];
    f.names.vnext_mut().chrome.insert(
        "A".into(),
        ChromeDecl {
            title: Some(string("title")),
            tab_bar: None,
            bar: Some(flag()),
            scroll_edge_primary: false,
            span: sp(13),
        },
    );
    f.routes = Some(routes(None));
    cases.push(f.clone());
    f.components[0].view = vec![elem(
        "main",
        vec![attr("navigationBar", flag())],
        vec![elem("head", vec![], vec![])],
    )];
    cases.push(f);
    for mode in 0..8 {
        let key = Expr::Template(vec![TemplatePart::Expr(member("e", "id"))], sp(9));
        let mut attrs = vec![
            attr("navigationKey", key.clone()),
            attr("navigationPresentation", string("modal")),
        ];
        if mode < 3 {
            attrs.push(attr("navigationSplit", string("split")));
        }
        if mode == 1 {
            attrs.push(attr("navigationSplit", string("split")));
        }
        if mode == 2 {
            attrs.remove(0);
        }
        if mode >= 4 {
            attrs.push(attr("navigationInspector", Expr::Bool(mode != 5, sp(8))));
        }
        let mut pane = elem("pane", attrs, vec![]);
        if mode >= 6 {
            pane = Node::Each {
                tag: 0,
                var: if mode == 7 { "e".into() } else { "item".into() },
                index: None,
                list: id("list"),
                key: id("x"),
                body: vec![pane],
                span: sp(2),
            };
        }
        let (mut l, mut r) = (member("e", "name"), string("route"));
        if mode % 2 == 0 {
            std::mem::swap(&mut l, &mut r);
        }
        let arm = Node::When {
            tag: 0,
            cond: Expr::Binary(BinOp::Eq, Box::new(l), Box::new(r), sp(2)),
            then: vec![pane],
            otherwise: vec![],
            span: sp(9),
        };
        let items = Node::Each {
            tag: 0,
            var: "e".into(),
            index: None,
            list: Expr::Call("stack".into(), vec![id("nav")], sp(9)),
            key: member("e", "id"),
            body: vec![arm],
            span: sp(8),
        };
        let mut f = file(vec![elem(
            "main",
            vec![attr("navigationKey", key), attr("navigationBack", flag())],
            vec![items],
        )]);
        f.routes = Some(routes((mode >= 3).then_some(0)));
        if mode == 0 {
            let mut many = f.clone();
            many.components[0].view.push(Node::Hole(sp(3)));
            cases.push(many);
            let mut wrong = f.clone();
            if let Node::Element { children, .. } = &mut wrong.components[0].view[0] {
                if let Node::Each { key, .. } = &mut children[0] {
                    *key = member("other", "id");
                }
            }
            cases.push(wrong);
        }
        cases.push(f);
    }
    for i in 0..5 {
        let mut f = file(vec![Node::Use {
            name: "Child".into(),
            args: vec![],
            children: vec![],
            span: sp(1),
        }]);
        let mut s = style("A", vec![attr("size", flag()), attr("color", id("x"))]);
        s.reduced_motion.push(attr("color", id("y")));
        let mut t = style("B", vec![attr("size", id("q")), attr("size", id("j"))]);
        t.base = Some("A".into());
        f.styles = vec![t, s];
        let class = tern(id("B"), Expr::None(sp(2)));
        let node = elem("view", vec![attr("class", class)], vec![]);
        let mut c = Component {
            name: "Child".into(),
            ..Component::default()
        };
        if i == 0 {
            c.name = "Other".into();
        }
        if i == 1 {
            f.names.vnext_mut().fragments.insert(
                ("Child".into(), "local".into()),
                FragmentDecl {
                    name: "local".into(),
                    params: vec![],
                    body: vec![node],
                    span: sp(9),
                },
            );
        } else {
            c.view.push(node);
        }
        if i >= 2 {
            f.components[0]
                .resources
                .push(res("viewport", "exactViewport", named("Shape")));
            f.shapes.push(ShapeDecl {
                name: "Shape".into(),
                fields: vec![Field {
                    name: if i == 2 {
                        "prefersReducedMotion".into()
                    } else {
                        "width".into()
                    },
                    ty: named("bool"),
                    span: sp(2),
                }],
                span: sp(9),
            });
        }
        if i == 4 {
            f.components[0]
                .resources
                .push(res("@exact_rm", "custom", named("Shape")));
            f.shapes.push(ShapeDecl {
                name: "@ExactRM".into(),
                fields: vec![],
                span: sp(8),
            });
        }
        f.components.push(c);
        cases.push(f);
    }
    let mut f = file(vec![elem("F", vec![], vec![elem("Z", vec![], vec![])])]);
    for (name, body) in [("F", vec![Node::Children { span: sp(2) }]), ("Z", vec![])] {
        f.names.vnext_mut().fragments.insert(
            ("A".into(), name.into()),
            FragmentDecl {
                name: name.into(),
                params: vec![],
                body,
                span: sp(5),
            },
        );
    }
    cases.push(f);
    let mut f = file(vec![]);
    let c = &mut f.components[0];
    c.resources = vec![res("r", "source", named("T"))];
    c.resources[0].gate = Some(flag());
    c.actions = vec![Action {
        name: "try".into(),
        params: vec![],
        requires: vec![],
        span: sp(3),
        body: vec![
            Stmt::If {
                cond: member("r", "ok"),
                then: vec![
                    Stmt::Let {
                        name: "r".into(),
                        expr: member("r", "ok"),
                        span: sp(3),
                    },
                    Stmt::Assign {
                        target: "y".into(),
                        expr: member("r", "ok"),
                        span: sp(3),
                    },
                ],
                otherwise: vec![],
                span: sp(3),
            },
            Stmt::MatchArms {
                subject: id("r"),
                outcome: None,
                arms: vec![StmtMatchArm {
                    pattern: pattern(),
                    body: vec![],
                    span: sp(4),
                }],
                span: sp(7),
            },
        ],
    }];
    cases.push(f);
    // Place plausible earlier and later errors in the same file.
    for stage in 0..8 {
        let grid = sec(
            "grid",
            vec![attr("columns", Expr::Number(65.0, sp(9)))],
            vec![],
        );
        let mut f = file(vec![
            elem(
                "input",
                vec![attr("bind", id("missing")), attr("type", id("dynamic"))],
                vec![],
            ),
            elem(
                "list",
                if stage < 6 {
                    vec![attr("reachend", flag())]
                } else {
                    vec![]
                },
                vec![grid],
            ),
        ]);
        if stage == 7 {
            f.components[0].view.pop();
        }
        if stage <= 5 {
            f.components[0].view.insert(
                0,
                elem("view", vec![attr(STYLE_LIST_ATTR, id("missing"))], vec![]),
            );
        }
        if stage <= 4 {
            f.components[0].view.push(elem("F", vec![], vec![]));
            f.names.vnext_mut().fragments.insert(
                ("A".into(), "F".into()),
                FragmentDecl {
                    name: "F".into(),
                    params: vec![param("x")],
                    body: vec![],
                    span: sp(5),
                },
            );
        }
        if stage <= 3 {
            f.components[0]
                .resources
                .push(res("r", "unknown", TypeExpr::Infer(sp(28))));
        }
        if stage <= 2 {
            let mut s = style("A", vec![]);
            s.base = Some("missing".into());
            if stage <= 1 {
                s.reduced_motion.push(attr(":hover color", flag()));
            }
            f.styles.push(s);
        }
        if stage == 0 {
            f.names.vnext_mut().app = Some(AppDecl {
                root: "absent".into(),
                capabilities: vec![],
                span: sp(1),
            });
        }
        cases.push(f);
    }
    for depth in [0, 1, 16, 64] {
        let mut nodes = vec![Node::Empty(Span::at(u32::MAX, 0, u32::MAX - 1, 4))];
        for _ in 0..depth {
            nodes = vec![elem("界\n\0", vec![], nodes)];
        }
        let mut f = file(nodes);
        f.components[0].span = Span::at(u32::MAX - 1, u32::MAX, 0, u32::MAX);
        cases.push(f);
    }
    cases.extend(diagnostic_sites());
    cases
}

fn at_section(name: &str, line: u32, body: Vec<Node>) -> Node {
    Node::Section {
        name: name.into(),
        attrs: vec![],
        when: None,
        body,
        span: Span::at(line, 4, 5, 6),
    }
}

fn diagnostic_sites() -> Vec<File> {
    let mut cases = Vec::new();
    for (line, col, section) in [(0, 13, 0), (1, 0, 20), (9, 13, 40), (0, 0, 20)] {
        for name in ["reach-margin", "reachend", "columns"] {
            let mut a = attr(name, flag());
            a.span = Span::at(line, col, 15, 17);
            let mut grid = at_section("grid", section, vec![]);
            let mut attrs = vec![];
            if name == "columns" {
                if let Node::Section { attrs, .. } = &mut grid {
                    attrs.push(a);
                }
            } else {
                attrs.push(a);
            }
            cases.push(file(vec![elem("list", attrs, vec![grid])]));
        }
    }
    for (first, last) in [(0, 20), (20, 0), (20, 40)] {
        for virtualized in [false, true] {
            let sections = vec![
                at_section("empty", first, vec![Node::Hole(sp(3))]),
                at_section("empty", last, vec![Node::Hole(sp(9))]),
            ];
            let attrs = if virtualized {
                vec![attr("virtualized", flag())]
            } else {
                vec![]
            };
            cases.push(file(vec![elem("list", attrs, sections)]));
        }
    }
    cases
}
