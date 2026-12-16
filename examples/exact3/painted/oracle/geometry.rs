// Construct scenes through the stock Producer, including signed stacking ranks.
use exact_scene::{ClipRect, Font, Heading, Item, Kind, Node, PaintOrder, Producer, Tables, Text};

fn item(node: u32, kind: Kind, children: Vec<u32>) -> Item {
    Item {
        node: Node {
            node,
            generation: 1,
            kind: kind as u32,
            flags: kind.flags(),
            width: if node == 1 { 100. } else { 10. },
            height: 10.,
            ..Node::default()
        },
        children,
    }
}

fn clipped(x: f32, both: bool) -> Tables {
    let mut t = Tables {
        roots: vec![1],
        items: vec![
            item(1, Kind::Box, vec![2]),
            item(2, Kind::Box, vec![3]),
            item(3, Kind::Text, vec![]),
        ],
        ..Tables::default()
    };
    for (node, offset, size) in [(1, 0., 20.), (2, x, 10.)] {
        t.sides.clips.insert(
            node.into(),
            (
                ClipRect {
                    node,
                    x: offset,
                    y: 0.,
                    width: size,
                    height: size,
                },
                String::new(),
            ),
        );
    }
    t.sides.texts.insert(
        3,
        (
            Text {
                node: 3,
                ..Text::default()
            },
            "hi".into(),
        ),
    );
    if both {
        t.sides
            .fonts
            .insert(3, (Font { node: 3, size: 14. }, String::new()));
        t.sides.headings.insert(
            3,
            (
                Heading {
                    node: 3,
                    level: 2,
                    size: 20.,
                    weight: 600,
                },
                String::new(),
            ),
        );
    }
    t
}
