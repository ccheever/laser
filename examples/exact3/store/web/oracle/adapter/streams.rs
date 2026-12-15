use crate::k;
impl Stream {
    fn words(self) -> [u64; 6] {
        let mut words = [0; 6];
        for (row, slot) in words.chunks_exact_mut(3).zip(self.staged) {
            if let Some((number, id)) = slot {
                row.copy_from_slice(&[1, number as u64, id]);
            }
        }
        words
    }
    fn restore(&mut self, words: [u64; 6]) {
        for (slot, row) in self.staged.iter_mut().zip(words.chunks_exact(3)) {
            *slot = (row[0] != 0).then_some((row[1] as u32, row[2]));
        }
    }
}
impl Parts {
    fn stage_counts(&self) -> [u64; 7] {
        #[cfg(any(test, feature = "observe"))]
        {
            let c = self.counts.get();
            let [a, b, d, e] = c.made;
            [c.created, c.stagings, c.first_uses, a, b, d, e]
        }
        #[cfg(not(any(test, feature = "observe")))]
        [0; 7]
    }
    fn restore_stage_counts(&self, _words: [u64; 7]) {
        #[cfg(any(test, feature = "observe"))]
        {
            let mut c = self.counts.get();
            [
                c.created,
                c.stagings,
                c.first_uses,
                c.made[0],
                c.made[1],
                c.made[2],
                c.made[3],
            ] = _words;
            self.counts.set(c);
        }
    }
}
