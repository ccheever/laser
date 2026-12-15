use super::*;
use contract_syntax::{Action, Attr, MatchPattern, Node, Stmt, StmtMatchArm};
use std::collections::BTreeSet;
fn atom(k: usize, name: &str, at: u32) -> Expr {
    match k {
        0 => Expr::Bool(true, site(at)),
        1 => Expr::Str(name.into(), site(at)),
        2 => Expr::Ident(name.into(), site(at)),
        _ => Expr::Call(name.into(), vec![], site(at)),
    }
}
fn node(tag: &str, key: &str, k: usize, name: &str) -> Node {
    Node::Element {
        tag: tag.into(),
        positional: vec![],
        attrs: if key.is_empty() {
            vec![]
        } else {
            vec![Attr {
                name: key.into(),
                value: atom(k, name, 1),
                span: site(1),
                written: true,
            }]
        },
        children: vec![],
        instance: 0,
        span: site(1),
    }
}
fn cmd(game: bool, n: usize, ka: usize, kb: usize, target: &str, j: u32) -> Stmt {
    let mut args = vec![
        atom(ka, if game { target } else { "message" }, j + 1),
        atom(kb, if game { "topic" } else { target }, j + 2),
    ];
    args.resize(n, atom(0, "", j + 3));
    Stmt::Command {
        name: if game {
            "sendGameMessage"
        } else {
            "postMessage"
        }
        .into(),
        span: site(j),
        args,
    }
}
fn bad(i: u32) -> Stmt {
    cmd(false, 2, 0, 1, "bad", i)
}
fn observe(nodes: Vec<Node>, body: Vec<Stmt>, amb: &BTreeSet<Span>) {
    let mut f = contract_syntax::File::default();
    let mut c = Component::default();
    c.view = nodes;
    f.components.push(c);
    let mut c = Component::default();
    c.actions.push(Action {
        name: "a".into(),
        body,
        params: vec![],
        requires: vec![],
        span: site(1),
    });
    f.components.push(c);
    let x = post_input::Posts::new(&f, amb);
    let mut sink = Sink::default();
    crate::posts::check_targets(&f, amb, &mut sink);
    let mut out = Vec::new();
    for e in sink.errors {
        let k = match e.id {
            "type-game-message" => 0,
            "type-post-message" => 2,
            _ => panic!(),
        };
        let (index, part) = x
            .stmts
            .iter()
            .enumerate()
            .find_map(|(j, s)| {
                let Stmt::Command { span, args, .. } = s else {
                    return None;
                };
                if *span == e.span {
                    Some((j, 0))
                } else if args.iter().any(|v| v.span() == e.span) {
                    Some((j, 1))
                } else {
                    None
                }
            })
            .unwrap();
        let code = 4 * index as u32 + k + part;
        assert_eq!(x.site(code), e.span);
        out.extend(code.to_le_bytes());
        out.extend((e.message.len() as u32).to_le_bytes());
        out.extend(e.message.as_bytes());
    }
    record("posts", &x.x.p, &x.x.a, "", "", "", 0, &out);
}
pub fn run() {
    let empty = BTreeSet::new();
    let canvas = || node("canvas", "surface", 2, "viz");
    let frame = || node("iframe", "id", 1, "viz");
    for tag in ["iframe", "canvas", "other"] {
        for key in ["id", "surface", "", "other"] {
            for k in 0..4 {
                let n = node(tag, key, k, "viz");
                for nodes in [vec![n.clone()], vec![canvas(), n.clone()], vec![frame(), n]] {
                    observe(
                        nodes,
                        vec![
                            cmd(true, 3, 1, 1, "viz", 10),
                            cmd(false, 2, 0, 1, "viz", 20),
                            cmd(false, 2, 0, 2, "viz", 30),
                            bad(40),
                        ],
                        &empty,
                    )
                }
            }
        }
    }
    for game in [true, false] {
        for n in 0..=5 {
            for a in 0..4 {
                for b in 0..4 {
                    observe(vec![canvas()], vec![cmd(game, n, a, b, "viz", 10)], &empty)
                }
            }
        }
        observe(
            vec![],
            vec![cmd(game, 0, 0, 0, "", 10)],
            &BTreeSet::from([site(10)]),
        )
    }
    let mut no_topic = cmd(true, 4, 1, 1, "viz", 10);
    if let Stmt::Command { args, .. } = &mut no_topic {
        args[1] = atom(1, "", 12)
    }
    observe(vec![canvas()], vec![no_topic], &empty);
    for target in ["", "é\\\"", "β", "a\0b", "$c", "viz"] {
        observe(
            vec![
                frame(),
                canvas(),
                node("canvas", "surface", 3, target),
                node("iframe", "id", 1, "z"),
            ],
            vec![
                cmd(false, 2, 0, 1, target, 20),
                cmd(true, 3, 1, 1, target, 30),
                cmd(false, 2, 0, 1, "z", 40),
            ],
            &empty,
        )
    }
    let nested = Stmt::Call {
        action: "a".into(),
        args: vec![],
        body: vec![bad(30), bad(40)],
        authored: 0,
        curried: 0,
        binding: None,
        span: site(8),
    };
    let branch = Stmt::Match {
        subject: atom(0, "", 1),
        some: ("x".into(), vec![bad(20), nested]),
        none: vec![bad(50)],
        span: site(7),
    };
    let arms = Stmt::MatchArms {
        subject: atom(0, "", 1),
        outcome: None,
        arms: [60, 70]
            .into_iter()
            .map(|i| StmtMatchArm {
                pattern: MatchPattern::Wildcard,
                body: vec![bad(i)],
                span: site(6),
            })
            .collect(),
        span: site(5),
    };
    let cond = Stmt::If {
        cond: atom(0, "", 1),
        then: vec![bad(10), branch],
        otherwise: vec![arms],
        span: site(4),
    };
    observe(
        vec![],
        vec![
            cond,
            bad(80),
            Stmt::Command {
                name: "other".into(),
                args: vec![],
                span: site(90),
            },
        ],
        &empty,
    );
    observe(vec![], vec![], &empty)
}
