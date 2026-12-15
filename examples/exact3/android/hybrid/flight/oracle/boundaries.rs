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
}
