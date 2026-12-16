use exact_painted::{Accessible, Clip, Drawing, Read};
mod lines {
    include!(concat!(env!("EXACT_ORACLE"), "/adapter/lines.rs"));
}
mod k {
    include!(env!("LANE_ABI"));
}
mod projection {
    include!(concat!(env!("EXACT_ORACLE"), "/harvest.rs"));
    include!(concat!(env!("EXACT_ORACLE"), "/geometry.rs"));

    fn stack(t: &mut Tables, node: u32, rank: i64) {
        t.sides.stacking.insert(
            node.into(),
            (
                PaintOrder {
                    node,
                    rank,
                    isolated: 0,
                    policy: 0,
                },
                String::new(),
            ),
        );
    }
    fn sample(i: u32, mut x: u32, label: &str) -> Tables {
        use exact_scene::{Entry, Presentation};
        let mut next = || {
            x = x.wrapping_mul(22695477).wrapping_add(1);
            x
        };
        let edge = |v: u32| {
            if i % 2 == 0 {
                return (v as i32 % 64) as f32;
            }
            match (v >> 24) % 12 {
                0 => -0.,
                1 => 0.,
                2 => f32::MAX,
                3 => -f32::MAX,
                4 => f32::from_bits(1),
                5 => f32::INFINITY,
                6 => f32::NEG_INFINITY,
                7 => f32::NAN,
                _ => f32::from_bits(v),
            }
        };
        let mut t = clipped(edge(next()), i % 3 == 0);
        let last = 4 + next() % 6;
        for node in 4..=last {
            t.items[0].children.push(node);
            t.items.push(item(node, Kind::Box, vec![]));
        }
        if i % 7 == 0 {
            let n = &mut t.items[1].node;
            n.kind = Kind::Button as u32;
            n.flags = Kind::Button.flags();
        }
        if i % 5 == 0 {
            for (visit, node, order) in [(1, 2, 0), (2, 4, 1)] {
                let e = Entry::new(visit, node, 1, order, Presentation::Push as u32, 0, 0, 0);
                t.sides.entries.insert(visit, (e, format!("/{visit}")));
            }
        }
        for node in 1..=last {
            let rank = match next() >> 28 {
                0 => i64::MIN,
                1 => i64::MAX,
                _ => i64::from(next() as i32 % 3),
            };
            stack(&mut t, node, rank);
            let n = &mut t.items[(node - 1) as usize].node;
            n.x = edge(next());
            n.y = edge(next());
            if i % 11 == 0 {
                n.width = edge(next());
                n.height = edge(next());
            }
        }
        t.sides.texts.get_mut(&3).unwrap().1 = label.into();
        if let Some((font, _)) = t.sides.fonts.get_mut(&3) {
            font.size = if i % 39 == 0 {
                f32::from_bits(u32::MAX)
            } else {
                edge(next())
            };
        }
        for (clip, _) in t.sides.clips.values_mut() {
            clip.y = edge(next());
            clip.width = edge(next());
            clip.height = edge(next());
        }
        t
    }

    fn word(b: &[u8], p: usize) -> usize {
        u32::from_le_bytes(b[p..p + 4].try_into().unwrap()) as usize
    }
    // Arithmetic NaNs are compared by class only at frame and clip offsets.
    // This keeps signed zeros, tags, lengths, strings and refusals exact.
    fn normalize(b: &mut [u8], n: usize, full: bool) {
        fn rect(b: &mut [u8]) {
            for f in b.chunks_exact_mut(4) {
                if f32::from_le_bytes((&*f).try_into().unwrap()).is_nan() {
                    f.copy_from_slice(&f32::NAN.to_le_bytes());
                }
            }
        }
        let mut p = 0;
        for _ in 0..n {
            rect(&mut b[p + 28..p + 44]);
            p += 48 + word(b, p + 44);
        }
        if full {
            p += 4 + 4 * word(b, p);
            p += 4 + 8 * word(b, p);
            while p < b.len() {
                rect(&mut b[p + 4..p + 20]);
                if word(b, p + 44) == 2 {
                    rect(&mut b[p + 48..p + 64]);
                    p += 16;
                }
                let len = word(b, p + 48);
                p += 52;
                if len != u32::MAX as usize {
                    p += len;
                }
            }
        }
        assert_eq!(p, b.len());
    }

