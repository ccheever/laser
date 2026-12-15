fn main() {
    use document::{Element, Node};
    use property::{Length, Property as P, Size};
    let show = |n: Node| {
        let mut t = Tree::default();
        t.push(&n, 0);
        println!(
            "{}",
            serde_json::json!([
                t.nodes,
                t.props,
                t.extra,
                t.text,
                n.html(),
                n.browser_html(),
                n.browser_html_as(true),
                n.properties
                    .iter()
                    .map(|p| {
                        let f = p.accepted_by_pinned_browser() as u32
                            + 2 * p.requires_layout_context() as u32
                            + 4 * p.has_engine_projection() as u32
                            + 8 * p.percentage().is_some() as u32
                            + 16 * p.inexact_percent() as u32;
                        let mut track = vec![];
                        let simpler: Vec<_> = p
                            .simpler()
                            .iter()
                            .flat_map(|q| pack(q, &mut track))
                            .collect();
                        serde_json::json!([f, simpler, track])
                    })
                    .collect::<Vec<_>>()
            ])
        );
    };
    for p in P::samples() {
        show(Node::default().with(p));
    }
    show(document::control_document());
    show(document::viewport());
    for e in [property::Extent::Px(1), property::Extent::Percent(17)] {
        let t = property::Template::tracks(vec![property::Track::Breadth(
            property::Breadth::length(e),
        )]);
        show(Node::default().with(P::GridColumns(t)));
    }
    for a in [0, 1, 2, 3, 4, 5, 6, 7, 65535] {
        show(
            Node::default()
                .with(P::Width(Size::Px(a)))
                .with(P::Height(Size::Units(a)))
                .with(P::BorderTop(property::Border(a)))
                .with(P::FlexGrow(property::Factor(a)))
                .with(P::AspectRatio(property::Ratio::new(a.max(1), 1)))
                .with(P::Order(-i32::from(a))),
        );
    }
    show(Node::default().with(P::Order(i32::MIN)));
    show(Node::default().with(P::Order(i32::MAX)));
    for e in [
        Element::Span,
        Element::Button,
        Element::image(1, 65535),
        Element::Svg(None),
        Element::Svg(Some([200, 0])),
        Element::EmptyImage,
    ] {
        let text = if e.pixels().is_none() {
            "<&\t\n\"é>漢\r"
        } else {
            ""
        };
        show(Node {
            element: e,
            text: text.into(),
            ..Node::default()
        });
    }
    for i in [-32768, -1025, -64, -63, -1, 0, 1, 16, 32, 64, 1023, 32767] {
        show(
            Node::default()
                .with(P::MarginRight(Length::Units(i)))
                .with(P::Top(Length::Percent(i)))
                .with(P::Width(Size::Units(i as u16))),
        );
    }
    for seed in [
        0, 1, 2, 3, 4, 5, 6000, 7000, 8000, 9000, 10000, 11000, 12000, 13000, 14000, 15000, 16000,
        17000, 18000,
    ] {
        show(generate::generate(seed));
    }
}
