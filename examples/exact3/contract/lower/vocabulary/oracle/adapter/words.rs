fn attr_words(file: &File, hatch: bool) -> Vec<(String, Span)> {
    let mut nodes = vec![];
    let mut roots = vec![];
    let mut links: Vec<Vec<u32>> = vec![];
    let mut spans = vec![];
    let mut attrs = vec![];
    let mut text = vec![];
    let mut pending: Vec<(Option<usize>, &Node)> = file
        .components
        .iter()
        .flat_map(|component| component.view.iter().map(|node| (None, node)))
        .collect();
    pending.reverse();
    while let Some((parent, node)) = pending.pop() {
        let id = links.len();
        let wire = u32::try_from(id).unwrap();
        if let Some(p) = parent {
            links[p].push(wire)
        } else {
            roots.push(wire)
        }
        links.push(vec![]);
        let start = spans.len();
        if let Node::Element { attrs: given, .. } = node {
            for a in given {
                let name_start = u32::try_from(text.len()).unwrap();
                text.extend_from_slice(a.name.as_bytes());
                let end = u32::try_from(text.len()).unwrap();
                let literal = if let Expr::Str(value, _) = &a.value {
                    text.extend_from_slice(value.as_bytes());
                    1
                } else {
                    0
                };
                attrs.extend([
                    name_start,
                    end,
                    end,
                    u32::try_from(text.len()).unwrap(),
                    literal,
                    u32::try_from(spans.len()).unwrap(),
                ]);
                spans.push(a.span);
            }
        }
        nodes.extend([
            u32::try_from(start).unwrap(),
            u32::try_from(spans.len() - start).unwrap(),
            0,
            0,
        ]);
        let children: Vec<_> = node.child_lists().flatten().collect();
        pending.extend(children.into_iter().rev().map(|v| (Some(id), v)));
    }
    let mut edges = vec![];
    for (node, children) in nodes.chunks_exact_mut(4).zip(links) {
        node[2] = u32::try_from(edges.len()).unwrap();
        node[3] = u32::try_from(children.len()).unwrap();
        edges.extend(children);
    }
    let mut stack = vec![0; nodes.len() / 4];
    let mut result = vec![0; spans.len() * 3];
    let walk = if hatch {
        crate::cl_ffi::cl_dataset_hatch_words
    } else {
        crate::cl_ffi::cl_dataset_data_words
    };
    let count = walk(
        &text,
        &roots,
        &edges,
        &nodes,
        &attrs,
        &mut stack,
        &mut result,
    )
    .unwrap();
    result[..count as usize * 3]
        .chunks_exact(3)
        .map(|r| {
            (
                String::from_utf8(text[r[0] as usize..r[1] as usize].to_vec()).unwrap(),
                spans[r[2] as usize],
            )
        })
        .collect()
}
