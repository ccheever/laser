#[test]
fn ah_pause_at_due_time_retires_arm() {
    let plan = compile_plan(TIMER_APP);
    let mut session = Session::boot(
        &plan,
        1,
        viewport(),
        SafeAreaInsets::default(),
        FixedMeasure,
    )
    .unwrap();
    session.set_test_clock_ms(0.0);
    session.take_and_acknowledge_delta().unwrap();
    let arm = session.next_deadline().unwrap();
    session.set_test_clock_ms(arm.at_ms);
    session.set_clock_paused_for_test(true);
    assert_eq!(session.wake_deadline(arm.token, 250), WakeOutcome::Ignored);
    session.set_clock_paused_for_test(false);
    assert!(matches!(
        exact_android::failure_kind_from_wire(2),
        exact_engine_api::FailureKind::Timeout
    ));
}

#[test]
fn ah_stale_then_due_without_query() {
    let plan = compile_plan(TIMER_APP);
    let mut session = Session::boot(
        &plan,
        1,
        viewport(),
        SafeAreaInsets::default(),
        FixedMeasure,
    )
    .unwrap();
    session.set_test_clock_ms(0.0);
    session.take_and_acknowledge_delta().unwrap();
    let arm = session.next_deadline().unwrap();
    session.set_test_clock_ms(arm.at_ms);
    assert_eq!(
        session.wake_deadline(arm.token.wrapping_add(1), 250),
        WakeOutcome::Ignored
    );
    assert_eq!(session.wake_deadline(arm.token, 250), WakeOutcome::Ran);
}
