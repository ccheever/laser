pub(crate) struct Roots(Live);
impl Default for Roots {
    fn default() -> Self {
        Self(Live::new())
    }
}
impl Roots {
    fn ordered(input: &[u32]) -> Vec<u32> {
        node_index(&Live::new(), input).0
    }
    fn reading(input: &[u32]) -> Self {
        let ids = Self::ordered(input);
        let mut roots = Self::default();
        roots.publish(&ids, &vec![1; ids.len()]);
        roots
    }
    fn ids(&self) -> Vec<u32> {
        node_index(&self.0, &[]).0
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.ids().is_empty()
    }
    pub(crate) fn contains(&self, id: &u32) -> bool {
        self.0.contains(*id)
    }
    fn publish(&mut self, ids: &[u32], flags: &[u32]) {
        self.0.publish(ids, flags);
    }
    fn clear(&mut self) {
        self.0.clear()
    }
}

// A mark is a node row with no payload. Taking this bank at the
// start of a flush leaves an independent directory for reentry.
pub(crate) struct Marks(Vec<u32>);
impl Default for Marks {
    fn default() -> Self {
        let mut words = vec![u32::MAX];
        assert!(k::ah_index_reset(&mut words).unwrap());
        Self(words)
    }
}
impl Marks {
    fn edit(&mut self, id: u32, erase: bool) {
        loop {
            let needed = k::ah_index_set(&mut self.0, &mut [], id, &[], erase).unwrap();
            if needed == 0 {
                return;
            }
            assert_ne!(needed, u64::MAX);
            self.0.resize((needed >> 32) as usize, 0);
        }
    }
    fn contains(&self, id: &u32) -> bool {
        k::ah_index_get(&self.0, 0, *id).unwrap() != u64::MAX
    }
}
