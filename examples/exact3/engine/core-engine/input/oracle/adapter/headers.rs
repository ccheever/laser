/// PublicationState.covered_headers: the lead's CeCoveredSlots over a capacity
/// the view lends. K orders, tests, erases and replaces; Rust holds the words.
pub(crate) struct CoveredHeaders {
    set: input_k::CeCoveredSlots,
    slots: Vec<u64>,
}
impl Default for CoveredHeaders {
    fn default() -> Self {
        Self { set: input_k::ce_input_headers_clear().unwrap(), slots: Vec::new() }
    }
}
fn header_key(s: exact_core::SlotId) -> u64 {
    (u64::from(s.generation) << 32) | u64::from(s.slot)
}
impl CoveredHeaders {
    pub(crate) fn clear(&mut self) {
        self.set = input_k::ce_input_headers_clear().unwrap();
    }
    /// Whether a scroll must walk its ancestors at all.
    pub(crate) fn walk(&self) -> bool {
        input_k::ce_input_headers_walk(self.set).unwrap()
    }
    /// Erase the covered headers on a leaf-to-root path. Returns them in path order.
    pub(crate) fn leave(&mut self, path: &[exact_core::SlotId]) -> Vec<exact_core::SlotId> {
        let keys: Vec<u64> = path.iter().copied().map(header_key).collect();
        let mut found = vec![0; keys.len()];
        let n = input_k::ce_input_headers_leave(&mut self.set, &mut self.slots, &keys, &mut found).unwrap();
        assert_ne!(n, u32::MAX);
        found[..n as usize].iter().map(|&i| path[i as usize]).collect()
    }
    /// Install the next set, given in SlotId order. Returns the leaving and
    /// entering slots when K reports a change.
    pub(crate) fn publish(
        &mut self,
        next: impl Iterator<Item = exact_core::SlotId>,
    ) -> Option<(Vec<exact_core::SlotId>, Vec<exact_core::SlotId>)> {
        let next: Vec<u64> = next.map(header_key).collect();
        if self.slots.len() < next.len() {
            self.slots.resize(next.len(), 0);
        }
        let mut left = vec![0; self.set.count as usize];
        let mut joined = vec![0; next.len()];
        let slot = |k: &u64| exact_core::SlotId { slot: *k as u32, generation: (*k >> 32) as u32 };
        match input_k::ce_input_headers_replace(&mut self.set, &mut self.slots, &next, &mut left, &mut joined).unwrap() {
            1 => None,
            2 => Some((
                left[..self.set.leaving as usize].iter().map(slot).collect(),
                joined[..self.set.entering as usize].iter().map(slot).collect(),
            )),
            _ => unreachable!("covered headers refused an ordered set"),
        }
    }
}
