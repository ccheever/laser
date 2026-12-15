use exact_pkg_notifications::{native::*, *};
mod emit;
use emit::*;
fn url(raw: &str, schemes: &[String], hosts: &[String]) {
    let pack = |items: &[String]| {
        let mut v = vec![];
        for s in items {
            field(&mut v, s)
        }
        lit(v)
    };
    let r = match validate_tap_url(raw, schemes, hosts) {
        Ok(t) => format!("Y{t}"),
        Err(NotificationError::InvalidTapUrl(msg)) => format!("N{msg}"),
        _ => unreachable!(),
    };
    emit(
        "url",
        format!(
            "nt_validate_tap_url(raw: {}, schemes: {}, hosts: {}, edit dst: dst.as_mut_slice())",
            lit(raw),
            pack(schemes),
            pack(hosts)
        ),
        r,
    );
}
fn main() {
    cases::run();
    core_cases();
    let schemes = ["https".to_string(), "exact-notes".to_string()];
    let hosts = ["notes.example".to_string(), "[::1]".to_string()];
    let tests = include_str!("../src/tests.rs");
    for line in tests.lines() {
        if let Some(raw) = line
            .trim()
            .strip_prefix('"')
            .and_then(|l| l.strip_suffix("\","))
        {
            if raw.contains("://") || raw == "javascript:alert(1)" || raw == "not-a-url" {
                url(&raw.replace("\\\\", "\\"), &schemes, &hosts)
            }
        }
    }
    for s in [
        "",
        "https://",
        "https://[]",
        "https://[a]!",
        "https://a:b:c",
        "https://a:65536",
        "https://a:65535/ok",
        "https://a/%FF",
        "https://a/%",
        "https://a/%xx",
        "https://a/%2f",
        "https://a/%5c",
        "https://a/%2E.",
        "https://a/?x=../",
        "https://a/λ",
        " ftp://a",
        "data://a",
        "vBsCript://a",
        "javascript://a",
        "\u{3000}HTTPS://NOTES.EXAMPLE/n/42\n",
        "https://[::1]:8443/notes/1",
        "https://[::1]/notes/1",
    ] {
        url(s, &schemes, &[])
    }
    for s in [
        "https://notes.example/n/1",
        "https://notes.example/n/42",
        "exact-notes://notes.example/inbox",
        "https://attacker.example/steal",
        "https://[::1]/x",
    ] {
        url(s, &schemes, &hosts)
    }
    url("https://[::1]:8443/ok", &schemes, &["::1".into()]);
    url("https://notes.example/x", &schemes, &["[notes.example]".into()]);
    for n in [2048, 2049] {
        url(&format!("https://a/{}", "a".repeat(n - 10)), &schemes, &[])
    }
    let mut seed = 1789u32;
    for _ in 0..6 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        url(
            &format!("https://notes.example/%{:02X}", seed % 256),
            &schemes,
            &hosts,
        );
    }
    emit(
        "schema",
        "nt_schema(edit dst: dst.as_mut_slice())".into(),
        serde_json::to_vec(&schema()).unwrap(),
    );
}

