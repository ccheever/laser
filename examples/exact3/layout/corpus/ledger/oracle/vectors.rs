fn main() {
    use serde_json::json;
    ledger::record();
    ledger::reads();
    ledger::observations();
    ledger::summaries();
    ledger::recovered();
    representatives::documents();
    reduce::cluster_vectors();
    for (i, s) in ledger::STRATA.into_iter().enumerate() {
        println!("{}", json!(["label", i, s]));
    }
    for verb in [
        "capture",
        "cluster",
        "recapture",
        "case",
        "check",
        "reduce",
        "refresh-ledger",
        "bad",
    ] {
        for arg in [
            None,
            Some("inline"),
            Some("legacy"),
            Some("wrong"),
            Some("+00042"),
            Some("18446744073709551615"),
            Some("18446744073709551616"),
        ] {
            let args: Vec<_> = std::iter::once(verb)
                .chain(arg)
                .map(str::to_owned)
                .collect();
            for unwind in [true, false] {
                let (action, v, error) = match plan(&args, unwind) {
                    Ok((a, v)) => (a, v, String::new()),
                    Err(e) => (0, 0, e),
                };
                println!("{}", json!(["cli", args, unwind, action, v, error]));
            }
        }
    }
    for n in 0..12 {
        let s = (0..n)
            .map(|x| format!("é{x}"))
            .collect::<Vec<_>>()
            .join("\t");
        println!(
            "{}",
            json!([
                "fields",
                s,
                representatives::fields(&s).err().unwrap_or_default()
            ])
        );
    }
    for e in ["a", "b"] {
        for d in [None, Some("x"), Some("y")] {
            for key in ["k", "m"] {
                println!(
                    "{}",
                    json!([
                        "verify",
                        e,
                        d,
                        key,
                        representatives::verdict(e, "a", "x", d.map(str::to_owned), key, "k")
                            .err()
                            .unwrap_or_default()
                    ])
                );
            }
        }
    }
    for i in 0..32 {
        let mut doc = generate::generate((i * 593) as u64);
        if i == 0 {
            doc = document::Node::default();
            doc.children.push(document::Node {
                element: document::Element::image(11, 35),
                ..Default::default()
            });
        }
        let mut t = Tree::default();
        t.push(&doc, 0);
        println!(
            "{}",
            json!(["strata", t.nodes, t.props, t.extra, ledger::strata(&doc)])
        );
        let d = geometry::Difference {
            node: i,
            edge: ["width", "box", "fragments", "x", "height"][i % 5],
            expected: (i % 7 != 5).then_some(if i % 2 == 0 { i32::MIN } else { i32::MAX }),
            actual: Some(if i % 2 == 0 { i32::MAX } else { i32::MIN }),
        };
        println!(
            "{}",
            json!([
                "shape",
                t.nodes,
                t.props,
                t.extra,
                i,
                d.edge,
                d.expected,
                d.actual,
                ledger::shape(&doc, false),
                ledger::shape(&doc, true),
                shape::key(&doc, d)
            ])
        );
    }
    for (doc, d) in audit_shapes() {
        let mut t = Tree::default();
        t.push(&doc, 0);
        println!(
            "{}",
            json!([
                "shape",
                t.nodes,
                t.props,
                t.extra,
                d.node,
                d.edge,
                d.expected,
                d.actual,
                ledger::shape(&doc, false),
                ledger::shape(&doc, true),
                shape::key(&doc, d)
            ])
        );
    }
}

fn audit_shapes() -> Vec<(document::Node, geometry::Difference)> {
    use document::Element;
    use property::{Property, Size};
    [
        document::Node::default(),
        document::Node::default().with(Property::Width(Size::Px(17))),
        document::Node::default().with(Property::Width(Size::Percent(17))),
        document::Node {
            element: Element::image(37, 51),
            ..Default::default()
        },
        document::Node {
            element: Element::Svg(Some([37, 51])),
            ..Default::default()
        },
        document::Node {
            element: Element::Svg(None),
            ..Default::default()
        },
        document::Node {
            element: Element::EmptyImage,
            ..Default::default()
        },
    ]
    .into_iter()
    .map(|doc| {
        (
            doc,
            geometry::Difference {
                node: 0,
                edge: "width",
                expected: Some(23),
                actual: Some(23),
            },
        )
    })
    .chain(
        [u32::MAX as usize, 1usize << 32, usize::MAX]
            .into_iter()
            .map(|node| {
                (
                    document::Node::default(),
                    geometry::Difference {
                        node,
                        edge: "width",
                        expected: Some(0),
                        actual: Some(0),
                    },
                )
            }),
    )
    .collect()
}
