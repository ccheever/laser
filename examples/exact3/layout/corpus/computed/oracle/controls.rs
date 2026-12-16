use crate::geometry::{Frame, Frames};
struct Captured {
    frames: Vec<Frames>,
    documents: Vec<Node>,
}
impl Captured {
    fn capture(&mut self, docs: &[&Node]) -> Result<Vec<Frames>, String> {
        self.documents = docs.iter().map(|d| (*d).clone()).collect();
        Ok(self.frames.clone())
    }
}
fn encode(node: &Node) -> Vec<i32> {
    let mut dst = vec![];
    for (depth, n) in std::iter::once(node)
        .chain(node.children.iter())
        .enumerate()
    {
        dst.extend([
            depth as i32,
            match n.element {
                crate::document::Element::Div => 0,
                _ => unreachable!(),
            },
            0,
            0,
            n.text.len() as i32,
        ]);
        for prop in &n.properties {
            let mut payload = Vec::new();
            let [k, t, a, b, _, len] = packed::pack(prop, &mut payload);
            dst.extend([k, t, a, b, len]);
            dst.extend(payload);
        }
        dst.push(-1);
    }
    dst
}
fn record_controls() {
    use serde_json::json;
    for property in Property::samples() {
        let doc = declared(&property);
        println!("{}", json!(["declared", encode(&doc)]));
    }
    for dir in [Direction::Ltr, Direction::Rtl] {
        for cross in [false, true] {
            for e in [-64, -33, -32, -31, -1, 0, 1, 31, 32, 33, 64] {
                println!(
                    "{}",
                    json!([
                        "control",
                        true,
                        dir as u32,
                        e,
                        cross,
                        encode(&threshold(e, cross, dir))
                    ])
                );
            }
        }
    }
    let mut fixture = Captured {
        frames: vec![],
        documents: vec![],
    };
    let mut tape = Vec::new();
    let mut rules = Vec::new();
    for i in 0i32..32 {
        let rect = [i * 6 - 15, 200, 6400, 3200];
        let child = [
            rect[0] - if i % 3 == 0 { 33 } else { 0 },
            200 - if i % 4 == 0 { 31 } else { 32 },
            9600,
            5120,
        ];
        let scroll = [if i % 3 == 0 { 149 } else { 150 }, 80];
        tape.extend(rect);
        tape.extend(child);
        tape.extend(scroll);
        fixture.frames.push(vec![
            Some(Frame::new(rect, scroll, None)),
            Some(Frame::new(child, [0; 2], None)),
        ]);
    }
    let rtl = |s: &exact_layout::BoxStyle| (s.writing.direction == Direction::Rtl, false);
    let hidden = |s: &exact_layout::BoxStyle| {
        let mut b = s.clone();
        b.overflow = [exact_layout::Overflow::Hidden; 2];
        crate::engine::overflow_directions(&b)
    };
    let callbacks: [fn(&exact_layout::BoxStyle) -> (bool, bool); 3] =
        [crate::engine::overflow_directions, rtl, hidden];
    for (mode, rule) in callbacks.into_iter().enumerate() {
        let results = record_direction(&mut fixture, rule);
        rules.clear();
        for (i, d) in fixture.documents.iter().enumerate() {
            if mode == 0 {
                println!("{}", json!(["control", false, i, 0, false, encode(d)]));
            }
            let (style, _) = d.computed(Default::default(), &TextStyle::default(), Display::Block);
            let (x, y) = rule(&style);
            rules.push(x as u32 + 2 * y as u32);
        }
        println!("{}", json!(["direction", mode, tape, rules, results]));
    }
}
