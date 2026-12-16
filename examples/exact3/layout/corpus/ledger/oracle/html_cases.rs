pub fn spelling(html: &str) -> Result<Node, String> {
    let row = Property::Width(crate::property::Size::Px(4));
    parse(html, &BTreeMap::from([("width:4px".into(), row)]))
}
pub fn documents() {
    let leaf = Node {
        text: "data-bars=\"10\" <img data-natural=\"40x20\">\n&#10;".into(),
        ..Node::default()
    };
    let image = Node {
        element: Element::image(40, 20),
        ..Node::default()
    };
    let doc = Node {
        children: vec![
            Node {
                element: Element::Span,
                text: "&>\té".into(),
                ..Node::default()
            },
            image.clone(),
        ],
        ..Default::default()
    }
    .with(Property::Width(crate::property::Size::Px(4)));
    for s in [
        &leaf.html(),
        &image.html(),
        &doc.html(),
        &doc.html().replace("box=\"1", "box=\"9"),
        "",
        "x",
        "<div data-box=\"0\"",
        "<div data-box=\"0\">",
        "<div data-box=\"0\">é</span>",
        "<div data-box=\"0\"><span data-box=\"1\"></div>",
        "<div data-box=\"0\" style=\"unknown\"></div>",
        "<div data-box=\"0\" style=\"width:4px;width:4px\"></div>",
        "<div data-box=\"0\" style=\"",
        "<div data-box=\"0\">&</div>",
        "<div data-box=\"0\"></div>x",
        "<img data-box=\"0\">",
        "<img data-box=\"0\" data-natural=\"12\">",
        "<img data-box=\"0\" data-natural=\"1x2\">",
        "<img data-box=\"0\" data-natural=\"1x2\" src=\"bad\">",
        "<img data-box=\"0\" data-natural=\"0x2\" src=\"\">",
        "<img data-box=\"0\" data-natural=\"1x65536\" src=\"\">",
    ] {
        let result = spelling(s);
        let mut t = crate::Tree::default();
        if let Ok(doc) = &result {
            t.push(doc, 0);
        }
        println!(
            "{}",
            serde_json::json!([
                "html",
                s,
                result.err().unwrap_or_default(),
                t.nodes,
                t.props,
                t.text
            ])
        );
    }
}
