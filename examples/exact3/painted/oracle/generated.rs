use exact_painted::{Accessible, Clip, Drawing, Read};
mod lines {
    include!(concat!(env!("EXACT_ORACLE"), "/adapter/lines.rs"));
}
mod k {
    include!(env!("LANE_ABI"));
}
fn main() {
    let mut x = 0x7f0097abu32;
    let mut count = 0;
    let roles: Vec<_> = (0..).map_while(exact_scene::Role::of).collect();
    let mut dst = vec![0; 65536];
    for i in 0..1_000_000u32 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let ch = char::from_u32(x % 0x110000).unwrap_or('\0');
        let text = match i % 16 {
            0 => "".into(),
            1 => "\r\t\"\\\n\0\u{301}".into(),
            _ => format!("{i}{ch}"),
        };
        let f = f32::from_bits(x);
        let frame = (f, -0., 1., 2.);
        let node = Accessible {
            node: x,
            role: roles[i as usize % roles.len()],
            level: (i & 1 != 0).then_some(x),
            name: text.clone(),
            platform_name: i & 2 != 0,
            frame,
            takes_input: i & 4 != 0,
            reachable: i & 8 != 0,
            children: vec![],
        };
        let mut read = Read {
            revision: i as u64,
            accessibility: vec![node.clone()],
            display: vec![],
            owned: vec![],
            covered: vec![],
        };
        if i % 13 == 0 {
            read.accessibility[0].children.push(node)
        }
        let mut tags = vec![];
        for j in 0..(x % 4) {
            let tag = ((x >> (4 * j + 2)) % 3) as u8;
            let clip = match tag {
                0 => Clip::Unspecified,
                1 => Clip::Unclipped,
                _ => Clip::Rectangle(frame),
            };
            tags.push(tag);
            read.display.push(Drawing {
                node: x,
                rectangle: frame,
                paint: None,
                font: None,
                colour: None,
                heading: None,
                text: Some(text.clone()),
                drawn_by_role: None,
                clip,
            });
        }
        let msg = read.require_clips().err().unwrap_or_default();
        let len = k::painted_require(&tags, &mut dst).unwrap();
        assert_eq!(&dst[..len as usize], msg.as_bytes(), "{i} {tags:?}");
        for tree in [false, true] {
            let wire = lines::pack(&read, tree);
            let n = k::painted_text(tree, &wire, &mut dst).unwrap();
            let want = if tree {
                read.accessibility_text()
            } else {
                read.display_text()
            };
            assert!(n >= 0, "{i} {wire:?}");
            assert_eq!(
                std::str::from_utf8(&dst[..n as usize]).unwrap(),
                want,
                "{i} {wire:?}"
            );
        }
        count += 1;
    }
    for key in ["accessibility_text", "display_text", "require_clips"] {
        println!("{key} {count}")
    }
}
