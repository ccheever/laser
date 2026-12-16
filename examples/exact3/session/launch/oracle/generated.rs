// Compare typed values against the stock public API before installing the adapter.
use exact_scene::{Item, Node, Side, Tables, TextColour};
use exact_session::resolved;
mod k {
    include!(env!("LAUNCH_ABI"));
}

mod projected {
    use super::{k, Side, Tables, TextColour};
    use exact_session::api;
    include!(env!("LAUNCH_VIEW"));
    include!(env!("LAUNCH_CLOSE"));
}
fn main() {
    let limit: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let special = [
        0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc00001, 0x7f800001, 1, 0x80000001, 0x7f7fffff,
        0xff7fffff,
    ];
    let mut compared = 0;
    let mut nans = 0;
    for size in [65535, 65536, 65537, 1048576] {
        let name = "a".repeat(size - 1) + "δ";
        let end = exact_session::api::Ended {
            store_close: Some(name.clone()),
            unstored_replies: 1,
            ..Default::default()
        };
        assert_eq!(
            projected::after_close(Ok(5), Ok(end.clone())),
            exact_session::after_close(Ok(5), Ok(end))
        );
        let scene = Tables::default();
        assert_eq!(
            projected::resolved(&scene, 1, &name),
            resolved(&scene, 1, &name)
        );
    }
    let mut names = String::new();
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
    let mut ended = 0;
    for i in 0..limit {
        let edge = (i as usize) < special.len() * 6;
        let light = word();
        let key = if i % 7 == 0 { (1u64 << 32) + 1 } else { 1 };
        let colours = TextColour::of_mut(&mut scene.sides);
        colours.clear();
        colours.insert(
            key,
            (
                TextColour {
                    node: 1,
                    light: !light,
                    dark: 77,
                },
                String::new(),
            ),
        );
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
        let rows = [
            k::SesLaunchColour { key, light: !light },
            k::SesLaunchColour { key, light },
        ];
        let children = [9, 2, if !edge && i % 11 == 0 { 2 } else { 3 }];
        let n = if edge { 3 } else { (word() % 4) as usize };
        scene.items[0].children.clear();
        scene.items[0].children.extend_from_slice(&children[..n]);
        for (j, (item, d)) in scene.items.iter_mut().zip(&mut data).enumerate() {
            item.node.y = f32::from_bits(word());
            item.node.height = f32::from_bits(word());
            if edge && i as usize % 6 / 2 == j {
                let bits = special[i as usize / 6];
                let field = if i % 2 == 0 {
                    &mut item.node.y
                } else {
                    &mut item.node.height
                };
                *field = f32::from_bits(bits);
                assert_eq!(field.to_bits(), bits);
            }
            *d = k::SesLaunchItem {
                node: item.node.node,
                y: item.node.y.to_bits(),
                height: item.node.height.to_bits(),
                first: 0,
                count: item.children.len() as u32,
            };
        }
        let property = match if edge { 7 } else { i % 10 } {
            0 => "text_color",
            1 => "",
            2 => "row_gap\0",
            3 => "α\nδ",
            4 => {
                names.clear();
                for _ in 0..word() % 40 {
                    names.push(char::from_u32(word() % 0x110000).unwrap_or('\0'));
                }
                &names
            }
            _ => "row_gap",
        };
        let count = |x: u32| if i % 2 == 0 { 0 } else { x as usize };
        let a = count(word());
        let b = count(word());
        let end = exact_session::api::Ended {
            unsaved: a + b + count(word()),
            refused: a,
            unconfirmed: b,
            within_ms: word() as u64,
            unstored_replies: (word() % 4) as usize,
            store_close: if i % 5 == 0 {
                None
            } else {
                Some(property.to_string())
            },
        };
        let run = (i % 47 != 0).then_some(37).ok_or_else(|| "run".to_owned());
        let closed = (i % 43 != 0)
            .then_some(end)
            .ok_or_else(|| "close".to_owned());
        let baseline = exact_session::after_close(run.clone(), closed.clone());
        assert_eq!(
            projected::after_close(run, closed.clone()),
            baseline,
            "{i} {closed:?}"
        );
        ended += 1;
        let expected = resolved(&scene, 1, property);
        assert_eq!(
            projected::resolved(&scene, 1, property),
            expected,
            "{i} {data:?} {property:?}"
        );
        if property == "row_gap" && n == 3 {
            let b = data[children[2] as usize - 1];
            let mut v = k::SesLaunchView {
                op: 3,
                node: b.node,
                have: 1,
                y: data[1].y,
                height: data[1].height,
                ..Default::default()
            };
            k::ses_launch_view(
                &mut v,
                b"row_gap",
                true,
                b.node as u64,
                b.y,
                b.height,
                &mut output,
            )
            .unwrap();
            let gap =
                f32::from_bits(b.y) - (f32::from_bits(data[1].y) + f32::from_bits(data[1].height));
            if gap.is_nan() {
                assert!(f32::from_bits(v.bits).is_nan(), "{i} {data:?}");
                nans += 1;
            } else {
                assert_eq!(v.bits, gap.to_bits(), "{i} {data:?}");
            }
            compared += 1;
        }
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
    println!(
        "{} {} {} {} {} {} {}",
        counts[0],
        counts[1],
        counts[2],
        compared,
        special.len() * 6,
        ended,
        nans
    );
}
