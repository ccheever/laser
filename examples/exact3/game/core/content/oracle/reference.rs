#[cfg(content_adapter)]
mod closed_game {
    include!(env!("CONTENT_ABI"));
}
mod content;
mod content_initialisers;
mod look_bake;
mod look_rows;
mod parts;
mod refusals;
use exact_game_core::{data, Content};
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn main() {
    commands();
    for bits in [
        0,
        1,
        u64::MAX,
        1 << 63,
        1 << 52,
        (1 << 52) - 1,
        f64::MAX.to_bits(),
        0.1f64.to_bits(),
        (-1e-300f64).to_bits(),
        1e23f64.to_bits(),
        1e-6f64.to_bits(),
        1.2345678901234567f64.to_bits(),
    ] {
        println!(
            "decimal {bits} {}",
            hex(f64::from_bits(bits).to_string().as_bytes())
        );
    }
    content::harvest();
    content_initialisers::harvest();
    std::panic::set_hook(Box::new(|_| {}));
    look_rows::harvest();
    look_bake::harvest();
    look_bake::listing();
    look_bake::mismatch();
    let digest = 0xabcdef0123456789;
    let err = std::panic::catch_unwind(|| {
        let c = Content::default();
        c.add_seeded(digest, vec![1]);
        c.add_seeded(digest, vec![2]);
    })
    .unwrap_err();
    assert_eq!(
        err.downcast_ref::<String>().unwrap(),
        &refusals::stock(499, "", digest, 0).to_string()
    );
    std::panic::take_hook();
    parts::harvest();
    let source = Content::default();
    let mut random = 0x243f6a88u32;
    for len in [0, 1, 2, 3, 7, 8, 9, 15, 16, 17, 47, 127] {
        let bytes: Vec<u8> = (0..len)
            .map(|_| {
                random = random.wrapping_mul(1664525).wrapping_add(1013904223);
                (random >> 24) as u8
            })
            .collect();
        source.add(bytes);
    }
    source.add(vec![0xff]);
    for value in [17u8, 29] {
        source.add(data::encode(&vec![value; 1024]));
    }
    source.each(|digest, bytes| println!("hash {digest} {}", hex(bytes)));
    for code in [121, 490, 491, 492, 493, 494, 495, 496, 497, 498, 499] {
        let name = "🚀_a";
        let f = refusals::stock(code, name, digest, 0x76543210);
        let txt = f.to_string();
        let (argument, wire, pairs) = refusals::project(code, name, &f);
        println!(
            "fragment {code} {} {digest} 1985229328 {} {} {}",
            hex(argument.as_bytes()),
            hex(txt.as_bytes()),
            hex(&wire),
            words(&pairs)
        );
        println!(
            "refusal {code} {} {digest} 1985229328 {}",
            hex(name.as_bytes()),
            hex(txt.as_bytes())
        );
    }
}

use exact_game_core::authoring::{Description, Form, Member, Node, Role, Tool};
#[path = "adapter/pack.rs"]
mod pack;
fn words(a: &[u64]) -> String {
    a.iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(",")
}
fn hint(node: u32, lo: f64, hi: f64) -> Node {
    Node::Hint {
        node,
        extent: Some([lo, hi]),
        step: None,
        group: String::new(),
        kind: String::new(),
    }
}
fn field(node: u32) -> Member {
    Member {
        node,
        tag: 42,
        name: "field".into(),
        ..Default::default()
    }
}
fn command_cases<'a>(d: &'a Description, prefix: &'static str) -> impl Fn(u32, &[u8]) + 'a {
    let p = pack::Packed::from_description(d);
    println!(
        "{prefix}nodes {} {} {} {} {} {}",
        words(&p.nodes),
        words(&p.members),
        words(&p.defaults),
        hex(&p.data),
        words(&p.spans),
        hex(&p.names)
    );
    move |node: u32, b: &[u8]| {
        let text = d.check_command_value(node, b).err().unwrap_or_default();
        let code = if text.is_empty() {
            0
        } else if text.contains("invalid command shape") {
            1
        } else if text.contains("bytes end") {
            2
        } else if text.contains("a bool") {
            3
        } else if text.contains("a length") {
            4
        } else if text.contains("UTF-8") {
            5
        } else if text.contains("outside extent") {
            6
        } else if text.contains("end of the value") {
            7
        } else {
            panic!("{text}")
        };
        println!(
            "{prefix}command {node} {code} {} {}",
            hex(b),
            hex(text.as_bytes())
        );
    }
}

