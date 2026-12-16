// Seeded differential corpus against the unmodified crate, before overlay.
use exact_game_core::{
    authoring::{Description, Form, Member, Node},
    data, LookPart,
};
#[path = "adapter/pack.rs"]
mod pack;
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("CONTENT_ABI"));
}
mod styles {
    use exact_game_core::*;
    #[derive(Clone, Copy, Data)]
    pub struct Style(pub u32);
    authored! { Listed {params:[],tables:[],looks:[Style => &["a","b"]]} }
    pub fn read(p: &LookPart, description: u64) -> Result<u64, String> {
        p.read::<Listed>(description)
            .map(|v| v.work().1)
            .map_err(|e| e.data.code.to_string())
    }
}
const SEED: u64 = 0x81d0_da73_91fc_309b;
struct Draw(u64);
impl Draw {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}
fn schema() -> Description {
    let member = |node, tag, name: &str| Member {
        node,
        tag,
        name: name.into(),
        ..Default::default()
    };
    let mut nodes: Vec<_> = (0..=11).map(Node::Leaf).collect();
    nodes.extend([
        Node::Str(None),
        Node::Enum(
            55,
            vec![],
            vec![
                member(12, 1, "text"),
                member(8, 42, "id"),
                member(0, 255, "flag"),
            ],
        ),
        Node::Option(13),
        Node::Seq {
            item: 14,
            cap: None,
        },
        Node::Array { item: 15, n: 2 },
        Node::Record(
            44,
            vec![],
            Form::Named,
            vec![member(16, 0, "rows"), member(0, 1, "end")],
        ),
        Node::Option(18),
        Node::Record(2, vec![], Form::Positional, vec![member(8, 0, "n")]),
    ]);
    for node in [19, 4, 9, 10] {
        nodes.push(Node::Hint {
            node,
            extent: Some([-15.25, 99.5]),
            step: None,
            group: String::new(),
            kind: String::new(),
        });
    }
    for (node, extent) in [
        (7, [0., 3e9]),
        (9, [f64::NEG_INFINITY, f64::INFINITY]),
        (10, [f64::NEG_INFINITY, f64::INFINITY]),
    ] {
        nodes.push(Node::Hint {
            node,
            extent: Some(extent),
            step: None,
            group: String::new(),
            kind: String::new(),
        });
    }
    for form in [Form::Named, Form::Positional] {
        let node = nodes.len() as u32;
        nodes.push(Node::Record(1, vec![], form, vec![member(1, 0, "x")]));
        nodes.push(Node::Hint {
            node,
            extent: Some([0., 1.]),
            step: None,
            group: String::new(),
            kind: String::new(),
        });
    }
    Description {
        format: 2,
        hz: 60,
        chance: 0,
        lists: vec![],
        columns: vec![],
        tools: vec![],
        assets: vec![],
        nodes,
    }
}
fn text(x: u64) -> Vec<u8> {
    match x % 8 {
        0 => Vec::new(),
        1 => vec![x as u8],
        2 => "\0\n€🌍\r".as_bytes().to_vec(),
        3 => vec![0xed, 0xa0, 0x80],
        4 => vec![0xf4, 0x90, 0x80, 0x80],
        _ => format!("key{x}").into_bytes(),
    }
}
fn counted(v: &mut Vec<u8>, b: &[u8]) {
    v.extend((b.len() as u32).to_le_bytes());
    v.extend(b);
}
fn compose(root: u32, v: &mut Vec<u8>, x: u64) {
    match root {
        0..=10 => v.extend(&x.to_le_bytes()[..[1, 1, 2, 4, 8, 1, 2, 4, 8, 4, 8][root as usize]]),
        12 => counted(v, &text(x)),
        13 => {
            let tag = [1u32, 42, 255, x as u8 as u32][(x % 4) as usize];
            v.extend(tag.to_le_bytes());
            compose(
                match tag {
                    1 => 12,
                    42 => 8,
                    _ => 0,
                },
                v,
                x >> 8,
            )
        }
        14 => {
            v.push((x % 2) as u8);
            if x % 2 == 1 {
                compose(13, v, x >> 1)
            }
        }
        15 => {
            let n = x as u32 % 4;
            v.extend(n.to_le_bytes());
            for i in 0..n {
                compose(14, v, x.rotate_right(3 + i * 8))
            }
        }
        16 => {
            compose(15, v, x);
            compose(15, v, x.rotate_left(11))
        }
        17 => {
            compose(16, v, x);
            v.push((x % 2) as u8)
        }
        18 => v.extend([1; 30]),
        19..=21 | 23 => v.extend(x.to_le_bytes()),
        22 => v.extend((x as u32).to_le_bytes()),
        24 => v.extend([i32::MIN, i32::MAX, x as i32][x as usize % 3].to_le_bytes()),
        25 => v.extend(
            [f32::NEG_INFINITY, f32::INFINITY, f32::from_bits(x as u32)][x as usize % 3]
                .to_le_bytes(),
        ),
        26 => v.extend(
            [f64::NEG_INFINITY, f64::INFINITY, f64::from_bits(x)][x as usize % 3].to_le_bytes(),
        ),
        27..=30 => v.push((x % 3) as u8),
        _ => v.extend(x.to_le_bytes()),
    }
}
fn corrupt(v: &mut Vec<u8>, x: u64) {
    let i = (x as usize) % v.len().max(1);
    match (x >> 32) % 10 {
        0 => v.truncate(i),
        1 => v.push(x as u8),
        2 if !v.is_empty() => v[i] = (x >> 16) as u8,
        3 if v.len() >= 4 => v[..4].fill(255),
        _ => {}
    }
}
fn main() {
    let d = schema();
    let p = pack::Packed::from_description(&d);
    let mut stack = vec![0; p.nodes.len()];
    let mut msg = [0u8; 4096];
    let mut draw = Draw(SEED);
    let mut v = Vec::new();
    let mut accepted = [0usize; 3];
    let mut total = [0usize; 3];
    let id = data::fnv1a(b"Style");
    for i in 0..1_000_000u32 {
        let x = draw.next();
        let root = if i < 256 {
            0
        } else if i < 512 {
            13
        } else {
            (x >> 32) as u32 % (d.nodes.len() as u32 + 1)
        };
        v.clear();
        if i < 256 {
            v.push(i as u8)
        } else if i < 512 {
            v.extend((i - 256).to_le_bytes());
            v.extend(x.to_le_bytes())
        } else {
            compose(root, &mut v, x);
            corrupt(&mut v, draw.next());
        }
        let expect = d.check_command_value(root, &v);
        let got = k::gc_authoring_description_check_command_value(
            &p.nodes, &p.members, root, &v, &mut stack,
        )
        .unwrap();
        let n = k::gc_content_command_text(&got, &p.nodes, &p.spans, &p.names, &stack, &mut msg)
            .unwrap() as usize;
        assert_eq!(
            (got.code == 0, msg.get(..n)),
            (
                expect.is_ok(),
                Some(expect.as_ref().err().map_or(&[][..], |s| s.as_bytes()))
            ),
            "seed={SEED:x} case={i} root={root} bytes={v:02x?}"
        );
        total[0] += 1;
        accepted[0] += usize::from(expect.is_ok());

        let desc = draw.next();
        v.clear();
        v.extend(desc.to_le_bytes());
        v.extend(0u64.to_le_bytes());
        let count = (x % 4) as u32;
        v.extend(count.to_le_bytes());
        let mut rows = Vec::new();
        for j in 0..count {
            let name = format!("k{j}-{x}\n\0");
            rows.push((data::fnv1a(name.as_bytes()), name));
        }
        rows.sort();
        if x % 13 == 0 {
            rows.reverse();
        }
        for (key, name) in rows {
            v.extend((id ^ u64::from(x % 17 == 0)).to_le_bytes());
            v.extend((key ^ u64::from(x % 19 == 0)).to_le_bytes());
            counted(&mut v, &x.to_le_bytes()[..if x % 11 == 0 { 3 } else { 4 }]);
            counted(&mut v, name.as_bytes());
        }
        let digest = LookPart::decode(&v).unwrap().digest();
        v[8..16].copy_from_slice(&(digest ^ u64::from(x % 7 == 0)).to_le_bytes());
        let part = LookPart::decode(&v).unwrap();
        let expected = desc ^ u64::from(x % 5 == 0);
        let rust = styles::read(&part, expected);
        let mut directory = [0; 18];
        let mut storage = [0; 128];
        let result =
            k::gc_look_part_read(&v, expected, &[id], &[3], &mut directory, &mut storage).unwrap();
        let answer = if result.code == 0 {
            Ok(result.decoded as u64)
        } else {
            Err(format!("E{:04}", result.code))
        };
        assert_eq!(
            rust, answer,
            "seed={SEED:x} case={i} expected={expected} bytes={v:02x?}"
        );
        // Replay the open decoder protocol on the same input. The game's
        // Style type has one u32, so its Data codec consumes four bytes.
        let mut spans = [0; 12];
        let mut cursor = k::gc_content_part_unpack(&v, &mut spans).unwrap();
        let mut code = k::gc_content_part_header(
            cursor.description,
            expected,
            cursor.checksum,
            k::gc_look_part_digest(&v).unwrap(),
        )
        .unwrap();
        while code == 0 {
            let req = k::gc_content_part_next(&mut cursor, &spans, &v, &[id]).unwrap();
            if req.action == 0 {
                break;
            }
            if req.action != 1 || req.reader != 0 || req.count != 4 {
                code = 753;
                break;
            }
            assert_eq!(
                v[req.first as usize..][..req.count as usize],
                x.to_le_bytes()[..4]
            );
            let spelling = &v[req.name as usize..][..req.size as usize];
            assert_eq!(data::fnv1a(spelling), cursor.key);
        }
        let open = if code == 0 {
            Ok(cursor.decoded as u64)
        } else {
            Err(format!("E{code:04}"))
        };
        assert_eq!(rust, open, "seed={SEED:x} open case={i} bytes={v:02x?}");
        total[1] += 1;
        accepted[1] += usize::from(rust.is_ok());
        let y = draw.next();
        match y % 8 {
            0 => v.truncate(y as usize % v.len()),
            1 => v[16..20].fill(255),
            2 if count > 0 => v[36..40].fill(255),
            3 if count > 0 => *v.last_mut().unwrap() = 255,
            4 => v.push(0),
            5 if count > 0 => {
                let pos = if x % 11 == 0 { 43 } else { 44 };
                v[pos..pos + 4].fill(255);
            }
            _ => corrupt(&mut v, y),
        }
        let mut spans = [0; 12];
        let r = k::gc_content_part_unpack(&v, &mut spans).unwrap();
        use data::DecodeError::*;
        let err = match LookPart::decode(&v) {
            Ok(part) => {
                assert_eq!(
                    part.digest(),
                    k::gc_look_part_digest(&v).unwrap(),
                    "case {i} {v:02x?}"
                );
                let mut dst = vec![0; v.len()];
                let n = k::gc_content_part_pack(
                    r.description,
                    r.checksum,
                    &spans[..r.count as usize * 4],
                    &v,
                    &mut dst,
                )
                .unwrap();
                assert_eq!(dst, v, "case {i}");
                accepted[2] += 1;
                (0, n as usize)
            }
            Err(End { at }) => (2, at),
            Err(Invalid { at, what }) => (
                match what {
                    "a count within the bytes" => 3,
                    "a length within the bytes" => 4,
                    "UTF-8" => 5,
                    "the end of the value" => 7,
                    _ => panic!("{what}"),
                },
                at,
            ),
            Err(e) => panic!("case {i} {v:02x?} {e}"),
        };
        assert_eq!(
            err,
            (r.code, r.at as usize),
            "seed={SEED:x} case={i} bytes={v:02x?}"
        );
        total[2] += 1;
    }
    // Independent stream so extending the scalar boundary does not
    // change the pre-existing parser corpus.
    let mut draw = Draw(SEED);
    let mut valid = 0;
    for i in 0..1_000_000 {
        let x = draw.next();
        let data = x.to_le_bytes();
        let raw = &data[..i % 9];
        let expected = match data::decode::<styles::Style>(raw) {
            Ok(style) => {
                valid += 1;
                u64::from(style.0)
            }
            Err(data::DecodeError::End { at }) => (1u64 << 32) | at as u64,
            Err(data::DecodeError::Invalid {
                at,
                what: "the end of the value",
            }) => (2u64 << 32) | at as u64,
            Err(err) => panic!("unexpected Style error {err:?}"),
        };
        assert_eq!(
            k::gc_content_style_read(raw).unwrap(),
            expected,
            "Style {i}"
        );
        let decoded = k::gc_content_decode_style(id, x, false, raw).unwrap();
        assert_eq!(decoded, if expected <= u32::MAX as u64 {expected + 1} else {0},
            "declared Style {i}");
        let mut rows = [0; 6];
        let mut pool = [0; 5];
        let extent =
            k::gc_content_style_rows(id, &[1, 1], b"aa", &[0, x as u32], &mut rows, &mut pool)
                .unwrap();
        assert_eq!(extent, (1u64 << 32) | 5);
        assert_eq!(&pool[1..], data::encode(&styles::Style(x as u32)));
    }
    println!("seed {SEED:x}");
    println!("style 1000000 {valid}");
    for (i, key) in ["command_value", "look_read", "look_decode"]
        .iter()
        .enumerate()
    {
        println!("{key} {} {}", total[i], accepted[i]);
    }
}
