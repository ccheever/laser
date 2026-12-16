// Appended in the observation binary only. Probe private registration
// counts, including entries whose JS callback was already deleted.
pub mod ledger {
    use super::*;
    pub fn counts() -> (usize, usize) {
        SURFACE_CTX.with(|cell| {
            let mut context = cell.borrow_mut();
            let Some(ctx) = context.as_mut() else {
                return (0, 0);
            };
            COUNTS
        })
    }
}
