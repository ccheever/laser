// Tokens stay intact. Only the owning renderer knows their Ord fields.
pub(crate) fn seek<K: Ord, V>(slots: &[(K, V)], key: &K, op: u32) -> (u32, usize) {
    let mut state = [0; 3];
    let mut reply = 0;
    loop {
        let request =
            crate::g2::g2_seek(slots.len().try_into().unwrap(), op, reply, &mut state).unwrap();
        let at = state[2] as usize;
        match request {
            0 => unreachable!(),
            1 => {
                reply = match slots[at].0.cmp(key) {
                    std::cmp::Ordering::Less => 1,
                    std::cmp::Ordering::Equal => 2,
                    std::cmp::Ordering::Greater => 3,
                }
            }
            _ => return (request, at),
        }
    }
}

impl GlyphCache {
    pub(crate) fn get(&self, id: PayloadId) -> Option<&[u8; PAYLOAD]> {
        match seek(&self.slots, &id, 0) {
            (3, i) => Some(&self.slots[i].1),
            (2, _) => None,
            _ => unreachable!(),
        }
    }
    pub(crate) fn insert(&mut self, id: PayloadId, bytes: [u8; PAYLOAD], _indexed: bool) {
        #[cfg(debug_assertions)]
        {
            let n = crate::g2::g2_index_seed(_indexed, id.index()).unwrap();
            if n != 0 {
                self.indexed.resize(n.try_into().unwrap(), 0);
            }
        }
        match seek(&self.slots, &id, 1) {
            (4, i) => self.slots.insert(i, (id, bytes)),
            (5, i) => self.slots[i] = (id, bytes),
            _ => unreachable!(),
        }
    }
    pub(crate) fn remove(&mut self, id: PayloadId) {
        let (action, i) = seek(&self.slots, &id, 2);
        if matches!(action, 6 | 7) {
            self.slots.remove(i);
        }
        if matches!(action, 7 | 8) {
            self.slots.shrink_to_fit();
            #[cfg(debug_assertions)]
            {
                self.indexed = Vec::new();
            }
        }
    }
}
