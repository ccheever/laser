#[test]
fn typed_action() {
    let event =
        serde_json::json!({"notificationId":"x","actionId":"y","foreground":false,"data":null});
    let expected: crate::NotificationActionEvent = serde_json::from_value(event.clone()).unwrap();
    assert_eq!(crate::action_record(&event), Some(expected));
}
