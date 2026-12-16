struct NodeCursor<'a> {
    tree: &'a StyleTree,
    ids: &'a [u32],
    range: k::KsChildCursor,
}
impl<'a> NodeCursor<'a> {
    fn read(&mut self, reverse: bool) -> Option<StyleNodeRef<'a>> {
        let answer = k::ks_tree_child(&mut self.range, self.ids, reverse).unwrap();
        let id = answer as u32;
        match answer >> 32 {
            0 => None,
            1 => Some(
                self.tree
                    .node(id)
                    .unwrap_or_else(|| panic!("{}", graph_error(13, id))),
            ),
            _ => panic!("invalid child cursor"),
        }
    }
}
impl<'a> Iterator for NodeCursor<'a> {
    type Item = StyleNodeRef<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        self.read(false)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = (self.range.back - self.range.front) as usize;
        (n, Some(n))
    }
}
impl DoubleEndedIterator for NodeCursor<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.read(true)
    }
}
impl ExactSizeIterator for NodeCursor<'_> {}
