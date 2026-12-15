include!("graphics_tree.rs");
use crate::svg::{constant_children, hoist_conditional_svg, plain_svg};
use contract_syntax::Span;

fn capture(nodes: &[Node], owners: &BTreeSet<u32>, hoist: bool, fault: u32) {
    let mut tree = Tree::default();
    for node in nodes {
        tree.add(node)
    }
    let mut replies = vec![0; tree.refs.len()];
    let mut calls = Vec::new();
    let mut decide = |e: &Expr| {
        let i = tree
            .refs
            .iter()
            .position(|n| matches!(n,Node::When{cond,..} if std::ptr::eq(cond,e)))
            .unwrap();
        let r = match fault {
            1 => Err(Limit::Visits),
            2 => Err(Limit::Depth),
            3 => Err(Limit::Bytes),
            _ => crate::keyframes::condition(e, &|_| None, &mut 0),
        };
        replies[i] = code(r);
        calls.push(i);
        r
    };
    fn encode(tree: &Tree, nodes: &[Node], out: &mut Vec<u32>) {
        if let [Node::When {
            then,
            otherwise,
            tag,
            ..
        }] = nodes
        {
            let i = tree
                .refs
                .iter()
                .position(|n| matches!(n,Node::When{tag:t,..} if t==tag))
                .unwrap();
            out.extend([1, u32::try_from(i).unwrap()]);
            encode(tree, then, out);
            encode(tree, otherwise, out);
        } else {
            let list = match nodes {
                [Node::Element { children, .. }] => children.as_slice(),
                [] => &[],
                _ => unreachable!(),
            };
            out.extend([0, u32::try_from(list.len()).unwrap()]);
            for n in list {
                out.push(tree.refs.iter().position(|v| **v == *n).unwrap() as u32)
            }
        }
    }
    let mut result = vec![];
    let success = if hoist {
        if let Some(n) = hoist_conditional_svg(&nodes[0], &mut decide, owners) {
            encode(&tree, &[n], &mut result);
            true
        } else {
            false
        }
    } else {
        for (node, limit) in constant_children(nodes, &mut decide, owners) {
            let i = tree
                .refs
                .iter()
                .position(|n| std::ptr::eq(*n, node))
                .unwrap();
            result.extend([u32::try_from(i).unwrap(), limit.map_or(0, |l| code(Err(l)) - 3)]);
        }
        true
    };
    println!(
        "VECTOR {}",
        serde_json::json!([
            "tree",
            tree.text,
            tree.rows,
            owners,
            replies,
            hoist,
            success,
            result,
            calls,
            plain_svg(nodes, owners)
        ])
    );
}

fn inspect(view: &[Node], owners: &[contract_syntax::inline::Owner]) {
    let tags = owners
        .iter()
        .filter_map(|o| {
            if let contract_syntax::inline::Owner::Arm { tag, .. } = o {
                Some(*tag)
            } else {
                None
            }
        })
        .collect();
    let Node::Element { children, .. } = &view[0] else {
        panic!()
    };
    capture(view, &tags, true, 0);
    capture(children, &tags, false, 0);
}
fn element(tag: &str, children: Vec<Node>, i: u32) -> Node {
    Node::Element {
        tag: tag.into(),
        positional: vec![],
        attrs: vec![],
        children,
        span: Span::at(i, 1, 2, 0),
        instance: i,
    }
}
fn branch(i: u32, then: Vec<Node>, otherwise: Vec<Node>) -> Node {
    Node::When {
        tag: i,
        cond: Expr::Ident("dynamic".into(), Span::default()),
        then,
        otherwise,
        span: Span::at(i, 1, 2, 0),
    }
}
#[test]
fn generated() {
    let empty = BTreeSet::new();
    for depth in [1, 2, 3, 30, 31, 32, 33] {
        for tail in [0, 1, 2] {
            let mut list = (0..tail)
                .map(|i| element("line", vec![], 100 + i))
                .collect();
            for i in 1..=depth {
                list = vec![branch(i, vec![element("g", vec![], i)], list)];
            }
            capture(&[element("svg", list, 0)], &empty, true, 0);
        }
    }
    for name in [
        "line", "rect", "path", "g", "polyline", "polygon", "circle", "ellipse", "filter", "svg",
        "",
    ] {
        let inner = branch(2, vec![element(name, vec![], 1)], vec![]);
        let mut a = branch(1, vec![inner], vec![element("rect", vec![], 2)]);
        for kind in [None, Some(true), Some(false)] {
            if let Some(b) = kind {
                if let Node::When { cond, .. } = &mut a {
                    *cond = Expr::Bool(b, Span::default())
                }
            }
            let list = vec![a.clone()];
            for f in 0..4 {
                capture(&list, &empty, false, f);
                capture(&[element("svg", list.clone(), 0)], &empty, true, f);
            }
        }
    }
    capture(&[element("g", vec![], 0)], &empty, true, 0);
    capture(&[Node::Empty(Span::default())], &empty, true, 0);
}
