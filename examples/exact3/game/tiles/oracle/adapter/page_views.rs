// Scratch-only borrow of physical storage metadata. Page identities
// are valid only while both maps are borrowed.
impl<T: Data + Copy + 'static> PagedVec<T> {
    pub fn tile_span(&self) -> u32 {
        self.kind.rows as u32
    }
    pub fn tile_shared(&self, before: &Self, at: u32) -> bool {
        at < self.len && at < before.len && std::ptr::eq(self.leaf(at), before.leaf(at))
    }
}
