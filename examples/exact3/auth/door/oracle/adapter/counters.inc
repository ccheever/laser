// Only K can request this translation. Use the same Rust addition as the
// original, including builds overriding overflow checks independently of
// debug assertions. A checked panic leaves the lent state unchanged.
fn confirm_wrap(previous: u64) {
    assert_eq!(previous, u64::MAX);
    assert_eq!(previous + 1, 0);
}

pub(crate) fn start_attempt(state: &mut [u64; 5]) -> (bool, bool) {
    let previous = state[0];
    let available = ad_bindings::ad_attempt(state, 0, 0, 0, false).unwrap();
    if !available && state[0] == previous {
        confirm_wrap(previous);
        return (
            !ad_bindings::ad_attempt(state, 0, 0, 0, true).unwrap(),
            true,
        );
    }
    (!available, false)
}

pub(crate) fn issue_refresh(
    flight: &mut [u64; 6],
    hi: u64,
    lo: u64,
    revision: u64,
    turn: u64,
) -> u64 {
    let id = ad_bindings::ad_issue(flight, hi, lo, revision, turn, false).unwrap();
    if id != 0 {
        return id;
    }
    assert_eq!(flight[1], 0);
    confirm_wrap(flight[0]);
    ad_bindings::ad_issue(flight, hi, lo, revision, turn, true).unwrap()
}

pub(crate) fn next_visit(state: &mut [u64; 4]) -> u32 {
    let event = if cfg!(debug_assertions) { 3 } else { 5 };
    let action = ad_bindings::ad_sweep(state, event, false, 0, 0, 0).unwrap();
    if action != 4 {
        return action;
    }
    confirm_wrap(state[3]);
    ad_bindings::ad_sweep(state, 6, false, 0, 0, 0).unwrap()
}
