include!("abi/trees.rs");
use contract_syntax::{CstChild, CstNode, CstToken, SyntaxKind};
fn emit<'a>(
    node: &'a CstNode,
    nodes: &mut Vec<&'a CstNode>,
    events: &mut Vec<u32>,
    bytes: &mut Vec<u8>,
) {
    nodes.push(node);
    let start = u64::try_from(node.start).unwrap().to_le_bytes();
    let end = u64::try_from(node.end).unwrap().to_le_bytes();
    let word = |bs: &[u8]| u32::from_le_bytes(bs.try_into().unwrap());
    events.extend([
        0,
        node.kind as u32,
        word(&start[..4]),
        word(&start[4..]),
        word(&end[..4]),
        word(&end[4..]),
    ]);
    for c in &node.children {
        match c {
            CstChild::Node(n) => emit(n, nodes, events, bytes),
            CstChild::Token(t) => {
                let lo = u32::try_from(bytes.len()).unwrap();
                bytes.extend_from_slice(t.text.as_bytes());
                events.extend([
                    1,
                    t.kind as u32,
                    lo,
                    0,
                    u32::try_from(bytes.len()).unwrap(),
                    0,
                ]);
            }
        }
    }
    events.extend([2, 0, 0, 0, 0, 0]);
}
fn main() {
    let mut seed = 0x1223_0001u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        usize::try_from(seed).unwrap()
    };
    let pool = [
        "(", ")", "[", "]", "{", "}", "x", "\r\n", "😀", "\0", "", "é",
    ];
    let kinds = [
        SyntaxKind::ParenGroup,
        SyntaxKind::ParenArgs,
        SyntaxKind::BraceBlock,
        SyntaxKind::BraceGroup,
        SyntaxKind::BracketGroup,
        SyntaxKind::Block,
    ];
    let mut events = vec![];
    let mut bytes = vec![];
    let mut state = [0; 4];
    let mut dst = [0; 256];
    let mut stack = [0; 32];
    let mut calls = 0;
    for i in 0..1_000_000 {
        let mut children = vec![];
        for j in 0..next() % 10 {
            let text = pool[next() % pool.len()].to_owned();
            children.push(CstChild::Token(CstToken {
                kind: SyntaxKind::Punct,
                text,
                start: j,
                end: j + 1,
                line: 1,
                col: 1,
            }));
        }
        let depth = 1 + next() % 5;
        let high = if i % 5 == 0 {
            usize::try_from(1u64 << 32).unwrap()
        } else {
            0
        };
        for _ in 0..depth {
            children = vec![CstChild::Node(CstNode {
                kind: kinds[next() % kinds.len()],
                address: String::new(),
                start: high + next() % 4,
                end: high + 4 + next() % 8,
                children,
            })];
        }
        let CstChild::Node(root) = &children[0] else {
            unreachable!()
        };
        let mut nodes = Vec::new();
        events.clear();
        bytes.clear();
        emit(root, &mut nodes, &mut events, &mut bytes);
        let offset = high + next() % 14;
        let hit = root
            .node_at(offset)
            .map(|n| nodes.iter().position(|m| std::ptr::eq(n, *m)).unwrap());
        let r = ffi::cs_cst_query(
            &events,
            &bytes,
            u64::try_from(offset).unwrap(),
            &mut stack,
            &mut state,
            &mut dst,
        )
        .unwrap();
        let expected = root.text();
        let narrow = |x| u32::try_from(x).unwrap();
        assert_eq!(
            (r.status, r.value, state),
            (
                0,
                narrow(expected.len()),
                [
                    narrow(root.node_count()),
                    narrow(root.token_count()),
                    hit.map(narrow).unwrap_or(u32::MAX),
                    u32::from(root.is_balanced())
                ]
            ),
            "tree {i} {root:?} {offset}"
        );
        assert_eq!(
            &dst[..expected.len()],
            expected.as_bytes(),
            "tree {i} {root:?} {offset}"
        );
        calls += 1;
    }
    println!("{{\"cst_query\":{calls}}}");
}
