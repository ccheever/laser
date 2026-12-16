
// One contiguous loan for the API's &Turn iterators. K owns the live
// handle prefix, assignment, absolute watermark and release decision.
pub(super) struct OriginTurns {
    pub(super) store: ce_bindings::CeTurnStore,
    pub(super) handles: Vec<u32>,
    payload: Vec<Turn>,
}

impl Default for OriginTurns {
    fn default() -> Self {
        Self {
            store: ce_bindings::ce_origin_store().unwrap(),
            handles: Vec::new(),
            payload: Vec::new(),
        }
    }
}

impl OriginTurns {
    pub(super) fn push(&mut self, turn: Turn) {
        self.handles.push(0);
        let id = ce_bindings::ce_origin_append(&mut self.store, &mut self.handles, turn.index)
            .unwrap();
        assert_eq!(id as usize, self.handles.len());
        self.payload.push(turn);
    }

    fn release(&mut self, before: u64) -> usize {
        let mut released = Vec::new();
        released.resize(self.handles.len(), 0);
        let n = ce_bindings::ce_origin_discard(
            &mut self.store, &mut self.handles, before, &mut released,
        ).unwrap() as usize;
        assert!(n <= released.len());
        self.payload.drain(..n);
        self.handles.truncate(self.store.count as usize);
        n
    }
}

impl core::ops::Deref for OriginTurns {
    type Target = Vec<Turn>;
    fn deref(&self) -> &Self::Target { &self.payload }
}
impl core::ops::DerefMut for OriginTurns {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.payload }
}
impl core::ops::Deref for TurnLog {
    type Target = ce_bindings::CeTurnLog;
    fn deref(&self) -> &Self::Target { &self.turns.store.log }
}
