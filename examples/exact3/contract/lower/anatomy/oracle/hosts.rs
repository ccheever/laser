fn host(tag: &str, children: Vec<Node>) -> Node {
    let span = Span::default();
    Node::Element {
        tag: tag.into(), attrs: vec![Attr {
            name: "transform".into(), value: Expr::Str("scale(0)".into(), span),
            span, written: true,
        }], positional: vec![], children, span, instance: 0,
    }
}

pub fn cases() {
    let mut file = contract_syntax::parse("component Card\n  view\n    text \"Card\"\n").unwrap();
    let span = Span::default();
    for tag in ["svg", "text", "path", "feBlend", "foreignObject", "SVG", "é", "svg\0", "g", "column", "tspan", ""] {
        let fill = Node::Children { span };
        file.components[0].view = if tag.is_empty() {
            vec![fill]
        } else {
            vec![host("svg", vec![host("text", vec![])]),
                host(tag, vec![Node::Let {
                    name: "value".into(), value: Expr::None(span),
                    body: vec![host("text", vec![host("box", vec![fill])])], span,
                }])]
        };
        let c = &file.components[0];
        let v = AnatomyView::new(&c.view);
        let (text, elements) = host_tags(&v);
        let path: Vec<_> = placement(c, &mut vec![]).unwrap().into_iter()
            .map(|n| v.nodes.iter().position(|p| p.is_some_and(|k| std::ptr::eq(n,k))).unwrap())
            .collect();
        let want: Vec<_> = chain_rows(c, &file, &mut vec![]).unwrap().into_iter()
            .map(|(_, rows)| u8::from(rows.iter().any(|r| r.row == "transform"))).collect();
        println!("hosts\t{:?}\t{:?}\t{text:?}\t{elements:?}\t{path:?}\t{want:?}",v.data,v.payload);
    }
}
