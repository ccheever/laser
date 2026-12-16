use exact_scene::{Item, Node, Side, Tables, TextColour};
use serde_json::json;

fn main() {
    for (y, h, z) in [
        (1.25f32, 3.5f32, 10.0f32),
        (7.0, 1.0, -2.0),
        (1.0, 1.0, 2.0),
        (0.0, 0.0, -0.0),
        (f32::MAX, 0.0, 0.0),
        (0.0, 0.0, f32::from_bits(1)),
    ] {
        let mut t = Tables::default();
        let item = |node, y, height, children| Item {
            node: Node {
                node,
                y,
                height,
                ..Default::default()
            },
            children,
        };
        t.items = vec![
            item(1, 0., 0., vec![19, 2, 23, 3]),
            item(2, y, h, vec![3]),
            item(3, z, 0., vec![]),
        ];
        for (node, light) in [(1, 0x102abcdf), (3, 0), (4, u32::MAX)] {
            TextColour::of_mut(&mut t.sides).insert(
                node as u64,
                (
                    TextColour {
                        node,
                        light,
                        dark: 42,
                    },
                    String::new(),
                ),
            );
        }
        for (node, p) in [
            (1, "row_gap"),
            (2, "row_gap"),
            (9, "row_gap"),
            (1, "text_color"),
            (2, "text_color"),
            (3, "text_color"),
            (4, "text_color"),
            (1, "unknown"),
            (1, "TEXT_COLOR"),
            (1, "δ"),
        ] {
            if (y, h, z) != (1.25, 3.5, 10.) && (node != 1 || p != "row_gap") {
                continue;
            }
            let result = exact_session::resolved(&t, node, p);
            println!(
                "{}",
                json!([
                    "scene",
                    node,
                    p,
                    y.to_bits(),
                    h.to_bits(),
                    z.to_bits(),
                    result
                ])
            );
        }
    }
}
