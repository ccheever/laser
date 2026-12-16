fn snapshot_events(nodes: &[Node], events: &mut Vec<u8>) {
    for node in nodes {
        match node {
            Node::Element {tag, attrs, positional, children, ..} => {
                events.push(u8::from(tag == "time") | (u8::from(!positional.is_empty()) << 1)
                    | (u8::from(attrs.iter().any(|a| a.name == "text")) << 2)
                    | (u8::from(attrs.iter().any(|a| a.name == "href")) << 3));
                snapshot_events(children, events);
            }
            Node::When {then, otherwise, ..} | Node::Match {some: (_, then), none: otherwise, ..} => {
                events.push(16);
                snapshot_events(then, events);
                events.push(18);
                snapshot_events(otherwise, events);
            }
            Node::Each {list, body, ..} => {
                events.push(17);
                let length=match list {
                    Expr::List(items, _) => u32::try_from(items.len()).unwrap(),
                    _ => u32::MAX,
                };
                events.extend(length.to_le_bytes());
                snapshot_events(body, events);
            }
            _ => continue,
        }
        events.push(20);
    }
}
