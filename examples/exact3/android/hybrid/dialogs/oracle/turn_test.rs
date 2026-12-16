#[test]
fn ah_turn_clock_and_marks() {
    let source = "component App:\n  view:\n    text \"hello\"\n";
    let plan = contract::compile(source).unwrap().encode();
    let mut s = crate::Session::boot(
        &plan,
        1,
        exact_engine_api::Viewport {
            width: 390.,
            height: 844.,
            font: 16.,
        },
        exact_engine_api::SafeAreaInsets::default(),
        crate::FixedMeasure,
    )
    .unwrap();
    assert!(!s.dismiss_dialog(987, 3, false, 91));
    assert!(!s.activate_dialog_action(1, 987, 3, 7));
    assert_eq!(s.dialogs.last_now_ms, 91);
    s.apply_dialog_commands(&[DialogCommand {
        target: 987,
        action: DialogAction::Close,
    }]);
    assert!(s.dialogs.closed_in_pending_turn.contains(&987));
    s.apply_dialog_commands(&[DialogCommand {
        target: 987,
        action: DialogAction::Show,
    }]);
    assert!(!s.dialogs.closed_in_pending_turn.contains(&987));
    s.dialogs.pending_tail_sync = true;
    assert!(!s.close_dialog_and_notify(987, 100));
    assert!(s.dialogs.pending_tail_sync);
}