fn commands() {
    let mut d = Description {
        format: 2,
        hz: 60,
        chance: 0,
        lists: vec![],
        columns: vec![],
        tools: vec![],
        nodes: (0..=11).map(Node::Leaf).collect(),
        assets: vec![],
    };
    d.nodes.extend([
        Node::Str(None), // 12
        Node::Record(1, vec![], Form::Positional, vec![field(5)]),
        hint(13, -2.5, 2.5),
        Node::Enum(2, vec![], vec![field(14)]),
        Node::Option(15),
        Node::Seq {
            item: 16,
            cap: Some(1),
        },
        Node::Array { item: 17, n: 2 },
        Node::Record(3, vec![], Form::Named, vec![field(18), field(0)]),
        Node::Record(4, vec![], Form::Unit, vec![]),
        Node::Array {
            item: 20,
            n: u32::MAX,
        },
        Node::Option(22),
        hint(0, 0., 1.),
        hint(4, 9007199254740992., 9007199254740992.),
        hint(8, -9223372036854775808., -9223372036854775808.),
        hint(4, 9223372036854775808., 18446744073709551616.),
        hint(8, 0.2, 2.9),
        hint(4, 0.2, 2.9),
        hint(8, -3.5, -1.2),
        hint(9, -1., 2.),
        hint(10, -1., 2.),
        hint(10, 3., 1.),
        hint(9, f64::INFINITY, f64::INFINITY),
        hint(8, f64::NAN, 0.),
        Node::Record(
            5,
            vec![],
            Form::Named,
            vec![Member {
                defaulted: true,
                default: vec![3],
                ..field(14)
            }],
        ),
        Node::Record(6, vec![], Form::Named, vec![field(35)]),
        Node::Record(
            7,
            vec![],
            Form::Named,
            vec![Member {
                defaulted: true,
                default: vec![2],
                ..field(14)
            }],
        ),
        hint(37, 0., 1.),
        hint(4, -1., -0.1),
        hint(4, 18446744073709551616., f64::INFINITY),
        hint(8, 9223372036854775808., f64::INFINITY),
        hint(8, f64::NEG_INFINITY, -9223372036854777856.),
    ]);
    describe(&d);
    let case = command_cases(&d, "");
    for (node, n) in [1, 1, 2, 4, 8, 1, 2, 4, 8, 4, 8].into_iter().enumerate() {
        for size in [n - 1, n, n + 1] {
            case(node as u32, &vec![0; size]);
        }
    }
    for node in [11, 21, 99] {
        case(node, &[]);
    }
    for bytes in [
        &[0, 0, 0, 0][..],
        &[1, 0, 0, 0, 255],
        &[2, 0, 0, 0, 1],
        &[2, 0, 0, 0, 195, 169],
        &[1, 0],
    ] {
        case(12, bytes);
    }
    for byte in [0, 1, 2, 3, 253, 254, 255] {
        case(14, &[byte]);
        case(0, &[byte]);
    }
    case(23, &[0]);
    case(22, &[1; 64]);
    case(15, &[1, 0, 0, 0]);
    case(16, &[2]);
    for v in [2, 3] {
        let bytes = [2, 0, 0, 0, 0, 1, 42, 0, 0, 0, v, 0, 0, 0, 0, 1];
        for i in 0..=bytes.len() {
            case(19, &bytes[..i]);
        }
    }
    for node in [24, 25, 26, 27, 28, 29, 39, 40, 41, 42] {
        for v in [
            0u64,
            1,
            2,
            3,
            9007199254740992,
            9007199254740993,
            i64::MAX as u64,
            1 << 63,
            (1 << 63) + 1,
            u64::MAX - 3,
            u64::MAX - 1,
            u64::MAX,
        ] {
            case(node, &v.to_le_bytes());
        }
    }
    for v in [
        f64::NEG_INFINITY,
        -1.01,
        -1.,
        0.,
        2.,
        2.01,
        f64::INFINITY,
        f64::NAN,
    ] {
        case(30, &(v as f32).to_le_bytes());
        case(31, &v.to_le_bytes());
    }
    drop(case);
    for node in 0..=d.nodes.len() as u32 {
        d.tools = vec![Tool {
            role: Role::Commands,
            node,
            path: "tool".into(),
        }];
        let e = d.check_command_extents().err().unwrap_or_default();
        let code = if e.is_empty() {
            0
        } else if e.contains("default:") {
            3
        } else if e.contains("an extent") {
            2
        } else {
            1
        };
        println!(
            "extent {node} {} {code} {}",
            d.numeric_kind(node).unwrap_or(0),
            hex(e.as_bytes())
        );
    }
    // Independent small graph for the audit edges. Exercise both record
    // forms with identical members and both sides of each sign bit.
    let x = || Member {
        name: "x".into(),
        ..field(1)
    };
    d.nodes = (0..=10).map(Node::Leaf).collect();
    d.nodes.extend([
        hint(10, f64::NEG_INFINITY, f64::INFINITY), // 11
        hint(9, f64::NEG_INFINITY, f64::INFINITY),
        Node::Record(1, vec![], Form::Named, vec![x()]),
        Node::Record(1, vec![], Form::Positional, vec![x()]),
        hint(13, 0., 1.), // 15
        hint(14, 0., 1.),
        hint(7, 0., 3e9),
        hint(6, 0., 65535.),
        hint(5, 0., 255.),
        hint(7, i32::MIN as f64, -1.),
        hint(3, -0.0, -0.0), // 21
        hint(3, -1.0, -0.5),
        hint(5, -128.5, -127.5),
        // The same tag selects the first member, even if it fails.
        Node::Enum(2, vec![], vec![
            Member { name: "flag".into(), ..field(0) },
            Member { name: "byte".into(), ..field(1) },
        ]),
        // This enum ends exactly at the end of the packed member table.
        Node::Enum(3, vec![], vec![
            Member { name: "near".into(), tag: 41, ..field(1) },
            Member { name: "far".into(), ..field(999) },
        ]),
    ]);
    let edge = command_cases(&d, "edge_");
    for v in [
        f64::INFINITY,
        f64::MAX,
        f64::NEG_INFINITY,
        f64::MIN,
        f64::NAN,
    ] {
        edge(11, &v.to_le_bytes());
    }
    for v in [
        f32::INFINITY,
        f32::MAX,
        f32::NEG_INFINITY,
        f32::MIN,
        f32::NAN,
    ] {
        edge(12, &v.to_le_bytes());
    }
    for n in [15, 16] {
        for v in [0, 1, 2] {
            edge(n, &[v]);
        }
    }
    for n in [17, 20] {
        for v in [i32::MAX, i32::MIN, i32::MAX - 1, i32::MIN + 1, -1, 0] {
            edge(n, &v.to_le_bytes());
        }
    }
    for v in [i16::MAX, i16::MIN, -1, 0] {
        edge(18, &v.to_le_bytes());
    }
    for v in [i8::MAX, i8::MIN, -1, 0] {
        edge(19, &v.to_le_bytes());
    }
    for n in [21, 22] {
        for v in [0u32, 1] {
            edge(n, &v.to_le_bytes());
        }
    }
    for v in [i8::MIN, i8::MIN + 1, i8::MAX] {
        edge(23, &v.to_le_bytes());
    }
    for bytes in [&[42, 0, 0, 0, 2][..], &[42, 0, 0, 0, 1], &[42, 0, 0, 0], &[43, 0, 0, 0]] {
        edge(24, bytes);
    }
    for bytes in [&[42, 0, 0, 0][..], &[41, 0, 0, 0, 2], &[41, 0, 0, 0], &[43, 0, 0, 0], &[42, 0, 0]] {
        edge(25, bytes);
    }
    drop(edge);
    let mut numeric = Vec::new();
    for count in 0..=2 {
        d.nodes = vec![
            Node::Leaf(3),
            Node::Record(1, vec![], Form::Positional, vec![field(0); count]),
        ];
        numeric.push(d.numeric_kind(1).unwrap_or(0).to_string());
    }
    println!("numeric_record {}", numeric.join(" "));
    for ticks in [vec![], vec![5], vec![0, 5, 5, 6, u64::MAX]] {
        let answers = [0, 4, 5, 6, u64::MAX]
            .map(|tick| ticks.partition_point(|&due| due <= tick).to_string());
        println!("due {} {}", words(&ticks), answers.join(" "));
    }
}

