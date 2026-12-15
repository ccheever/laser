include!("graphics_tree.rs");

fn walk<'a>(
    nodes: &[&'a Node],
    owners: &BTreeSet<u32>,
    decide: &mut impl FnMut(&Expr) -> Result<Option<bool>, Limit>,
    hoist: bool,
) -> (Tree<'a>, Option<Vec<u32>>) {
    let mut tree = Tree::default();
    for node in nodes {
        tree.add(node);
    }
    let count = tree.refs.len();
    let mut stack = vec![0; 2 * count];
    let mut folded = vec![0; 2 * count + 1];
    let mut dst = vec![0; 5 * count + 4];
    let mut replies = vec![0; count];
    let owners: Vec<_> = owners.iter().copied().collect();
    loop {
        let status = if hoist {
            cl_ffi::cl_svg_hoist(
                tree.text.as_bytes(),
                &tree.rows,
                &owners,
                &replies,
                &mut stack,
                &mut folded,
                &mut dst,
            )
        } else {
            cl_ffi::cl_svg_constant_children(
                tree.text.as_bytes(),
                &tree.rows,
                &owners,
                &replies,
                &mut stack,
                &mut dst,
            )
        }
        .unwrap();
        match status {
            0 => return (tree, None),
            1 => {
                dst.truncate(1 + dst[0] as usize);
                return (tree, Some(dst));
            }
            3 => {
                let i = dst[0] as usize;
                assert_eq!(replies[i], 0);
                let Node::When { cond, .. } = tree.refs[i] else {
                    panic!()
                };
                replies[i] = code(decide(cond));
            }
            _ => panic!("bad graphics projection {status}"),
        }
    }
}

pub(crate) fn constant_children<'a>(
    nodes: &'a [Node],
    decide: &mut impl FnMut(&Expr) -> Result<Option<bool>, Limit>,
    owners: &BTreeSet<u32>,
) -> Vec<(&'a Node, Option<Limit>)> {
    let (tree, answer) = walk(&nodes.iter().collect::<Vec<_>>(), owners, decide, false);
    answer.unwrap()[1..]
        .chunks_exact(2)
        .map(|pair| {
            (
                tree.refs[pair[0] as usize],
                match pair[1] {
                    0 => None,
                    1 => Some(Limit::Visits),
                    2 => Some(Limit::Depth),
                    3 => Some(Limit::Bytes),
                    _ => panic!(),
                },
            )
        })
        .collect()
}

fn materialize(tree: &Tree, words: &mut std::slice::Iter<'_, u32>) -> Vec<Node> {
    let op = *words.next().unwrap();
    let id = *words.next().unwrap() as usize;
    if op == 1 {
        let Node::When {
            tag, cond, span, ..
        } = tree.refs[id]
        else {
            panic!()
        };
        return vec![Node::When {
            tag: *tag,
            cond: cond.clone(),
            span: *span,
            then: materialize(tree, words),
            otherwise: materialize(tree, words),
        }];
    }
    assert_eq!(op, 0);
    if id == 0 {
        return vec![];
    }
    let Node::Element {
        tag,
        positional,
        attrs,
        span,
        instance,
        ..
    } = tree.refs[0]
    else {
        panic!()
    };
    let children = words
        .take(id)
        .map(|i| tree.refs[*i as usize].clone())
        .collect();
    vec![Node::Element {
        tag: tag.clone(),
        positional: positional.clone(),
        attrs: attrs.clone(),
        span: *span,
        instance: *instance,
        children,
    }]
}

pub(crate) fn hoist_conditional_svg(
    node: &Node,
    decide: &mut impl FnMut(&Expr) -> Result<Option<bool>, Limit>,
    owners: &BTreeSet<u32>,
) -> Option<Node> {
    let (tree, answer) = walk(&[node], owners, decide, true);
    let answer = answer?;
    let mut words = answer[1..].iter();
    let result = materialize(&tree, &mut words);
    assert!(words.next().is_none());
    result.into_iter().next()
}