fn core_cases() {
    use serde_json::json;
    let status = |r: Result<(), NotificationError>| match r {
        Ok(()) => 0,
        Err(NotificationError::Destroyed) => 1,
        Err(NotificationError::InvalidChannel(s)) => {
            if s.starts_with("unknown") {
                3
            } else {
                2
            }
        }
        Err(NotificationError::InvalidTrigger(s)) => {
            if s.starts_with("calendar") {
                5
            } else if s.starts_with("repeating") {
                4
            } else {
                8
            }
        }
        Err(NotificationError::InvalidVapidKey) => 6,
        Err(NotificationError::NotSubscribed) => 7,
        _ => unreachable!(),
    };
    let run = |op: u32, dead: bool, a: &str, b: &str, x: u64, y: u64, flag: bool, result| {
        check(
            "status",
            format!(
                "nt_check(op: {op}, dead: {dead}, a: {}, b: {}, x: {x}, y: {y}, flag: {flag})=={}",
                lit(a),
                lit(b),
                status(result)
            ),
        )
    };
    let mut c = NotificationCenterCore::default();
    for (id, name, i) in [
        ("alerts", "Alerts", 4),
        ("a", "A", 5),
        ("a", "A", 6),
        ("", "N", 0),
        ("x", "", 1),
    ] {
        run(
            1,
            false,
            id,
            name,
            i,
            0,
            false,
            c.upsert_channel(id, name, i as u8, Some("chime.caf".into()), true)
                .map(|_| ()),
        );
    }
    for (kind, x, y, channel) in [
        ("repeat", 5000, 0, "default"),
        ("repeat", 59999, 0, "default"),
        ("repeat", 60000, 0, "default"),
        ("delay", 60000, 0, "default"),
        ("calendar", 9, 30, "alerts"),
        ("calendar", 23, 59, "default"),
        ("calendar", 24, 0, "default"),
        ("calendar", 0, 60, "default"),
        ("", 0, 0, "missing"),
    ] {
        let trigger = match kind {
            "calendar" => LocalTrigger::Calendar {
                hour: x as u8,
                minute: y as u8,
                repeats: true,
            },
            "" => LocalTrigger::Immediate,
            _ => LocalTrigger::AfterDelayMs {
                delay_ms: x,
                repeats: kind == "repeat",
            },
        };
        run(
            2,
            false,
            kind,
            channel,
            x,
            y,
            channel != "missing",
            c.schedule_local(LocalNotification {
                id: "n-1".into(),
                channel_id: channel.into(),
                title: "Reminder".into(),
                body: "Check status".into(),
                trigger,
                attachment_uri: None,
                data: json!({"item":7}),
            }),
        );
    }
    for key in [
        "short!bad".into(),
        "a".repeat(31),
        "Z".repeat(32),
        "_".repeat(32),
        "!".repeat(32),
    ] {
        run(
            3,
            false,
            &key,
            "",
            0,
            0,
            true,
            c.subscribe_push("tok", None, Some(key.clone())).map(|_| ()),
        );
    }
    for flag in [true, false] {
        run(4, false, "", "", 0, 0, flag, c.unsubscribe_push())
    }
    for available in [true, false] {
        let wake = c
            .receive_remote_push(RemotePushPayload {
                id: "push-silent-1".into(),
                content_available: available,
                title: None,
                navigate: None,
                data: json!({"sync":true}),
            })
            .unwrap();
        check(
            "push",
            format!(
                "nt_transition(op: 1, a: {available}, b: false)=={}",
                if wake { 1 } else { 2 }
            ),
        );
    }
    for (id, action, fg, nav, data) in [
        ("push-1", "mark-read", false, None, json!({"thread":"t1"})),
        (
            "note-remind-1",
            "default",
            true,
            Some("https://notes.example/n/1"),
            json!(null),
        ),
        (
            "r1",
            "default",
            true,
            Some("https://notes.example/n/42"),
            json!({"noteId":42}),
        ),
        ("雪\"", "\n", false, Some(""), json!([1, 2])),
    ] {
        let e = NotificationActionEvent {
            notification_id: id.into(),
            action_id: action.into(),
            foreground: fg,
            navigate: nav.map(Into::into),
            data: data.clone(),
        };
        let answer = action_stream_item(&e);
        emit("action",format!("nt_action(id: {}, action: {}, foreground: {fg}, has_url: {}, url: {}, data: {}, edit dst: dst.as_mut_slice())",lit(id),lit(action),nav.is_some(),lit(nav.unwrap_or_default()),lit(data.to_string())),answer.as_str().unwrap());
    }
    c.destroy();
    run(
        1,
        true,
        "c2",
        "C2",
        3,
        0,
        false,
        c.upsert_channel("c2", "C2", 3, None, false).map(|_| ()),
    );
    let mut host = NativeNotificationsHost::new(10, 1, vec![], vec![]);
    for id in ["r1", "  ", "雪", &"a".repeat(128), &"b".repeat(129)] {
        emit("scope",format!("nt_scoped_identifier(session: 10, generation: 1, id: {}, edit dst: dst.as_mut_slice())",lit(id)),host.scoped_identifier(id));
        run(
            5,
            false,
            id,
            "",
            0,
            0,
            false,
            host.schedule_reminder(LocalReminder {
                id: id.into(),
                channel_id: "default".into(),
                title: "".into(),
                body: "".into(),
                trigger: LocalTrigger::Immediate,
                tap_url: None,
                data: json!(null),
            }),
        );
    }
    let mut old = vec![];
    let mut model = std::collections::BTreeMap::new();
    for (op, k, v) in [
        (0, "z", "1"),
        (0, "a", "2"),
        (0, "a", "3"),
        (1, "z", ""),
        (3, "", ""),
    ] {
        if op == 0 {
            model.insert(k, v);
        } else if op == 1 {
            model.remove(k);
        }
        let mut next = vec![];
        for (id, item) in &model {
            field(&mut next, id);
            if op != 3 {
                field(&mut next, item);
            }
        }
        emit(
            "table",
            format!(
                "nt_table(op: {op}, old: {}, key: {}, value: {}, edit dst: dst.as_mut_slice())",
                lit(&old),
                lit(k),
                lit(v)
            ),
            &next,
        );
        old = next;
    }
    let mut full = vec![];
    for _ in 0..128 {
        field(&mut full, "");
        field(&mut full, "");
    }
    emit(
        "overflow",
        format!(
            "nt_table(op: 7, old: {}, key: b\"\", value: b\"x\", edit dst: dst.as_mut_slice())",
            lit(full)
        ),
        [255],
    );
    use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, StepEnv};
    let reducer = NotificationsReducer;
    let mut state = reducer.initial_state();
    emit(
        "init",
        "nt_reduce(code: 0, scheduled: b\"\", id: b\"\", edit dst: dst.as_mut_slice())".into(),
        json!([state.session, state.durable]).to_string(),
    );
    let env = StepEnv {
        now_ms: 0,
        target: exact_module_schema::Target::Ios,
        binding: exact_module_door::Binding::Double,
        provider: "default".into(),
        grants: Default::default(),
    };
    for (code, op) in [
        (1, "scheduleLocal"),
        (1, "scheduleLocal"),
        (2, "subscribePush"),
        (3, "unsubscribePush"),
    ] {
        let id = json!("note-remind-1");
        let input = ReducerInput::Call {
            request_id: 1,
            operation: op.into(),
            args: std::collections::BTreeMap::from([("id".into(), id.clone())]),
        };
        let (next, fx) = reducer.step(&state, &input, &env);
        let ReducerEffect::Reply {
            result: Ok(result), ..
        } = &fx[0]
        else {
            unreachable!()
        };
        let r = if code == 1 {
            next.durable["scheduled"].clone()
        } else {
            json!([next.session["subscribed"], result])
        };
        emit(
            "reducer",
            format!(
                "nt_reduce(code: {code}, scheduled: {}, id: {}, edit dst: dst.as_mut_slice())",
                lit(state.durable["scheduled"].to_string()),
                lit(id.to_string())
            ),
            r.to_string(),
        );
        state = next;
    }
}