    pub fn wide() {
        use std::time::Instant;
        for n in [1000u32, 4000, 16000] {
            let mut t = Tables {
                roots: vec![1],
                items: vec![item(1, Kind::Box, (2..=n + 1).collect())],
                ..Tables::default()
            };
            for node in 2..=n + 1 {
                t.items.push(item(node, Kind::Box, vec![]));
                stack(&mut t, node, -i64::from(node / 3));
            }
            let mut producer = Producer::new(1, 1).unwrap();
            producer.walked(t).unwrap();
            let s = producer.snapshot();
            let (rows, pool) = wire::input(s);
            let mut dst = vec![0; 256 * (n as usize + 1)];
            let start = Instant::now();
            let result = exact_painted::read(s).unwrap();
            let rust = start.elapsed().as_nanos();
            let start = Instant::now();
            let len = super::k::painted_read(s.header.revision, true, &rows, &pool, &[], &mut dst)
                .unwrap();
            let k = start.elapsed().as_nanos();
            let expected = encode(&result);
            assert_eq!(len, expected.len() as i64);
            assert!(dst[..len as usize] == expected, "wide {n}");
            eprintln!("wide {n} {rust} {k}");
        }
    }
    pub fn compare(i: u32, x: u32, label: &str, dst: &mut [u8]) {
        use exact_scene::{Item, Kind, Node, Producer, Tables, Text};
        let mut producer = Producer::new(1, 1).unwrap();
        if i % 8 != 0 {
            producer.walked(sample(i, x, label)).unwrap();
        } else if i % 127 != 0 {
            let id = i + 1;
            let kind = match x % 4 {
                0 => Kind::Box,
                1 => Kind::Button,
                2 => Kind::Pressable,
                _ => Kind::Text,
            };
            let item = Item {
                node: Node {
                    node: id,
                    generation: 1,
                    kind: kind as u32,
                    flags: kind.flags(),
                    x: (x as i32) as f32,
                    y: -0.,
                    width: 30.,
                    height: 12.,
                    ..Node::default()
                },
                children: vec![],
            };
            let mut tables = Tables {
                roots: vec![id],
                items: vec![item],
                ..Tables::default()
            };
            if i % 5 != 0 {
                tables.sides.texts.insert(
                    id.into(),
                    (
                        Text {
                            node: id,
                            ..Text::default()
                        },
                        label.into(),
                    ),
                );
            }
            producer.walked(tables).unwrap();
        }
        let s = producer.snapshot();
        let (rows, pool) = wire::input(s);
        for full in [true, false] {
            let mut want = if full {
                exact_painted::read(s)
                    .as_ref()
                    .map(encode)
                    .map_err(Clone::clone)
            } else {
                exact_painted::read_accessibility(s).map(|forest| {
                    let mut buf = vec![];
                    tree(&mut buf, &forest, u32::MAX);
                    buf
                })
            };
            let n =
                super::k::painted_read(s.header.revision, full, &rows, &pool, &[], dst).unwrap();
            assert_ne!(n, -1, "short output {i}");
            let mut got = if n < 0 {
                Err(std::str::from_utf8(&dst[..(-2 - n) as usize])
                    .unwrap()
                    .to_owned())
            } else {
                Ok(dst[..n as usize].to_vec())
            };
            for output in [&mut got, &mut want] {
                if let Ok(b) = output {
                    normalize(b, rows.len() / 100, full);
                }
            }
            assert_eq!(got, want, "{i} full={full} {rows:?} {pool:?}");
        }
    }
}
fn main() {
    projection::wide();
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
        projection::compare(i, x, &text, &mut dst);
        count += 1;
    }
    for key in [
        "read",
        "read_accessibility",
        "accessibility_text",
        "display_text",
        "require_clips",
    ] {
        println!("{key} {count}")
    }
}
