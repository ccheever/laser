use super::*;

fn element(i: u32, names: &[&str], children: Vec<Node>) -> Node {
    let span = Span::point(i, 1);
    let attrs = names
        .iter()
        .enumerate()
        .map(|(j, n)| Attr {
            name: n.to_string(),
            span: Span::point(i, u32::try_from(j).unwrap() + 2),
            written: true,
            value: if j == 2 {
                Expr::None(span)
            } else {
                Expr::Str(format!("p{i}"), span)
            },
        })
        .collect();
    Node::Element {
        tag: "div".into(),
        positional: vec![],
        attrs,
        children,
        span,
        instance: 0,
    }
}

fn view() {
    let span = Span::point(10, 1);
    let slot = Node::Use {
        name: "Widget".into(),
        args: vec![],
        span,
        children: vec![element(
            3,
            &["part", "alt", "part"],
            vec![element(4, &["part"], vec![])],
        )],
    };
    let v = vec![
        element(
            1,
            &["part", "id", "part", "part"],
            vec![
                element(2, &["Part", "part"], vec![]),
                slot,
                element(5, &["part"], vec![]),
            ],
        ),
        element(6, &["α", "part"], vec![]),
    ];
    let p = projection::project(&v);
    let marks = checked("cs_take_marks", || take_marks(&mut v.clone()));
    // The returned marks and the edited attributes are independent outputs.
    let _retained = checked("cs_take_marks", || {
        let mut copy = v.clone();
        take_marks(&mut copy);
        projection::project(&copy).original.len()
    });
    let mut result = vec![];
    for m in &marks {
        let a = p.original.iter().position(|a| a.span == m.span).unwrap();
        let node = p.spans.iter().position(|s| *s == m.node).unwrap();
        let literal = if m.part.is_empty() {
            u32::MAX
        } else {
            u32::try_from(a).unwrap()
        };
        result.extend([
            literal,
            u32::try_from(a).unwrap(),
            u32::try_from(node).unwrap(),
            u32::from(m.own),
        ]);
    }
    println!(
        "view\t{}\t{}\t{}\t{}\t{}",
        v.len(),
        words(&p.nodes),
        words(&p.attrs),
        hex(std::str::from_utf8(&p.text).unwrap()),
        words(&result)
    );
    for parts in [
        vec![],
        vec![PartDecl {
            name: String::new(),
            groups: vec![],
            span,
        }],
    ] {
        for marks in [vec![], take_marks(&mut v.clone())] {
            let a = Anatomy {
                parts: parts.clone(),
                marks,
            };
            println!(
                "empty\t{}\t{}\t{}",
                a.parts.len(),
                a.marks.len(),
                checked("cs_anatomy_is_empty", || a.is_empty())
            );
        }
    }
}

fn component(first: u32, lengths: [u32; 8]) -> Component {
    let mut c = Component::default();
    let mut next = first;
    for (g, n) in lengths.into_iter().enumerate() {
        for _ in 0..n {
            let span = Span::point(next, 1);
            let name = next.to_string();
            next += 1;
            let shape = TypeExpr::Infer(span);
            let expr = Expr::None(span);
            match g {
                0 => c.states.push(Binding { name, expr, span }),
                1 => c.persist.push(Persist { name, span }),
                2 => c.derives.push(Binding { name, expr, span }),
                3 => c.resources.push(ResourceDecl {
                    name,
                    source: String::new(),
                    args: vec![],
                    identity: None,
                    shape,
                    placeholder: None,
                    each: None,
                    pages: None,
                    transient: false,
                    keep: false,
                    gate: None,
                    span,
                }),
                4 => c.mutations.push(MutationDecl {
                    name,
                    shape,
                    mode: Default::default(),
                    refreshes: vec![],
                    then: None,
                    span,
                }),
                5 => c.actions.push(Action {
                    name,
                    params: vec![],
                    requires: vec![],
                    body: vec![],
                    span,
                }),
                6 => c.tasks.push(Task {
                    name,
                    kind: TaskKind::After,
                    gate: None,
                    key: None,
                    timer: (expr, String::new(), span),
                    options: vec![],
                    span,
                }),
                _ => c.sequences.push(Sequence {
                    name,
                    gate: None,
                    key: None,
                    tracks: expr,
                    options: vec![],
                    ended: None,
                    span,
                }),
            }
        }
    }
    c
}

fn groups(c: &Component) -> Vec<Vec<u32>> {
    macro_rules! ids { ($($key:ident),*)=>{vec![$(c.$key.iter().map(|v|v.span.line).collect()),*]}; }
    ids!(
        props, injects, provides, states, persist, derives, resources, mutations, actions, tasks,
        sequences
    )
}
fn ends(lists: &[Vec<u32>]) -> String {
    let mut n = 0u32;
    words(
        &lists
            .iter()
            .map(|v| {
                n = n.checked_add(u32::try_from(v.len()).unwrap()).unwrap();
                n
            })
            .collect::<Vec<_>>(),
    )
}
fn flat(lists: &[Vec<u32>]) -> String {
    words(&lists.concat())
}

pub fn examples() {
    view();
    let mut host = component(1, [2, 1, 4, 3, 2, 1, 3, 5]);
    host.props.push(Param {
        name: "71".into(),
        ty: None,
        span: Span::point(71, 1),
    });
    host.injects.push(Param {
        name: "72".into(),
        ty: None,
        span: Span::point(72, 1),
    });
    host.provides.push(Binding {
        name: "73".into(),
        expr: Expr::None(Span::default()),
        span: Span::point(73, 1),
    });
    for c in [&host, &Component::default()] {
        let lists = groups(c);
        let read = || members::declared(c).collect::<Vec<_>>();
        let entries = if lists.iter().all(Vec::is_empty) {
            read()
        } else {
            checked("cs_members_declared", read)
        };
        let result = entries
            .into_iter()
            .flat_map(|(s, b, span)| {
                assert_eq!(s, span.line.to_string());
                [span.line, u32::from(b)]
            })
            .collect::<Vec<_>>();
        println!(
            "names\t{}\t{}\t{}",
            flat(&lists),
            ends(&lists),
            words(&result)
        );
    }
    for (i, at) in [
        checked("cs_splice_after", || members::Splice::after(&host)),
        checked("cs_splice_after", || {
            members::Splice::after(&component(1, [1, 0, 2, 3, 0, 1, 1, 4]))
        }),
        Default::default(),
    ]
    .into_iter()
    .enumerate()
    {
        let block = component(
            100 + 100 * u32::try_from(i).unwrap(),
            [1, 2, 0, 2, 1, 1, 3, 2],
        );
        let h = groups(&host);
        let b = groups(&block);
        let cuts = [
            at.states,
            at.persist,
            at.derives,
            at.resources,
            at.mutations,
            at.actions,
            at.tasks,
            at.sequences,
        ]
        .map(|x| u32::try_from(x).unwrap());
        if i == 0 {
            println!("after\t{}\t{}", ends(&h[3..]), words(&cuts));
        }
        host = checked("cs_splice", || {
            let mut copy = host.clone();
            members::splice(&mut copy, at, block.clone());
            copy
        });
        let z = groups(&host);
        println!(
            "splice\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            flat(&h[3..]),
            ends(&h[3..]),
            words(&cuts),
            flat(&b[3..]),
            ends(&b[3..]),
            flat(&z[3..]),
            ends(&z[3..])
        );
    }
}
