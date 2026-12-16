// Supplemental test in the disposable predictive_back target only.
#[test]
fn ah_back_reveals_guarded_home() {
    let mut session = boot_session(GUARDED_LOWER_STACK_APP);
    let home = session.take_and_acknowledge_delta().expect("home");
    let mut mirror = Mirror::default();
    mirror.apply(&home);
    let open = mirror.by_test_id("open-detail").unwrap();
    assert!(session.press(mirror.revision, open, mirror.nodes[&open].generation, 10));
    let detail = session.take_and_acknowledge_delta().expect("detail");
    let before = decode_entr_from_delta(&detail);
    let incoming: Vec<_> = before.iter().filter(|row| row.is_back_incoming)
        .map(|row| row.visit).collect();
    assert!(session.back(20));
    let returned = session.take_and_acknowledge_delta().expect("back");
    let after = decode_entr_from_delta(&returned);
    assert_eq!(after.len(), 1);
    assert!(after[0].back_guarded);
    assert_eq!(incoming, [after[0].visit], "Back must reveal the retained home visit");
    assert!(!after[0].is_back_incoming);
}
