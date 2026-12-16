#[cfg(test)]
#[test]
fn ah_flight_seed_storage_and_settlement() {
    use crate::{FixedMeasure, SafeAreaInsets, Viewport};
    let plan = contract::compile("component App\n  view\n    text \"A\"\n")
        .unwrap()
        .encode();
    let mut session = Session::boot(
        &plan,
        5,
        Viewport {
            width: 390.,
            height: 844.,
            font: 16.,
        },
        SafeAreaInsets::default(),
        FixedMeasure,
    )
    .unwrap();
    session.set_seed_skip_encoder_reset_on_refuse_for_test(true);
    assert!(session.seed_skip_encoder_reset_on_refuse);
    session.set_seed_skip_encoder_reset_on_refuse_for_test(false);
    assert!(!session.seed_skip_encoder_reset_on_refuse);
    assert!(!session.acknowledge_in_flight());
    let first = session.take_and_acknowledge_delta().unwrap();
    assert!(!first.is_empty());
    assert_eq!(session.flight_state(), FlightState::Idle);
    assert_eq!(session.in_flight_seq(), 0);
    assert!(!session.has_pending_revision());
    assert!(session.set_dark(true));
    assert!(session.take_delta().is_some());
    assert!(session.acknowledge_in_flight());
    assert!(!session.acknowledge_in_flight());
    assert!(session.take_and_acknowledge_delta().is_none());
    session.snapshot_back_popped = vec![12, 10];
    session.invalidate_encoder_caches();
    assert_eq!(session.snapshot_back_popped, [12, 10]);
}

#[cfg(test)]
#[test]
fn ah_flight_sequence_limit() {
    use crate::{FixedMeasure, SafeAreaInsets, Viewport};
    let plan = contract::compile("component App\n  view\n    text \"A\"\n")
        .unwrap()
        .encode();
    let mut session = Session::boot(
        &plan,
        17,
        Viewport {
            width: 390.,
            height: 844.,
            font: 16.,
        },
        SafeAreaInsets::default(),
        FixedMeasure,
    )
    .unwrap();
    session.next_flight_seq = u64::MAX - 1;
    assert!(session.take_delta().is_some());
    assert_eq!(session.in_flight_seq(), u64::MAX);
    assert!(session.acknowledge_in_flight());
    assert!(session.set_dark(true));
    let checked = std::panic::catch_unwind(|| std::hint::black_box(u64::MAX) + 1).is_err();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        session.take_delta().is_some()
    }));
    assert_eq!(result.is_err(), checked);
    if checked {
        assert_eq!(session.flight_state(), FlightState::Idle);
        assert_eq!(session.next_flight_seq, u64::MAX);
        assert!(!session.has_pending_revision());
        assert!(session.take_delta().is_none());
    } else {
        assert_eq!(result.unwrap(), true);
        assert!(session.flight_state().is_in_flight());
        assert_eq!(session.in_flight_seq(), 0);
        assert!(session.acknowledge_in_flight());
    }
}
