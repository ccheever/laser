// Independent projection to the lead's exchange columns. Use the original
// declaration ordinals and layout enums without going through tape tags.
fn exchange(name: &str, root: &Node) -> Vec<u32> {
    fn add(
        node: &Node,
        nodes: &mut Vec<u32>,
        children: &mut Vec<u32>,
        props: &mut Vec<u32>,
        text: &mut Vec<u8>,
    ) -> u32 {
        let index = nodes.len() as u32 / 11;
        let offset = children.len();
        let element = match node.element {
            Element::Div => 0,
            Element::Span => 1,
            _ => panic!(),
        };
        nodes.extend([
            node.reduction_id as u32,
            element,
            0,
            0,
            0,
            props.len() as u32 / 6,
            node.properties.len() as u32,
            text.len() as u32,
            node.text.len() as u32,
            offset as u32,
            node.children.len() as u32,
        ]);
        text.extend(node.text.bytes());
        for p in &node.properties {
            let (tag, a) = match *p {
                P::Display(v) => (v as u32, 0),
                P::Position(v) => (v as u32, 0),
                P::Direction(v) => (v as u32, 0),
                P::Width(Size::Px(v)) | P::Height(Size::Px(v)) => (1, v as u32),
                P::Width(Size::Units(v)) => (2, v as u32),
                P::MarginTop(Length::Px(v))
                | P::MarginRight(Length::Px(v))
                | P::MarginLeft(Length::Px(v))
                | P::MarginBottom(Length::Px(v))
                | P::Top(Length::Px(v))
                | P::Left(Length::Px(v)) => (1, v as u32),
                P::PaddingTop(Extent::Units(v)) | P::PaddingRight(Extent::Units(v)) => {
                    (1, v as u32)
                }
                P::PaddingTop(Extent::Px(v))
                | P::PaddingRight(Extent::Px(v))
                | P::PaddingBottom(Extent::Px(v))
                | P::PaddingLeft(Extent::Px(v)) => (0, v as u32),
                P::BorderTop(Border(v))
                | P::BorderRight(Border(v))
                | P::BorderBottom(Border(v))
                | P::BorderLeft(Border(v)) => (0, v as u32),
                P::Float(v) => (v as u32, 0),
                P::LineHeight(v) | P::FontSize(v) => (0, v as u32),
                P::WhiteSpace(v) => (v as u32, 0),
                P::TextAlign(v) => (v as u32, 0),
                P::OverflowWrap(v) => (v as u32, 0),
                P::WordBreak(v) => (v as u32, 0),
                P::VerticalAlign(v) => match v {
                    Vertical::Baseline => (0, 0),
                    Vertical::Sub => (1, 0),
                    Vertical::Super => (2, 0),
                    Vertical::Top => (3, 0),
                    Vertical::TextTop => (4, 0),
                    Vertical::Middle => (5, 0),
                    Vertical::Bottom => (6, 0),
                    Vertical::TextBottom => (7, 0),
                    Vertical::Offset(v) => (8, v as u32),
                    Vertical::Percent(v) => (9, v as u32),
                },
                _ => panic!("unmapped {p:?}"),
            };
            props.extend([p.kind() as u32, tag, a, 0, 0, 0]);
        }
        children.resize(offset + node.children.len(), 0);
        for (i, child) in node.children.iter().enumerate() {
            let id = add(child, nodes, children, props, text);
            children[offset + i] = id;
        }
        index
    }
    let (mut nodes, mut children, mut props, mut text) =
        (Vec::new(), Vec::new(), Vec::new(), name.as_bytes().to_vec());
    let id = add(root, &mut nodes, &mut children, &mut props, &mut text);
    let mut result = vec![
        nodes.len() as u32 / 11,
        children.len() as u32,
        props.len() as u32 / 6,
        0,
        text.len() as u32,
        0,
        name.len() as u32,
        id,
    ];
    result.extend(nodes);
    result.extend(children);
    result.extend(props);
    result.extend(text.into_iter().map(u32::from));
    result
}
