// Test-only projections in the module containing the unmodified Rust bodies.
impl Submission {
    pub(super) fn observe(&self) -> (u32, usize, usize) {
        (
            self.buffer.id(),
            self.buffer.sampleCount(),
            self.passes.capacity(),
        )
    }
    pub(super) fn observed_samples(&self) -> usize {
        self.passes.len() * 2
    }
    pub(super) fn observed_buffer(&self) -> &Obj<dyn MTLCounterSampleBuffer> {
        &self.buffer
    }
}
