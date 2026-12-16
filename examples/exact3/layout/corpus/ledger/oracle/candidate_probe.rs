fn scope_from_k(n: &Node, parent: Display) -> bool {
    let props: Vec<_> = n.properties.iter().map(|p| p.kind() as i32).collect();
    crate::lc::lc_reduce_alignment_in_scope(n.display() as i32, parent as i32, &props).unwrap()
}
pub fn candidates_against(mut doc: Node, index: usize) {
    number(&mut doc, &mut 0);
    let mut nodes = Vec::new();
    visit_with_parent(&doc, Display::Block, &mut nodes);
    let (n, parent) = nodes[index % nodes.len()];
    let w = Witness {
        id: n.reduction_id,
        display: n.display(),
        parent,
        edge: "width",
        change: Change::Delta(-1),
    };
    assert_eq!(
        from_k(&doc, w),
        collect_candidates(&doc, w),
        "edits {index}"
    );
    for (node, p) in nodes {
        assert_eq!(scope_from_k(node, p), alignment_in_scope(node, p));
    }
}
pub fn text_changes(text: String) {
    let node = Node {
        text,
        ..Default::default()
    };
    let mut expected = Vec::new();
    if !node.text.is_empty() {
        expected.push([6, 0, 0]);
        expected.extend(node.text.char_indices().map(|(i, _)| [7, i as u32, 0]));
        if node.text != "X" {
            expected.push([8, 0, 0])
        }
    }
    assert_eq!(choices(&node, 0), expected);
}

pub fn target_words(doc: Node, difference: Difference) -> [i64; 5] {
    let r = Reduced {
        document: doc,
        expected: vec![],
        actual: vec![],
        difference,
    };
    let w = r.witness();
    [
        w.id as i64,
        w.display as i64,
        w.parent as i64,
        crate::adapter::edge_id(w.edge),
        match w.change {
            Change::Delta(n) => n,
            Change::Presence(..) => 0x100000000,
        },
    ]
}
pub fn assign(n: &mut Node, next: &mut usize) {
    number(n, next)
}
