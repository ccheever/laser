use crate::{k, k as st_k, random, reference};
use exact_game_core::authoring::{Description, Form, Member, Node};
#[path = "../vendor/game/core/content/oracle/adapter/pack.rs"]
mod pack;

struct Counts {
    shape_nodes: std::cell::Cell<u64>,
}
struct Options {
    work: Option<Counts>,
    variants_scanned: bool,
}
struct View<'a> {
    description: &'a Description,
}
struct Calc<'a> {
    desc: View<'a>,
    seed: Options,
    shape_sizes: Vec<Option<u64>>,
}
include!(env!("ST_SHAPE"));

fn send(data: Vec<u8>) {
    for b in data {
        print!("{b:02x}")
    }
    println!();
}
fn field(data: &mut Vec<u8>, s: &[u8]) {
    data.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    data.extend(s);
}
pub fn run(save: bool) {
    let mut seed = 978;
    let mut d = Description {
        format: 2,
        hz: 60,
        chance: 0,
        lists: vec![],
        columns: vec![],
        tools: vec![],
        nodes: vec![],
        assets: vec![],
    };
    let mut total = 0;
    for i in 0..if save { 150 } else { 1_000_000 } {
        d.nodes.clear();
        d.nodes.push(Node::Leaf(1));
        for j in 1..2 + random(&mut seed) % 12 {
            let target = (random(&mut seed) % (j + usize::from(i % 4 == 0))) as u32;
            let names = || vec!["A".into(), "B".into()];
            let members = || {
                vec![Member {
                    tag: 4,
                    node: target,
                    unit: "".into(),
                    name: "x".into(),
                    defaulted: false,
                    default: vec![],
                }]
            };
            d.nodes.push(match random(&mut seed) % 9 {
                0 => Node::Hint {
                    node: target,
                    extent: None,
                    step: None,
                    group: "".into(),
                    kind: "".into(),
                },
                1 => Node::Leaf((random(&mut seed) % 12) as u8),
                2 => Node::Str(None),
                3 => Node::Seq {
                    item: target,
                    cap: None,
                },
                4 => Node::Array { item: target, n: 4 },
                5 => Node::Option(target),
                6 => Node::Record(0, names(), Form::Named, members()),
                7 => Node::Record(
                    0,
                    if i % 7 == 0 { vec![] } else { names() },
                    Form::Unit,
                    vec![],
                ),
                _ => Node::Enum(1, names(), members()),
            })
        }
        let p = pack::Packed::from_description(&d);
        let arity = d
            .nodes
            .iter()
            .map(|x| match x {
                Node::Record(_, n, ..) | Node::Enum(_, n, _) => u32::try_from(n.len()).unwrap(),
                _ => 0,
            })
            .collect::<Vec<_>>();
        let want = if crate::well_formed(&d) {
            crate::deepest(&d) as i64
        } else {
            -1
        };
        let got = k::st_structure(&p.nodes, &p.members, &arity, &[], &[], 0).unwrap();
        assert_eq!(want, got, "{d:?}");
        let mut sizes = vec![];
        if want >= 0 {
            let mut source = Calc {
                desc: View { description: &d },
                seed: Options {
                    work: Some(Counts {
                        shape_nodes: 0.into(),
                    }),
                    variants_scanned: i % 2 == 1,
                },
                shape_sizes: vec![None; d.nodes.len()],
            };
            let mut work = [0];
            let mut memo = vec![0; d.nodes.len()];
            for root in (0..d.nodes.len()).rev() {
                let other = (root + 1) % d.nodes.len();
                let v = &source.desc;
                assert_eq!(
                    v.type_name(root as u32),
                    KView(v).type_name(root as u32),
                    "{d:?}"
                );
                assert_eq!(
                    v.fills(root as u32, other as u32),
                    KView(v).fills(root as u32, other as u32),
                    "{d:?}"
                );
                assert_eq!(shape(v, root as u32), display(v, root as u32), "{d:?}");
                let expected = source.shape_size(root as u32).unwrap();
                assert_eq!(
                    k::st_shape_size(
                        &p.nodes,
                        &p.members,
                        root as u32,
                        i % 2 == 1,
                        &mut memo,
                        &mut work
                    )
                    .unwrap(),
                    0
                );
                assert_eq!(memo[root], expected, "{d:?}");
                assert_eq!(
                    work[0],
                    source.seed.work.as_ref().unwrap().shape_nodes.get(),
                    "{d:?}"
                );
                if save {
                    sizes.extend(expected.to_le_bytes());
                    sizes.extend(work[0].to_le_bytes())
                }
            }
        }
        total += 1;
        if save {
            let mut data = vec![0, u8::try_from(arity.len()).unwrap(), u8::try_from(p.members.len()).unwrap(), want as u8];
            for n in arity {
                data.push(n as u8)
            }
            for x in p.nodes.into_iter().chain(p.members) {
                data.extend(x.to_le_bytes())
            }
            if want >= 0 {
                data.push((i % 2) as u8);
                data.extend(sizes)
            }
            send(data);
        }
    }
    if !save {
        return println!("{total}");
    }
    for n in [0, 255, 256, 257, 4125, 4126, 4127] {
        for m in [0, 255, 256, 257, 4125, 4126, 4127] {
            let mut data = vec![1];
            data.extend((n as u32).to_le_bytes());
            data.extend((m as u32).to_le_bytes());
            data.push((n <= reference::WORD) as u8 + 2 * (m <= reference::TYPE_PATH) as u8);
            send(data);
        }
    }
    for text in [
        "",
        "plain",
        "a/b",
        "\0\n\r\t\u{7f}\u{80}\u{9f}",
        "é🧭",
        "\\\"",
        "a/b/c/d",
        "//",
        "/x",
        "a/",
    ] {
        for tag in 2..=7 {
            let raw = text.as_bytes();
            let mut data = vec![tag];
            field(&mut data, raw);
            let hex: String = raw.iter().map(|b| format!("{b:02x}")).collect();
            let answer = match tag {
                2 => crate::render_string(text),
                3 => format!("#{hex}"),
                4 => hex,
                5 => format!("invalid:{text}"),
                6 => {
                    let split = text.rsplit_once('/').map_or(0, |(pre, _)| pre.len() + 1);
                    data.push(u8::try_from(split).unwrap());
                    let rest = text.split('/').skip(2).collect::<Vec<_>>().join("/");
                    data.push(u8::try_from(text.len() - rest.len()).unwrap());
                    send(data);
                    continue;
                }
                _ => crate::command_result(text, 0x1032aaff, raw.to_vec()),
            };
            field(&mut data, answer.as_bytes());
            send(data);
        }
    }
}

