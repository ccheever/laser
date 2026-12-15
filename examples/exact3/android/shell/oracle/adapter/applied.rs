// These opaque typed handles keep the same stamp address across snapshots.
// K issues all allocation, iteration and prefix-transfer indices.
#[derive(Clone)]
pub(super) struct AppliedLifecycle {
    state: [u32; 2],
    slots: [Option<Arc<[u64; 4]>>; 64],
}
impl Default for AppliedLifecycle {
    fn default() -> Self {
        Self {
            state: [0; 2],
            slots: std::array::from_fn(|_| None),
        }
    }
}
impl AppliedLifecycle {
    pub(super) fn push(&mut self, stamp: StampedLifecycle) {
        let slot = ash::ash_history(&mut self.state, true, 0).unwrap();
        assert_ne!(slot, u32::MAX);
        let (tag, payload) = pack(stamp.edge);
        let mut row = [0; 4];
        assert!(ash::ash_stamp(&mut row, tag, payload, stamp.at_ns, stamp.input_ns).unwrap());
        self.slots[slot as usize] = Some(Arc::new(row));
    }
    pub(super) fn len(&self) -> usize {
        self.state[1] as usize
    }
    pub(super) fn is_empty(&self) -> bool {
        self.len() == 0
    }
    #[cfg(test)]
    pub(super) fn newest_first(&self) -> impl Iterator<Item = &[u64; 4]> {
        (0..self.state[1]).map(|i| {
            let slot = ash::ash_history_slot(self.state[0], self.state[1], i, true).unwrap();
            self.slots[slot as usize].as_deref().unwrap()
        })
    }
    pub(super) fn take_prefix(&mut self, count: Option<usize>) -> VecDeque<StampedLifecycle> {
        let n = u32::try_from(count.unwrap_or(self.len())).unwrap();
        let head = ash::ash_history(&mut self.state, false, n).unwrap();
        assert_ne!(head, u32::MAX);
        (0..n)
            .map(|i| {
                let slot = ash::ash_history_slot(head, n, i, false).unwrap();
                let row = self.slots[slot as usize].take().unwrap();
                StampedLifecycle { edge: unpack(row[0], row[1]), at_ns: row[2], input_ns: row[3] }
            })
            .collect()
    }
}
