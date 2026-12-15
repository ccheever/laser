use crate::{k, random, reference};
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
    data.extend((s.len() as u32).to_le_bytes());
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
                Node::Record(_, n, ..) | Node::Enum(_, n, _) => n.len() as u32,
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
            let mut data = vec![0, arity.len() as u8, p.members.len() as u8, want as u8];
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
                    data.push(split as u8);
                    let rest = text.split('/').skip(2).collect::<Vec<_>>().join("/");
                    data.push((text.len() - rest.len()) as u8);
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