pub fn types() {
    let mut d = Description {
        format: 2,
        hz: 60,
        chance: 0,
        lists: vec![],
        columns: vec![],
        tools: vec![],
        nodes: vec![],
        assets: vec![],
    };
    d.nodes.push(Node::Record(
        0,
        vec!["X".into(), "path::X".into()],
        Form::Named,
        vec![],
    ));
    for tag in 0..=6 {
        for n in [0, 1, 2, 10, 11, 256, u32::MAX as u64, u32::MAX as u64 + 1] {
            if tag == 0 && n > 10 || tag == 3 && n > u32::MAX as u64 {
                continue;
            }
            let cap = (n != 0).then(|| (n - 1) as u32);
            let node = match tag {
                0 => Node::Leaf(n as u8),
                1 => Node::Str(cap),
                2 => Node::Seq { item: 0, cap },
                3 => Node::Array {
                    item: 0,
                    n: n as u32,
                },
                4 => Node::Option(0),
                5 => d.nodes[0].clone(),
                _ => Node::Enum(1, vec!["X".into(), "path::X".into()], vec![]),
            };
            let mut data = vec![tag];
            data.extend(n.to_le_bytes());
            d.nodes.push(node);
            let v = View { description: &d };
            let id = u32::try_from(d.nodes.len() - 1).unwrap();
            let text = v.type_name(id);
            field(&mut data, text.as_bytes());
            for j in 1..=id {
                data.push(v.fills(id, j) as u8);
                data.push(v.fills(j, id) as u8)
            }
            send(data);
        }
    }
}

// Compare the original hint and enclosing block formatters with the
// ABI used to render the same rows. No JSON normalization is involved.
pub fn meta(save: bool) {
    let mut seed = 0x543f8db;
    let mut d = Description {
        format: 2, hz: 60, chance: 0, lists: vec![], columns: vec![],
        tools: vec![], nodes: vec![Node::Leaf(1)], assets: vec![],
    };
    let labels = ["", "brush", "a\"b", "\\", "\n", "\0", "中", "🪐", "\u{7f}", "\u{85}"];
    let edges = [0., -0., 1.25, -0.1, 1e-7, 1e17, f64::MAX, f64::MIN_POSITIVE,
                 f64::from_bits(1), f64::NEG_INFINITY, f64::INFINITY, f64::NAN];
    let mut dst = [0; 2048];
    let mut total = 0;
    for i in 0..if save { 160 } else { 1_000_000 } {
        let [group, kind, ty, key, file] = std::array::from_fn(|_| labels[random(&mut seed) % labels.len()]);
        let [low, high, increment] = std::array::from_fn(|_| {
            let v = random(&mut seed);
            if i%5==4 { f64::from_bits(v as u64) } else { edges[v%edges.len()] }
        });
        let flags = i%8;
        let extent = (flags&1!=0).then_some([low,high]);
        let step = (flags&2!=0).then_some(increment);
        d.nodes.push(Node::Hint { node: 0, extent, step, group: group.into(), kind: kind.into() });
        let expected = hints(&View{description:&d},1);
        d.nodes.pop();
        let bits = [low,high,increment].map(f64::to_bits);
        let n = k::st_hints(extent.is_some(),step.is_some(),bits[0],bits[1],bits[2],
            group.as_bytes(),kind.as_bytes(),&mut dst).unwrap();
        assert_eq!(std::str::from_utf8(&dst[..n as usize]).unwrap(),expected,
                   "i={i} {bits:?} {group:?} {kind:?}");
        let names = flags&4!=0;
        let labels = [ty,key,file];
        let mut pool = vec![];
        let ends = labels.map(|s| {
            pool.extend_from_slice(s.as_bytes());
            pool.len() as u32
        });
        let joined = if names { labels.map(q).join(",") } else { labels.join(",") };
        let n = k::st_fragments(&pool,&ends,names,&mut dst).unwrap();
        assert_eq!(&dst[..n as usize],joined.as_bytes(),"i={i} {labels:?}");
        let full = block(ty,key,file,&joined);
        let n = k::st_describe(ty.as_bytes(),key.as_bytes(),file.as_bytes(),joined.as_bytes(),&mut dst).unwrap();
        assert_eq!(&dst[..n as usize],full.as_bytes(),"i={i} {labels:?}");
        if save {
            let mut row = vec![flags as u8];
            for x in bits { row.extend(x.to_le_bytes()); }
            for s in [group.as_bytes(),kind.as_bytes()] { field(&mut row,s); }
            for end in ends { row.extend(end.to_le_bytes()); }
            row.extend(pool);
            for s in [expected,joined,full] { field(&mut row,s.as_bytes()); }
            send(row);
        }
        total += 1;
    }
    if !save { println!("{total}"); }
}
