use exact_module_door::Binding;
use exact_module_doubles::{L1Reducer, ReducerInput, StepEnv};
use exact_module_schema::Target;
use exact_pkg_notifications as port;
use rust_ref as stock;
use serde_json::json;

fn main() {
    let mut seed = 0x9355244_u64;
    let mut n = 0;
    let mut good = 0;
    let schemes = vec!["https".into(), "exact-notes".into()];
    let hosts = vec!["notes.example".into(), "::1".into()];
    let env = StepEnv {
        now_ms: 0,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: Binding::Double,
    };
    let state = stock::NotificationsReducer.initial_state();
    let mut old = stock::NotificationCenterCore::default();
    let mut new = port::NotificationCenterCore::default();
    let mut before =
        stock::native::NativeNotificationsHost::new(10, 1, schemes.clone(), hosts.clone());
    let mut after =
        port::native::NativeNotificationsHost::new(10, 1, schemes.clone(), hosts.clone());
    let mut scalars = 0;
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        let raw = format!("{ch}https://notes.example/x{ch}");
        let a =
            stock::native::validate_tap_url(&raw, &schemes, &hosts).map_err(|e| format!("{e:?}"));
        let b =
            port::native::validate_tap_url(&raw, &schemes, &hosts).map_err(|e| format!("{e:?}"));
        assert_eq!(a, b, "scalar={ch:?}");
        scalars += 1;
    }
    for i in 0..1_000_000 {
        let mut pick = |parts: &[&str]| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            parts[((seed >> 32) as usize) % parts.len()].to_owned()
        };
        let scheme = pick(&[
            "https",
            "HTTPS",
            "exact-notes",
            "http",
            "file",
            "javascript",
            "data",
            "VBscript",
            "😺",
            "",
        ]);
        let host = pick(&[
            "notes.example",
            "NOTES.example",
            "[::1]",
            "[::1",
            "[]",
            "[::1]tail",
            "user@host",
            "e.x",
            "",
            ":",
            "雪",
        ]);
        let port = pick(&[
            "", "", ":0", ":65535", ":65536", ":01", ":+1", ":", ":1:2", ":-1",
        ]);
        let seg = pick(&[
            "", "notes", "%2E%2e", "%2f", "%5C", "%+A", "./x", "%", "%ff", "%2", "%00", "%C2%A0",
            "λ", "\\", "a b", "..", "\x7f",
        ]);
        let suffix = pick(&["", "#../", "?x=//", "/x", "/../", "\n", "?%3d"]);
        let mut raw = format!("{scheme}://{host}{port}/{seg}/{i}{suffix}");
        match i % 13 {
            0 => raw = format!(" https://notes.example/{i} \n"),
            1 => raw = format!("https://[::1]:65535/{seg}?{i}"),
            2 => raw = format!("https://notes.example/%{:02X}/{i}", (i / 13) % 256),
            3 => {
                raw = format!(
                    "https://notes.example/{}/{i}",
                    char::from_u32((i / 13) % 256).unwrap()
                )
            }
            4 => raw = format!("https://notes.example/{seg}{suffix}"),
            5 => raw = format!("exact-notes://{host}{port}/{i}"),
            6 if i % 101 == 0 => raw = format!("https://a/{}", "x".repeat(2037 + (i as usize % 3))),
            _ => {}
        }
        let allowed = if i % 4 == 0 { &hosts[..0] } else { &hosts[..] };
        let a =
            stock::native::validate_tap_url(&raw, &schemes, allowed).map_err(|x| format!("{x:?}"));
        let b =
            port::native::validate_tap_url(&raw, &schemes, allowed).map_err(|x| format!("{x:?}"));
        assert_eq!(a, b, "i={i} {raw:?} {allowed:?}");
        good += usize::from(a.is_ok());
        let data = json!({"a":[i,null,false,{"x":seg}],"t":suffix});
        macro_rules! item {
            ($m:ident) => {{
                $m::action_stream_item(&$m::NotificationActionEvent {
                    notification_id: format!("id-{i}"),
                    action_id: format!("{}\n\u{0}{}", scheme, seg),
                    foreground: i % 2 == 0,
                    navigate: (i % 3 != 0).then(|| raw.clone()),
                    data: data.clone(),
                })
            }};
        }
        assert_eq!(item!(stock), item!(port), "i={i} {raw:?} {data}");
        let mut payload = json!({"notificationId":host,"actionId":seg,"foreground":true,"data":data,"navigate":raw});
        match i % 12 {
            0 => payload["foreground"] = json!(i),
            1 => payload["navigate"] = json!(false),
            2 => {
                payload.as_object_mut().unwrap().remove("data");
            }
            3 => {
                payload.as_object_mut().unwrap().remove("navigate");
            }
            4 => payload = json!([host, seg, true, null, data]),
            5 => payload = json!([host, seg, false, null, data, i]),
            6 => payload["notificationId"] = json!(null),
            7 => payload["actionId"] = json!([i]),
            8 => payload["extra"] = data.clone(),
            9 => payload = json!(null),
            _ => {}
        }
        let input = ReducerInput::Stimulus {
            kind: "actions".into(),
            payload,
        };
        assert_eq!(
            stock::NotificationsReducer.step(&state, &input, &env),
            port::NotificationsReducer.step(&state, &input, &env),
            "i={i} {input:?}"
        );
        macro_rules! wake {
            ($m:ident,$core:ident) => {{
                $core
                    .receive_remote_push($m::RemotePushPayload {
                        id: format!("{i}"),
                        content_available: true,
                        title: (i % 3 != 0).then(|| seg.clone()),
                        navigate: (i % 2 == 0).then(|| raw.clone()),
                        data: data.clone(),
                    })
                    .unwrap();
                $core.drain_silent_wakes()
            }};
        }
        assert_eq!(wake!(stock, old), wake!(port, new), "i={i} {raw:?} {data}");
        let key = format!("提醒-{}\\{}", (seed >> 23) % 9, (seed >> 42) % 2);
        macro_rules! change {
            ($m:ident, $host:ident) => {{
                if seed & 8 == 0 {
                    $host
                        .schedule_reminder($m::native::LocalReminder {
                            id: key.clone(),
                            channel_id: "default".into(),
                            title: seg.clone(),
                            body: String::new(),
                            trigger: $m::LocalTrigger::Immediate,
                            tap_url: (seed & 4 == 0).then(|| "https://notes.example/a".into()),
                            data: data.clone(),
                        })
                        .unwrap();
                    None
                } else {
                    Some($host.cancel_reminder(&key).unwrap())
                }
            }};
        }
        assert_eq!(
            change!(stock, before),
            change!(port, after),
            "i={i} id={key:?}"
        );
        assert_eq!(
            before.scheduled_ids(),
            after.scheduled_ids(),
            "i={i} id={key:?}"
        );
        n += 1;
    }
    assert!(good > 0 && good < n);
    println!(
        "{}",
        json!({"validate_tap_url":n,"unicode_trim":scalars,"action_stream_item":n,"action_stimulus":n,"silent_wake":n,"reminder_index":n})
    );
}
