//! Pointer command facade.
use super::*;
impl GestureArena {
    /// Contact down and hit chain.
    pub fn step_down(
        &mut self,
        s: PointerSample,
        hits: &[u64],
    ) -> Result<Vec<GestureEvent>, GestureError> {
        self.apply(9, &sample_row(s, hits))
    }
    /// Subsequent sample.
    pub fn step(&mut self, s: PointerSample) -> Result<Vec<GestureEvent>, GestureError> {
        self.apply(10, &sample_row(s, &[]))
    }
}
