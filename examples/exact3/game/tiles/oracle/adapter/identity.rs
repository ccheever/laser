impl PayloadId {
    pub fn tile_words(self) -> [u64; 3] {
        [
            self.renderer,
            (self.owner as u64) << 32 | self.index as u64,
            (self.generation as u64) << 32 | self.len as u64,
        ]
    }
}