mod cases;
use exact_module_door::{lease::HostCoordinatorRegistry, CallOrigin, DoorError, ModuleDoor};
use exact_module_schema::*;
use serde_json::{json, Value as Json};
use std::collections::{BTreeMap, BTreeSet};
fn record_url(
    raw: &str,
    schemes: &[String],
    hosts: &[String],
) -> Result<String, NotificationError> {
    url(raw, schemes, hosts);
    validate_tap_url(raw, schemes, hosts)
}

struct Probe {
    host: NativeNotificationsHost,
    queued: BTreeSet<u64>,
    schemes: Vec<String>,
    hosts: Vec<String>,
}
impl std::ops::Deref for Probe {
    type Target = NativeNotificationsHost;
    fn deref(&self) -> &Self::Target {
        &self.host
    }
}
impl std::ops::DerefMut for Probe {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.host
    }
}
impl Probe {
    fn new(session: u64, generation: u64, schemes: Vec<String>, hosts: Vec<String>) -> Self {
        Self {
            host: NativeNotificationsHost::new(session, generation, schemes.clone(), hosts.clone()),
            queued: Default::default(),
            schemes,
            hosts,
        }
    }
    fn schedule_reminder(&mut self, r: LocalReminder) -> Result<(), NotificationError> {
        if let Some(raw) = &r.tap_url {
            url(raw, &self.schemes, &self.hosts)
        }
        self.host.schedule_reminder(r)
    }
    fn call_through_door(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        operation: &str,
        args: BTreeMap<String, Json>,
        owner: u64,
        origin: CallOrigin,
    ) -> Result<DoorCallOutcome, DoorError> {
        let r = self
            .host
            .call_through_door(door, coords, operation, args, owner, origin);
        let (queued, tag) = match &r {
            Ok(DoorCallOutcome::Queued { request_id, .. }) => {
                self.queued.insert(*request_id);
                (true, 1)
            }
            Ok(DoorCallOutcome::Settled(..)) => (false, 1),
            Err(DoorError::Custom { code, .. }) if code == "DeferredToGa" => (false, 5),
            _ => return r,
        };
        check(
            "operation",
            format!(
                "nt_operation(name: {}, real: true, stimulus: false)=={tag}",
                lit(operation)
            ),
        );
        check(
            "admission",
            format!(
                "nt_door(op: 0, dead: false, queued: {queued}, holds: false)=={}",
                if queued { 4 } else { 2 }
            ),
        );
        r
    }
    fn cancel_queued(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        id: u64,
    ) -> Option<Woken> {
        let queued = self.queued.remove(&id);
        let r = self.host.cancel_queued(door, coords, id);
        check(
            "cancel",
            format!(
                "nt_door(op: 2, dead: false, queued: {queued}, holds: false)=={}",
                if r.is_some() { 5 } else { 0 }
            ),
        );
        r
    }
    fn destroy_through_door(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
    ) -> Woken {
        self.queued.clear();
        let w = self.host.destroy_through_door(door, coords);
        check(
            "destroy",
            format!(
                "((nt_transition(op: 3, a: true, b: false)&16)!=0)=={}",
                self.host.is_destroyed()
            ),
        );
        w
    }
    fn drain_woken(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        woken: Woken,
    ) -> Woken {
        let holds: Vec<_> = woken
            .iter()
            .map(|&(id, l)| door.holds_grant(id, l))
            .collect();
        let returned = self.host.drain_woken(door, coords, woken.clone());
        for (pair, live) in woken.into_iter().zip(holds) {
            let queued = self.queued.remove(&pair.0);
            let dead = self.host.is_destroyed();
            let cmd = if returned.contains(&pair) {
                1
            } else if queued {
                2
            } else {
                0
            };
            check(
                "wake",
                format!("nt_door(op: 1, dead: {dead}, queued: {queued}, holds: {live})=={cmd}"),
            );
        }
        returned
    }
    fn take_resumed(&mut self) -> Vec<(u64, Result<Json, DoorError>)> {
        let result = self.host.take_resumed();
        let mut data = vec![];
        for (id, _) in &result {
            self.queued.remove(id);
            field(&mut data, id.to_be_bytes());
            field(&mut data, "");
        }
        for (id, _) in &result {
            emit("head",format!("nt_table(op: 6, old: {}, key: b\"\", value: b\"\", edit dst: dst.as_mut_slice())",lit(&data)),id.to_be_bytes());
            emit("tail",format!("nt_table(op: 10, old: {}, key: b\"\", value: b\"\", edit dst: dst.as_mut_slice())",lit(&data)),&data[16..]);
            data.drain(..16);
        }
        result
    }
}
use exact_module_doubles::ReducerInput;
