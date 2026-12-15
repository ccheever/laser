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
