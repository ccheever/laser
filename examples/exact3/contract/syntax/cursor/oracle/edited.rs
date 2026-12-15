use super::*;
use contract_syntax::{CstToken, SyntaxKind};

fn token(text: &str) -> CstChild {
    CstChild::Token(CstToken {
        kind: SyntaxKind::Punct,
        text: text.into(),
        start: 17,
        end: 18,
        line: 42,
        col: 7,
    })
}

fn branch(kind: SyntaxKind, start: usize, end: usize, children: Vec<CstChild>) -> CstNode {
    CstNode {
        kind,
        start,
        end,
        address: String::new(),
        children,
    }
}

fn encode(
    node: &CstNode,
    events: &mut Vec<u32>,
    bytes: &mut Vec<u8>,
    hit: Option<&CstNode>,
    next: &mut u32,
    chosen: &mut u32,
) {
    if hit.is_some_and(|p| std::ptr::eq(p, node)) {
        *chosen = *next;
    }
    *next += 1;
    let (a, b) = (node.start as u64, node.end as u64);
    events.extend([
        0,
        node.kind as u32,
        a as u32,
        (a >> 32) as u32,
        b as u32,
        (b >> 32) as u32,
    ]);
    for child in &node.children {
        match child {
            CstChild::Token(t) => {
                bytes.push(255);
                let start = bytes.len() as u32;
                bytes.extend(t.text.as_bytes());
                events.extend([1, 0, start, 0, bytes.len() as u32, 0]);
            }
            CstChild::Node(n) => encode(n, events, bytes, hit, next, chosen),
        }
    }
    events.extend([2, 0, 0, 0, 0, 0]);
}

pub fn generate() {
    use SyntaxKind::*;
    let mut cases = Vec::new();
    for (kind, left, right) in [
        (ParenGroup, "(", ")"),
        (ParenArgs, "(", ")"),
        (BracketGroup, "[", "]"),
        (BraceGroup, "{", "}"),
        (BraceBlock, "{", "}"),
    ] {
        for children in [
            vec![token(left), token("λ\0"), token(right)],
            vec![token(left), token("")],
            vec![token("()"), token(right)],
            vec![
                CstChild::Node(branch(Line, 1, 1, vec![token(left)])),
                token(right),
            ],
            vec![
                token(left),
                CstChild::Node(branch(Line, 2, 2, vec![token(right)])),
            ],
            vec![],
        ] {
            cases.push(branch(kind, 1, 2, children));
        }
    }
    let large = 1usize << 34;
    cases.push(branch(
        Root,
        0,
        large + 1,
        vec![
            CstChild::Node(branch(Line, large, large + 1, vec![])),
            CstChild::Node(branch(
                Line,
                1,
                2,
                vec![CstChild::Node(branch(Line, 2, 3, vec![token("first")]))],
            )),
            CstChild::Node(branch(Line, 2, 3, vec![token("second")])),
        ],
    ));
    cases.push(branch(
        Root,
        2,
        1,
        vec![CstChild::Node(branch(Line, 1, 3, vec![token("outside")]))],
    ));
    for s in [
        "",
        "f(x)",
        " [a, b]",
        "{}",
        "[(",
        "component App\n  view\n    text 3\n",
    ] {
        cases.push(parse_cst(s));
    }
    let mut data = vec![];
    let mut count = 0;
    for tree in cases {
        for offset in [0, 1, 2, 3, large - 1, large, large + 1] {
            let mut events = vec![];
            let mut bytes = vec![];
            let mut found = u32::MAX;
            encode(
                &tree,
                &mut events,
                &mut bytes,
                tree.node_at(offset),
                &mut 0,
                &mut found,
            );
            assert!(events.len() <= 384 && bytes.len() <= 256);
            word(&mut data, events.len());
            for n in events {
                data.extend(n.to_le_bytes());
            }
            word(&mut data, bytes.len());
            data.extend(bytes);
            data.extend((offset as u64).to_le_bytes());
            word(&mut data, tree.node_count());
            word(&mut data, tree.token_count());
            data.extend(found.to_le_bytes());
            word(&mut data, usize::from(tree.is_balanced()));
            let text = tree.text();
            word(&mut data, text.len());
            data.extend(text.as_bytes());
            count += 1;
        }
    }
    std::fs::write("edited.bin", data).unwrap();
    println!("{count} public CST queries");
}