#[path = "adapter/description.rs"]
mod projection;
fn describe(d: &Description) {
    let p = projection::Projection::from_description(d);
    let columns = [
        &p.lists, &p.columns, &p.tools, &p.nodes, &p.members, &p.names, &p.assets,
    ];
    let packed = columns
        .iter()
        .map(|c| words(c))
        .collect::<Vec<_>>()
        .join(" ");
    println!(
        "description {} {} {} {} {} {} {} {}",
        d.format,
        d.hz,
        d.chance,
        packed,
        hex(&p.text),
        d.digest(),
        d.digest_without_names(),
        hex(&d.export())
    );
}

fn look_error(e: &exact_game_core::data::refusal::Fragment) {
    use exact_game_core::data::refusal::Argument;
    let mut wire = vec![];
    e.data.write(|p| {
        wire.extend_from_slice(p);
        Ok::<(), ()>(())
    }).unwrap();
    print!("look_error {} {} {}", e.data.code, hex(e.to_string().as_bytes()), hex(&wire[1..]));
    for arg in &e.data.arguments {
        match arg {
            Argument::Text(t) => print!(" t{}", hex(t.as_bytes())),
            Argument::Owned(t) => print!(" o{}", hex(t.as_bytes())),
            Argument::Unsigned(n) => print!(" n{n}"),
            _ => unreachable!(),
        }
    }
    println!();
}
