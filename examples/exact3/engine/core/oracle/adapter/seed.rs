// Appended to the standalone test probe only. Cargo never sees this method.
impl Window2D {
    pub fn seed_counters(&mut self, next: u64, version: u64) {
        let session = self.0.get_mut();
        let words = session.copy_words(0).unwrap();
        assert!(session.restore_word(0, words, next, version).unwrap());
    }
}
