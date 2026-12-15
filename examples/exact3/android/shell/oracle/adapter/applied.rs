// These opaque typed handles keep the same stamp address across snapshots.
// K issues all allocation, iteration and prefix-transfer indices.
#[derive(Clone)]
pub(super) struct AppliedLifecycle {
    state: [u32; 2],
    slots: [Option<Arc<StampedLifecycle>>; 64],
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
        self.slots[slot as usize] = Some(Arc::new(stamp));
    }
    pub(super) fn len(&self) -> usize {
        self.state[1] as usize
    }
    pub(super) fn is_empty(&self) -> bool {
        self.len() == 0
    }
    #[cfg(test)]
    pub(super) fn newest_first(&self) -> impl Iterator<Item = &StampedLifecycle> {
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
                *self.slots[slot as usize].take().unwrap()
            })
            .collect()
    }
}
