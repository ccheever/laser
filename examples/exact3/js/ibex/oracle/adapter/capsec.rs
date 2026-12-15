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
fn reset_turn() {
    self.live
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .transition(1, &self.policy);
}
fn reset_session() {
    let mut state = self.live.lock().unwrap_or_else(|e| e.into_inner());
    state.transition(2, &self.policy);
    state.session_epoch
}
fn revoke_all() {
    let (action, session_epoch) = {
        let mut state = self.live.lock().unwrap_or_else(|e| e.into_inner());
        (state.transition(3, &self.policy), state.session_epoch)
    };
    match action {
        3 => {
            let vm_epoch = vm.revoke_all_caps();
            on_transport_teardown();
            RevocationReport {
                session_epoch,
                vm_epoch,
            }
        }
        _ => unreachable!(),
    }
}
