impl Column {
    pub fn schema_extent(&self) -> usize {
        self.shared.whole();
        self.close();
        self.sides.len()
    }
    pub fn schema_window(&self, page: usize, w: usize) -> ([u64; 8], [u64; 64]) {
        let mut meta = [0; 8];
        let mut stamps = [0; 64];
        meta[7] = self.page_word(page, w);
        if let Some(side) = self.sides.get(page) {
            meta[..7].copy_from_slice(&[
                self.newest.get(),
                side.newest.get(),
                side.floor.get(),
                side.from[0].get(),
                side.from[1].get(),
                side.recent[0][w].get(),
                side.recent[1][w].get(),
            ]);
            if let Some(word) = side.marks.get(w * 64..w * 64 + 64) {
                for (stamp, cell) in stamps.iter_mut().zip(word) {
                    *stamp = cell.get();
                }
            }
        }
        (meta, stamps)
    }
}
