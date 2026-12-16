// Compare typed values against the stock public API before installing the adapter.
use exact_scene::{Item, Node, Side, Tables, TextColour};
use exact_session::resolved;
mod k {
    include!(env!("LAUNCH_ABI"));
}

fn main() {
    let mut seed = 43u64;
    let mut word = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as u32
    };
    let mut scene = Tables::default();
    for node in 1..=3 {
        scene.items.push(Item {
            node: Node {
                node,
                ..Node::default()
            },
            children: vec![],
        });
    }
    let mut data = [k::SesLaunchItem::default(); 3];
    let mut output = [0; 400];
    let mut counts = [0u32; 3];
    for i in 0..1_000_000 {
        let light = word();
        let key = if i % 7 == 0 { (1u64 << 32) + 1 } else { 1 };
        let colours = TextColour::of_mut(&mut scene.sides);
        colours.clear();
        colours.insert(
            key,
            (
                TextColour {
                    node: 1,
                    light,
                    dark: 77,
                },
                String::new(),
            ),
        );
        let rows = [k::SesLaunchColour { key, light }];
        let children = [9, 2, if i % 11 == 0 { 2 } else { 3 }];
        let n = (word() % 4) as usize;
        scene.items[0].children.clear();
        scene.items[0].children.extend_from_slice(&children[..n]);
        for (item, d) in scene.items.iter_mut().zip(&mut data) {
            item.node.y = f32::from_bits(word());
            item.node.height = f32::from_bits(word());
            *d = k::SesLaunchItem {
                node: item.node.node,
                y: item.node.y.to_bits(),
                height: item.node.height.to_bits(),
                first: 0,
                count: item.children.len() as u32,
            };
        }
        let property = match i % 8 {
            0 => "text_color",
            1 => "",
            2 => "row_gap\0",
            3 => "α\nδ",
            _ => "row_gap",
        };
        let expected = resolved(&scene, 1, property);
        let code = k::ses_launch_resolved(
            1,
            property.as_bytes(),
            &data,
            &children[..n],
            &rows,
            &mut output,
        )
        .unwrap();
        let (sign, bytes) = match &expected {
            Ok(None) => {
                counts[0] += 1;
                (0, "")
            }
            Ok(Some(s)) => {
                counts[1] += 1;
                (1, s.as_str())
            }
            Err(s) => {
                counts[2] += 1;
                (-1, s.as_str())
            }
        };
        assert_eq!(code, sign * (bytes.len() as i64), "{i} {data:?} {property}");
        assert_eq!(
            &output[..bytes.len()],
            bytes.as_bytes(),
            "{i} {data:?} {property}"
        );
    }
    println!("{} {} {}", counts[0], counts[1], counts[2]);
}
