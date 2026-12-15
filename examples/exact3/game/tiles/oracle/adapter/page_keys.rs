// Expose only page loans, never the map's changes, sorting or equality.
impl<V: Data + Copy + 'static> PagedMap<[i32; 2], V> {
    pub fn tile_span(&self) -> u32 {
        self.rows().tile_span()
    }
    pub fn tile_shared(&self, before: &Self, at: u32) -> bool {
        self.rows().tile_shared(before.rows(), at)
    }
    pub fn tile_keys(&self, at: u32, dst: &mut Vec<i32>) {
        dst.clear();
        let rows = self.rows();
        for i in at..at.saturating_add(rows.tile_span()).min(rows.len()) {
            dst.extend_from_slice(&rows.get(i).unwrap().key);
        }
    }
    #[cfg(debug_assertions)]
    pub fn tile_probes(&self, n: u64) {
        self.work().add(exact_game_store::Count::RowMarksProbed, n);
    }
}
