#[test]
fn typed_action() {
    let event =
        serde_json::json!({"notificationId":"x","actionId":"y","foreground":false,"data":null});
    let expected: crate::NotificationActionEvent = serde_json::from_value(event.clone()).unwrap();
    assert_eq!(crate::action_record(&event), Some(expected));
}

#[test]
fn whitespace_matches_pinned_unicode() {
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        assert_eq!(crate::k::base_whitespace(c as u32).unwrap(), c.is_whitespace(), "{c:?}");
    }
}
