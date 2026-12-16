// Only literal attributes in these fixtures. Other leaves need the theme visitor.
fn leaf_texts(attrs: &[Attr], name: &str) -> Option<Vec<String>> {
    let values: Vec<_> = attrs
        .iter()
        .filter(|a| a.name == name)
        .map(|a| text(std::slice::from_ref(a), name).unwrap().to_string())
        .collect();
    (!values.is_empty()).then_some(values)
}

fn rows() {
    for i in 0..256 {
        if let Some(id) = StyleId::from_bit(i) {
            let group = contract_lower::anatomy::GROUPS
                .iter()
                .enumerate()
                .filter(|(_, g)| holds(g, id))
                .fold(0, |n, (j, _)| n | (1 << j));
            println!(
                "style\t{i}\t{group}\t{}\t{}\t{}\t{}",
                knob(id),
                controls::native_row(id),
                control_rows(false, id),
                control_rows(true, id)
            );
        }
    }
    for s in [
        "", "a", "b-1", "1a", "A", "-", "z9", "_", "0", "0-", "a0", "a9", "a:", "a/", "aZ", "aa_",
        "a.", "é", "aé", "a{", "a`", "paint", "text", "shape", "space", "control", "surface",
        "header",
    ] {
        let g = contract_lower::anatomy::GROUPS
            .iter()
            .position(|k| *k == s)
            .map_or(0, |i| 1 << i);
        println!("word\t{s}\t{}\t{g}", word(s));
    }
}

fn controls_cases() {
    let names = [
        "checked",
        "value",
        "min",
        "max",
        "aria-label",
        "aria-labelledby",
        "placeholder",
    ];
    for (id, tag) in [
        "column", "input", "textarea", "select", "progress", "button",
    ]
    .iter()
    .enumerate()
    {
        for (kind, ty) in ["text", "file", "checkbox", "range", "date"]
            .iter()
            .enumerate()
        {
            if id != 1 && kind > 0 {
                continue;
            }
            for mask in [0, 1, 2, 4, 8, 16, 32, 64, 128, 255] {
                for (role, bare) in [(false, false), (true, false), (true, true)] {
                    let mut attrs = vec![];
                    let mut add = |name: &str, value: &str| {
                        attrs.push(Attr {
                            name: name.into(),
                            value: Expr::Str(value.into(), Span::default()),
                            span: Span::default(),
                            written: true,
                        })
                    };
                    for (i, name) in names.iter().enumerate() {
                        if mask & (1 << i) != 0 {
                            add(name, "x")
                        }
                    }
                    add("type", ty);
                    if role {
                        add("role", "switch")
                    }
                    if bare {
                        add("appearance", "none")
                    }
                    let mut out = Controls {
                        refused: vec![],
                        buttons: vec![],
                    };
                    let nodes = if mask & 128 != 0 {
                        vec![Node::Children {
                            span: Span::default(),
                        }]
                    } else {
                        vec![]
                    };
                    check_control(tag, &attrs, &nodes, "Card", Span::default(), &mut out);
                    let mut errors = vec![];
                    for e in out.refused {
                        let msg = &e.message;
                        errors.push(if msg.contains("drawn as") {
                            9
                        } else if msg.contains("shows progress") {
                            8
                        } else if msg.contains("option") {
                            7
                        } else if msg.contains("placeholder") {
                            6
                        } else if msg.contains("aria-label") {
                            5
                        } else if msg.contains("`max`") {
                            4
                        } else if msg.contains("`min`") {
                            3
                        } else if msg.contains("`value`") {
                            2
                        } else if msg.contains("`checked`") {
                            1
                        } else {
                            panic!("{msg}")
                        });
                    }
                    errors.extend(out.buttons.iter().map(|_| 10));
                    println!("control\t{id}\t{kind}\t{mask}\t{role}\t{bare}\t{errors:?}");
                }
            }
        }
    }
}

