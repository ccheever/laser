// Only the provider's plan query is doubled. The refusal body is
// copied from the stock crate by scripted() in the scratch directory.
mod exact_core_plan {
    pub fn has_app_sources(plan: &bool) -> bool {
        *plan
    }
}
struct CoreEngine(bool);
impl CoreEngine {
    fn plan(&self) -> &bool {
        &self.0
    }
}
fn unlinked_cases() {
    for needs in [false, true] {
        for (tag, bytes) in [None, Some(Vec::new()), Some(b"IBC0".to_vec())]
            .into_iter()
            .enumerate()
        {
            let result = refuse_unlinked_ibc(&CoreEngine(needs), bytes);
            let words = [0, needs as u32, tag as u32];
            let x = words
                .into_iter()
                .flat_map(u32::to_le_bytes)
                .collect::<Vec<_>>();
            let out = result.as_ref().err().map_or(&[0u8][..], |s| s.as_bytes());
            emit(2, &x, out);
        }
    }
}
