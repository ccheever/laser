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

#[test]
fn packed_action_batches() {
    use crate::{action_stream_item, NotificationActionEvent, NotificationCenterCore};
    let mut core = NotificationCenterCore::default();
    for n in [128, 1, 2] {
        let mut expected = vec![];
        for i in 0..n {
            let event = NotificationActionEvent {
                notification_id: format!("雪-{i}"),
                action_id: "x\0".into(),
                foreground: i % 2 == 0,
                navigate: None,
                data: serde_json::json!([i, u64::MAX]),
            };
            expected.push(action_stream_item(&event));
            core.handle_tap_or_action(event).unwrap();
        }
        if n == 2 {
            core.destroy();
        }
        assert_eq!(core.drain_actions(), expected);
        assert!(core.drain_actions().is_empty());
    }
}

#[test]
fn closed_action_stream_preserves_pending_and_refuses_new() {
    let mut queue = crate::store::Stream::default();
    let send = |q: &mut crate::store::Stream| q.push(false, "one", "tap", false, None, b"null");
    assert_eq!(send(&mut queue), 1);
    queue.close();
    assert_eq!(send(&mut queue), 0);
    assert_eq!(queue.drain_actions().len(), 1);
    assert!(queue.drain_actions().is_empty());
}

#[test]
fn last_binding_capacity() {
    assert_eq!(crate::store::grow(1 << 30), 1 << 31);
    assert_eq!(crate::store::grow(1 << 31), u32::MAX as usize);
    assert_eq!(crate::store::grow(u32::MAX as usize - 1), u32::MAX as usize);
}

#[test]
fn invalid_channel_diagnostic() {
    let mut core = crate::NotificationCenterCore::default();
    let error = core.upsert_channel("", "Name", 0, None, false).unwrap_err();
    assert!(
        matches!(error, crate::NotificationError::InvalidChannel(s) if s == "channel requires non-empty id/name and importance 0..=5")
    );
}
