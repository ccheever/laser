fn ordered(n: &document::Node, d: i32, tape: &mut Vec<i32>) {
    use document::Element::*;
    let (tag, w, h) = match n.element {
        Div => (0, 0, 0),
        Span => (1, 0, 0),
        Button => (2, 0, 0),
        Image([w, h]) => (3, w.get().into(), h.get().into()),
        Svg(None) => (4, -1, -1),
        Svg(Some([w, h])) => (4, w.into(), h.into()),
        EmptyImage => (5, 0, 0),
    };
    tape.extend([d, tag, w, h, n.text.len() as i32]);
    tape.extend(n.text.bytes().map(i32::from));
    for p in &n.properties {
        let mut extra = Vec::new();
        let [k, t, a, b, _, count] = pack(p, &mut extra);
        tape.extend([k, t, a, b, count]);
        tape.extend(extra);
    }
    tape.push(-1);
    for child in &n.children {
        ordered(child, d + 1, tape);
    }
}

fn refusal(node: &document::Node) -> i32 {
    match generate::probe_refusal(node) {
        None => 0,
        Some("button-content-layout") => 1,
        Some("button-text-font") => 2,
        Some("line-clamp") => 3,
        Some("line-clamp-visible") => 4,
        Some("webkit-box") => 5,
        Some("float-after-inline") => 6,
        Some(x) => panic!("unexpected {x}"),
    }
}
