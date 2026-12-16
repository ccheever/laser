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
        assert_eq!(
            crate::k::base_whitespace(c as u32).unwrap(),
            c.is_whitespace(),
            "{c:?}"
        );
    }
}

#[test]
fn replace_route_and_payload_together() {
    use crate::{
        native::{LocalReminder, NativeNotificationsHost},
        LocalTrigger,
    };
    let mut host =
        NativeNotificationsHost::new(10, 1, vec!["https".into()], vec!["notes.example".into()]);
    for (id, route, number) in [
        ("z", Some("https://notes.example/a"), 0),
        ("a", None, 1),
        ("z", None, 2),
        ("a", Some("https://notes.example/b"), 3),
    ] {
        host.schedule_reminder(LocalReminder {
            id: id.into(),
            channel_id: "default".into(),
            title: "tap".into(),
            body: String::new(),
            trigger: LocalTrigger::Immediate,
            tap_url: route.map(str::to_owned),
            data: serde_json::json!([number]),
        })
        .unwrap();
        assert_eq!(
            host.deliver_tap(id, "default", true, None)
                .unwrap()
                .as_deref(),
            route
        );
        assert_eq!(
            host.routed_taps().last().unwrap().data,
            serde_json::json!([number])
        );
    }
    assert!(host.cancel_reminder("a").unwrap());
    assert_eq!(host.deliver_tap("z", "default", true, None).unwrap(), None);
    assert_eq!(
        host.routed_taps().last().unwrap().data,
        serde_json::json!([2])
    );
}
