impl<C> Loader<C> {
    pub fn new(limit: usize) -> Self {
        Self {
            state: core::State::new(limit),
        }
    }
    pub fn with_cache_ceiling(limit: usize, cache: usize) -> Self {
        Self {
            state: core::State::with_cache_ceiling(limit, cache),
        }
    }
    pub fn complete(&mut self, token: &Exchange, r: Reply, now: Time) -> Verdict {
        self.state.complete(token, r, now)
    }
    pub fn close(&mut self) {
        self.state.close()
    }
}
impl<C: Clone + std::fmt::Debug> Loader<C> {
    pub fn pump<E: Engine<Capability = C>, T: Transport>(
        &mut self,
        e: &mut E,
        t: &mut T,
        now: Time,
    ) -> Vec<(Exchange, Verdict)> {
        self.state.pump(e, t, now)
    }
}
impl<C> Drop for Loader<C> {
    fn drop(&mut self) {
        self.state.close()
    }
}
