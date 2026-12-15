fn can_admit() {
    let limits = [
        spec.max_calls.unwrap_or(u64::MAX),
        spec.max_request_bytes.unwrap_or(u64::MAX),
        spec.max_response_bytes.unwrap_or(u64::MAX),
        spec.max_bytes_out.unwrap_or(u64::MAX),
        spec.max_concurrent.unwrap_or(u32::MAX) as u64,
    ];
    crate::k::ibx_admit(&self.words(), &limits, &debit.words()).unwrap()
}
fn apply() {
    let mut usage = self.words();
    assert!(crate::k::ibx_apply(&mut usage, &debit.words()).unwrap());
    self.load(usage);
}
fn reset_cumulative() {
    let mut usage = self.words();
    assert!(crate::k::ibx_turn_reset(&mut usage).unwrap());
    self.load(usage);
}
