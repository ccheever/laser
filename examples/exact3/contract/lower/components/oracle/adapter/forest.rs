// Borrow the unexpanded component. K supplies the list boundaries,
// node order and lexical visibility. The syntax provider supplies
// just the lists, their new binders and operand-local reads.
pub(crate) fn view_projection(c: &Component, scoped: bool) -> (Vec<&Node>, BTreeSet<&str>) {
    struct View<'a> {
        nodes: Vec<Option<&'a Node>>,
        tree: Vec<u32>,
        reads: Vec<u32>,
        pairs: Vec<u32>,
        words: Vec<&'a str>,
        book: Occurrences,
        scoped: bool,
    }
    impl<'a> View<'a> {
        fn word(&mut self, n: &'a str) -> u32 {
            self.words.push(n);
            self.book.add(n.as_bytes())
        }
        fn operand(&mut self, e: &'a Expr) {
            if !self.scoped {
                return;
            }
            let mut free = BTreeSet::new();
            expr_reads(e, &mut free, &mut Vec::new());
            for n in free {
                let id = self.word(n);
                self.reads.push(id);
            }
        }
        fn row(&mut self, node: Option<&'a Node>, kind: u32, width: usize) {
            self.nodes.push(node);
            self.tree.extend([
                kind,
                width as u32,
                self.pairs.len() as u32,
                self.reads.len() as u32,
            ]);
        }
        fn list(&mut self, nodes: &'a [Node]) {
            self.row(None, 13, nodes.len());
            for node in nodes {
                let mut key = None;
                if self.scoped {
                    match node {
                        Node::Each { list, key: k, .. } => {
                            self.operand(list);
                            key = Some(k);
                        }
                        Node::Element {
                            positional, attrs, ..
                        } => {
                            for e in positional.iter().chain(
                                attrs
                                    .iter()
                                    .flat_map(contract_syntax::inline::attribute_values),
                            ) {
                                self.operand(e)
                            }
                        }
                        _ => {
                            for e in node.exprs() {
                                self.operand(e)
                            }
                        }
                    }
                }
                let count = match node {
                    Node::When { .. } | Node::Match { .. } => 2,
                    Node::MatchArms { arms, .. } => arms.len(),
                    Node::Children { .. } | Node::Empty(_) | Node::Hole(_) | Node::Slot { .. } => 0,
                    _ => 1,
                };
                self.row(Some(node), tx_tree::kind(node), count);
                for (body, binds) in node.scoped_child_lists().take(count) {
                    if self.scoped {
                        for n in binds.iter() {
                            let id = self.word(n);
                            // One borrowed unknown type for name-only analysis.
                            self.pairs.extend([id, 0]);
                        }
                        if let Some(k) = key.take() {
                            self.operand(k)
                        }
                    }
                    self.list(body);
                }
            }
        }
    }
    let mut v = View {
        nodes: vec![],
        tree: vec![],
        reads: vec![],
        pairs: vec![],
        words: vec![],
        book: Occurrences::default(),
        scoped,
    };
    v.list(&c.view);
    let (ids, reps) = v.book.resolve(false);
    for id in v.pairs.iter_mut().step_by(2).chain(&mut v.reads) {
        *id = ids[*id as usize];
    }
    let mut mask = vec![0; reps.len()];
    let mut order = vec![0; v.nodes.len()];
    let used =
        cl_ffi::ffi::cl_components_forest(1, 0, &v.tree, &v.pairs, &v.reads, &mut mask, &mut order)
            .unwrap();
    assert_ne!(used, u32::MAX);
    let nodes = order[..used as usize]
        .iter()
        .map(|&i| v.nodes[i as usize].unwrap())
        .collect();
    let names = reps
        .into_iter()
        .zip(mask)
        .filter_map(|(i, yes)| (yes != 0).then_some(v.words[i as usize]))
        .collect();
    (nodes, names)
}
