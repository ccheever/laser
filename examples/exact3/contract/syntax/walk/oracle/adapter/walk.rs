use walk_ffi as k;
#[derive(Clone, Copy, Debug, Default)]
pub struct Binds<'a> {
    names: &'a [String],
    index: Option<&'a String>,
}
impl<'a> Binds<'a> {
    fn pack(self) -> (Doc<'a>, u32, u32) {
        let mut d = Doc::default();
        let names = d.params(self.names);
        let index = self.index.map_or(NIL, |s| d.word(s));
        (d, names, index)
    }
    pub fn iter(self) -> impl Iterator<Item = &'a str> {
        let (d, names, index) = self.pack();
        let mut i = 0;
        std::iter::from_fn(move || {
            let id = k::cs_binds_at(names, NIL, index, i, &d.ranges, &d.edges).unwrap();
            let word = d.words.get(&id)?;
            i += 1;
            Some(word.as_str())
        })
    }
    pub fn is_empty(self) -> bool {
        let (d, names, index) = self.pack();
        k::cs_binds_is_empty(names, NIL, index, &d.ranges).unwrap()
    }
    pub fn contains(self, name: &str) -> bool {
        let (d, names, index) = self.pack();
        k::cs_binds_contains(
            names,
            NIL,
            index,
            &d.ranges,
            &d.edges,
            &d.bytes,
            name.as_bytes(),
        )
        .unwrap()
    }
}
impl<'a> Doc<'a> {
    fn binds(&self, x: &[u32]) -> Binds<'a> {
        let names = if x[1] != NIL {
            std::slice::from_ref(self.words[&x[1]])
        } else {
            self.names.get(&x[2]).copied().unwrap_or_default()
        };
        Binds {
            names,
            index: self.words.get(&x[3]).copied(),
        }
    }
    fn collect(&self, mode: u32, root: u32) -> Vec<u32> {
        let n = self.rows.len() / 4;
        // Preorder emits one ID per row. Direct cursors emit six words
        // per result, with up to two extra empty immutable list slots.
        let words = if mode >= 5 { n } else { (n + 2) * 6 };
        wire_append(0, words);
        let mut dst = vec![0; words];
        let count = k::cs_walk_collect(
            mode,
            root,
            false,
            &self.rows,
            &self.cells,
            &self.ranges,
            &self.edges,
            &mut vec![0; n],
            &mut dst,
        )
        .unwrap();
        assert_ne!(count, NIL);
        dst.truncate(count as usize);
        dst
    }
}
impl Node {
    pub fn scoped_child_lists(&self) -> ScopedChildLists<'_> {
        if let Node::MatchArms { arms, .. } = self {
            return ScopedChildLists::Arms(arms.iter());
        }
        let mut p = Shared::default();
        let id = p.node(self);
        let items =
            p.d.collect(0, id)
                .chunks_exact(6)
                .map(|x| {
                    (
                        p.lists.get(&x[0]).copied().unwrap_or_default(),
                        p.d.binds(x),
                    )
                })
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
        ScopedChildLists::Fixed {
            items,
            front: 0,
            back: 2,
        }
    }
    pub fn scoped_child_lists_mut(&mut self) -> ScopedChildListsMut<'_> {
        if let Node::MatchArms { arms, .. } = self {
            return ScopedChildListsMut::Arms(arms.iter_mut());
        }
        let mut p = Unique::default();
        let id = p.node(self);
        let items = p.d.collect(1, id);
        let mut iter = items
            .chunks_exact(6)
            .map(|x| (p.lists.remove(&x[0]).unwrap(), p.d.binds(x)));
        ScopedChildListsMut::Fixed {
            first: iter.next(),
            second: iter.next(),
        }
    }
    pub fn child_lists(&self) -> ChildLists<'_> {
        ChildLists(self.scoped_child_lists())
    }
    pub fn child_lists_mut(&mut self) -> ChildListsMut<'_> {
        ChildListsMut(self.scoped_child_lists_mut())
    }
    pub fn children(&self) -> impl Iterator<Item = &Node> {
        let mut p = Shared::default();
        let id = p.node(self);
        p.d.collect(2, id)
            .chunks_exact(6)
            .map(|x| p.nodes[&x[0]])
            .collect::<Vec<_>>()
            .into_iter()
    }
    pub fn exprs(&self) -> impl Iterator<Item = &Expr> {
        let mut p = Shared::default();
        let id = p.node(self);
        p.d.collect(3, id)
            .chunks_exact(6)
            .map(|x| p.exprs[&x[0]])
            .collect::<Vec<_>>()
            .into_iter()
    }
    pub fn walk(nodes: &[Node]) -> Walk<'_> {
        let mut p = Shared {
            deep: true,
            ..Default::default()
        };
        let id = p.nodes(nodes);
        Walk(
            p.d.collect(5, id)
                .iter()
                .map(|i| p.nodes[i])
                .collect::<Vec<_>>()
                .into_iter(),
        )
    }
}
impl Expr {
    pub fn scoped_operands(&self) -> impl Iterator<Item = (&Expr, Binds<'_>)> {
        let mut p = Shared::default();
        let id = p.rootexpr(self);
        p.d.collect(4, id)
            .chunks_exact(6)
            .map(|x| (p.exprs[&x[0]], p.d.binds(x)))
            .collect::<Vec<_>>()
            .into_iter()
    }
    pub fn scoped_operands_mut(&mut self) -> impl Iterator<Item = (&mut Expr, Binds<'_>)> {
        let mut p = Unique::default();
        let id = p.rootexpr(self);
        p.d.collect(4, id)
            .chunks_exact(6)
            .map(|x| (p.exprs.remove(&x[0]).unwrap(), p.d.binds(x)))
            .collect::<Vec<_>>()
            .into_iter()
    }
    pub fn operands(&self) -> impl Iterator<Item = &Expr> {
        self.scoped_operands().map(|x| x.0)
    }
    pub fn operands_mut(&mut self) -> impl Iterator<Item = &mut Expr> {
        self.scoped_operands_mut().map(|x| x.0)
    }
    pub fn walk(&self) -> impl Iterator<Item = &Expr> {
        let mut p = Shared {
            deep: true,
            ..Default::default()
        };
        let id = p.rootexpr(self);
        p.d.collect(6, id)
            .iter()
            .map(|i| p.exprs[i])
            .collect::<Vec<_>>()
            .into_iter()
    }
}
