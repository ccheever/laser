fn can_admit() {
    let limits = [
        spec.max_calls.unwrap_or(u64::MAX),
        spec.max_request_bytes.unwrap_or(u64::MAX),
        spec.max_response_bytes.unwrap_or(u64::MAX),
        spec.max_bytes_out.unwrap_or(u64::MAX),
        spec.max_concurrent.unwrap_or(u32::MAX) as u64,
    ];
    crate::k::ibx_admit(&self.0, &limits, &debit.words()).unwrap()
}
fn apply() {
    assert!(crate::k::ibx_apply(&mut self.0, &debit.words()).unwrap());
}
fn reset_cumulative() {
    assert!(crate::k::ibx_turn_reset(&mut self.0).unwrap());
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