fn slot_cases() {
    for body in [
        "    column\n      text \"a\"\n",
        "    children\n",
        "    column\n      children\n",
        "    column\n      row\n        children\n",
        "    column\n      children\n      children\n",
        "    column\n      if true\n        children\n",
        "    column\n      for x in [\"a\"] key=x\n        children\n",
        "    column\n      match none\n        case some(x)\n          children\n        case none\n          text \"a\"\n",
        "    column\n      Box()\n        children\n",
        "    if true\n      Box()\n        children\n      children\n",
    ] {
        let src = format!("component Card\n  slot\n  view\n{body}");
        let file = contract_syntax::parse(&src).unwrap();
        let c = &file.components[0];
        let mut nodes = vec![];
        let mut spans = vec![];
        fn walk(nodes: &[Node], parent: u32, out: &mut Vec<u32>, spans: &mut Vec<Span>) {
            for node in nodes {
                let n = spans.len() as u32;
                let k = match node {
                    Node::Element { .. } => 1,
                    Node::Children { .. } => 2,
                    Node::Use { .. } => 3,
                    Node::When { .. } => 4,
                    Node::Each { .. } => 5,
                    Node::Match { .. } | Node::MatchArms { .. } => 6,
                    _ => 0,
                };
                spans.push(node.span());
                out.extend([parent, k, n]);
                for list in node.child_lists() {
                    walk(list, n, out, spans)
                }
            }
        }
        walk(&c.view, u32::MAX, &mut nodes, &mut spans);
        let mut errors = vec![];
        let path = placement(c, &mut errors);
        let view=AnatomyView::new(&c.view);
        let lines:Vec<_>=view.spans.iter().map(|s| s.line).collect();
        let mut raw=Vec::new();
        let mut messages=Vec::new();
        if let Some(chain)=&path {
            for &node in chain {
                raw.push(view.nodes.iter().position(|item|item.is_some_and(|n|std::ptr::eq(n,node))).unwrap() as u32);
            }
        }
        for err in &errors {
            messages.extend_from_slice(err.message.as_bytes());
            raw.extend([messages.len() as u32,view.nodes.iter()
                .position(|item|item.is_some_and(|n|n.span()==err.span))
                .map_or(u32::MAX,|i|i as u32)]);
        }
        println!("placement\t{:?}\t{:?}\t{lines:?}\t{:?}\t{raw:?}\t{messages:?}\t{}",
            view.data,view.payload,c.name.as_bytes(),u32::from(path.is_none()));
        let mut expected = vec![];
        if let Some(chain) = path {
            for node in chain {
                expected.push(spans.iter().position(|s| *s == node.span()).unwrap() as u32)
            }
        }
        for e in &errors {
            let reason = [
                "places no",
                "again",
                "passed into",
                "inside an `if`",
                "inside a `for`",
                "inside a `match`",
            ]
            .iter()
            .position(|s| e.message.contains(s))
            .unwrap();
            expected.extend([
                reason as u32 + 1,
                spans
                    .iter()
                    .position(|s| *s == e.span)
                    .map_or(u32::MAX, |n| n as u32),
            ]);
        }
        let flags: Vec<_> = spans
            .iter()
            .map(|s| u32::from(holds_children(&c.view, *s)))
            .collect();
        println!(
            "slot\t{nodes:?}\t{}\t{expected:?}\t{flags:?}",
            !errors.is_empty()
        );
    }
}

fn platform_cases() {
    let head = "type Viewport = {\n  displayMode: string,\n  pointer: string,\n}\n\ncomponent Card:\n  resource vp = exactViewport() as shape Viewport\n";
    // Facts are input projections. The expected span sequence comes only
    // from the original platform visitor.
    for (body, facts) in [
        ("  view\n    text vp.pointer\n", vec![0, 0, 0, 0]),
        (
            "  view\n    text vp.displayMode\n",
            vec![0, 0, 0, 0, 3, 0, 0, 0],
        ),
        (
            "  derive v = vp\n  derive m = v.displayMode\n  view\n    text m\n",
            vec![3, 0, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0],
        ),
        (
            "  view\n    text mode(vp)\n\nfn mode(v: Viewport) -> string = v.displayMode\n",
            vec![4, 0, 0, 1, 1, 1, 2, 0, 0, 2, 0, 0, 0, 0, 0, 0],
        ),
        (
            "  view\n    text other(vp).displayMode\n\nfn other(v: Viewport) -> Viewport = none\n",
            vec![3, 0, 3, 0, 2, 3, 0, 1, 0, 2, 0, 0, 0, 0, 0, 0],
        ),
        (
            "  view\n    text same(vp).displayMode\n\nfn same(v: Viewport) -> Viewport = v\n",
            vec![3, 0, 3, 0, 2, 3, 0, 1, 1, 1, 2, 0, 0, 2, 0, 0, 0, 0, 0, 0],
        ),
        (
            "  view\n    text vp.displayMode\n    text vp.displayMode\n",
            vec![0, 0, 0, 0, 3, 1, 0, 0, 3, 0, 0, 0, 3, 1, 0, 0],
        ),
        (
            "  state m = \"\"\n  action show(v: Viewport)\n    m = v.displayMode\n  view\n    button \"r\" press=show(vp)\n",
            vec![3, 0, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0],
        ),
    ] {
        let file = contract_syntax::parse(&format!("{head}{body}")).unwrap();
        let errors = platform::check(&file, &[(&file.components[0], "lib")]);
        let lines: Vec<_> = errors.iter().map(|e| e.span.line).collect();
        let mut sorted = lines.clone();
        sorted.sort();
        sorted.dedup();
        let expected: Vec<_> = lines
            .iter()
            .map(|l| sorted.iter().position(|x| x == l).unwrap())
            .collect();
        println!("platform\t{facts:?}\t{expected:?}");
    }
}

fn private_cases() {
    rows();
    controls_cases();
    slot_cases();
    platform_cases();
}
