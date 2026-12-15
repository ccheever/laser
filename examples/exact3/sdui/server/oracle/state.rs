use exact_sdui_server::{demo, PushHub, ScreenBuilder, ScreenSession, ScreenTemplate, StyleSpec};
use exact_sdui_wire::{encode_stream, encode_stream_frame, ScalarValue};
fn state_cases() {
    for (i, fix) in [None, Some(""), Some("try λ")].into_iter().enumerate() {
        let e = exact_sdui_server::TemplateError {
            code: "UNKNOWN_STYLE",
            message: "style β".into(),
            fix: fix.map(String::from),
        };
        test(
            "preset",
            i + 3,
            format!(
                "ss_check_display_error(fix: {}, present: {}, expected: {})",
                lit(fix.unwrap_or("")),
                fix.is_some(),
                lit(&e.to_string())
            ),
        );
    }
    for (i, (s, r, c)) in [
        ("overview", 1, 0),
        ("finance", 13, 2),
        ("study", 0, u32::MAX),
        ("other", u32::MAX, 12),
    ]
    .iter()
    .enumerate()
    {
        let (a, b) = demo::demo_screen_slot_updates(s, *r, *c);
        test(
            "demo",
            i,
            format!(
                "ss_check_demo(section: {},rev: {r},clicks: {c},split: {},want: {})",
                lit(s),
                a.len(),
                lit(&(a + b.as_str()))
            ),
        )
    }
    test(
        "artifact",
        0,
        format!(
            "ss_check_artifact(want: {},csp: {})",
            lit(&demo::build_pendulum_artifact_html()),
            lit(demo::ARTIFACT_CSP)
        ),
    );
    for (i, fields) in [
        ["card", "accent", "mono", "md", "sm", "center"],
        ["none", "muted", "caption", "none", "none", "stretch"],
        ["bad", "bad", "", "", "", ""],
    ]
    .iter()
    .enumerate()
    {
        let mut raw = vec![];
        for name in fields {
            put(&mut raw, name)
        }
        let style = StyleSpec {
            surface: Some(fields[0].into()),
            tone: Some(fields[1].into()),
            emphasis: Some(fields[2].into()),
            padding: Some(fields[3].into()),
            gap: Some(fields[4].into()),
            align: Some(fields[5].into()),
        };
        let expected = match style.to_preset() {
            Ok(v) => u64::from_le_bytes([
                v.surface, v.tone, v.emphasis, v.padding, v.gap, v.align, 0, 0,
            ]),
            Err(e) => {
                assert!(e.message.contains("surface"));
                1 << 63
            }
        };
        test(
            "preset",
            i,
            format!("ss_style_spec_to_preset({})=={expected}", bytes(&raw)),
        )
    }
    let compiled = include!(env!("SESSION_CASE"));
    let id = compiled.skeleton_id;
    let mut session = ScreenSession::new(compiled.clone());
    let hub = PushHub::with_epoch(0x7777);
    let epoch = hub.attach_session("main", session.clone());
    test(
        "init",
        0,
        format!("ss_check_init(want: {})", bytes(&compiled.init_bytes)),
    );
    let delta = ScreenBuilder::encode_slot_delta(id, 1, vec![]);
    for (i, last) in [u64::MAX, 0].into_iter().enumerate() {
        let (_, stream) = hub
            .snapshot_stream_for_channel("main", Some(epoch), Some(id), Some(last), Some(&delta))
            .unwrap();
        let short = stream == compiled.encode_delta_stream(&delta);
        test("snapshot", 7+i, format!("ss_push_shortcut(epoch: {epoch},id: {id},latest: 0,client_epoch: {epoch},client_id: {id},last: {last},present: 15)=={short}"));
    }
    let mut pool = String::from("slot_aslot_bA0B0");
    let mut trace = vec![];
    for updates in [
        vec![("slot_a", "A1")],
        vec![("slot_b", "B2")],
        vec![("slot_b", "B2")],
        vec![("slot_b", "temporary"), ("slot_unknown", "X")],
        vec![("slot_b", "temporary"), ("slot_a", "A0"), ("slot_b", "B0")],
        vec![("slot_a", "A1"), ("slot_a", "A2")],
    ] {
        let mut u = vec![];
        trace.push(updates.len() as u8);
        for (key, value) in updates {
            for s in [key, value] {
                trace.extend((pool.len() as u32).to_le_bytes());
                trace.extend((s.len() as u32).to_le_bytes());
                pool.push_str(s);
            }
            u.push((key, ScalarValue::Str(value.into())));
        }
        let delta = session.diff(&u);
        let published = hub.update_session("main", &u);
        if session.seq() == 1 && delta.as_ref().is_ok_and(Option::is_some) {
            let (_, stream) = hub
                .snapshot_stream_for_channel(
                    "main",
                    Some(epoch),
                    Some(id),
                    Some(0),
                    delta.as_ref().unwrap().as_deref(),
                )
                .unwrap();
            let short =
                stream == compiled.encode_delta_stream(delta.as_ref().unwrap().as_ref().unwrap());
            test("snapshot", 9, format!("ss_push_shortcut(epoch: {epoch},id: {id},latest: 1,client_epoch: {epoch},client_id: {id},last: 0,present: 15)=={short}"));
        }
        match delta {
            Ok(d) => {
                let (_, got) = published.unwrap();
                assert_eq!(got.map(|(_, x)| x), d);
                trace.push(0);
                let b = d.unwrap_or_default();
                trace.extend((b.len() as u32).to_le_bytes());
                trace.extend(b);
            }
            Err(e) => {
                assert_eq!(e.code, "UNKNOWN_SLOT");
                assert!(published.is_err());
                trace.push(1);
                trace.extend(0u32.to_le_bytes());
            }
        }
        trace.extend(session.seq().to_le_bytes());
        let cp = session.checkpoint_deltas().unwrap();
        let frame = encode_stream(cp.iter().map(Vec::as_slice));
        trace.extend((frame.len() as u32).to_le_bytes());
        trace.extend(frame);
    }
    test(
        "session",
        0,
        format!(
            "ss_check_session(id: {id},s: {},trace: {})",
            lit(&pool),
            bytes(&trace)
        ),
    );
    for (i, delta) in [vec![], vec![1, 2, 3]].iter().enumerate() {
        let out = compiled.encode_stream_with_delta(Some(delta));
        test(
            "stream",
            i,
            format!(
                "ss_check_stream(init: {},skel: {},done: {},delta: {},expected: {})",
                bytes(&compiled.init_bytes),
                bytes(&compiled.skeleton_bytes),
                bytes(&compiled.done_bytes),
                bytes(delta),
                bytes(&out)
            ),
        )
    }
    for (i, (ep, sk, last)) in [
        (epoch, id, 0),
        (epoch, id, 1),
        (epoch, id, 3),
        (epoch, id, 4),
        (epoch - 1, id, 4),
        (epoch, id + 1, 3),
        (epoch, id, u64::MAX),
    ]
    .iter()
    .enumerate()
    {
        let sub = hub.subscribe("main", Some(*ep), Some(*sk), *last);
        let n = sub.catchup_frames.len();
        let from = if sub.catchup_frames.first() == Some(&encode_stream_frame(&compiled.init_bytes))
        {
            65
        } else {
            4 - n
        };
        test(
            "resume",
            i,
            format!("ss_check_resume(id: {id},epoch: {ep},skel: {sk},last: {last})=={from}"),
        );
        let latest = ScreenBuilder::encode_slot_delta(id, 4, vec![]);
        let (_, stream) = hub
            .snapshot_stream_for_channel("main", Some(*ep), Some(*sk), Some(*last), Some(&latest))
            .unwrap();
        let short = stream == compiled.encode_delta_stream(&latest);
        test("snapshot",i,format!("ss_push_shortcut(epoch: {epoch},id: {id},latest: 4,client_epoch: {ep},client_id: {sk},last: {last},present: 15)=={short}"))
    }
    let legacy = PushHub::with_epoch(0);
    let base = legacy.epoch();
    legacy.publish_skeleton(
        "feed",
        id,
        0,
        &compiled.init_bytes,
        &compiled.skeleton_bytes,
    );
    let sub = legacy.subscribe("feed", Some(base), Some(id), 0);
    let mut trace = vec![];
    for j in 1..=200u64 {
        let d = ScreenBuilder::encode_slot_delta(id, j, vec![]);
        if j == 1 {
            for (i, (seq, sk, b)) in [
                (2, id, &d[..]),
                (1, id, &d[..4]),
                (1, id + 1, &d[..]),
                (1, id, &d[..]),
            ]
            .iter()
            .enumerate()
            {
                let ok = legacy.publish_delta("feed", *sk, *seq, b);
                test("publish",i,format!("ss_push_publish_delta(frame: {},id: {sk},seq: {seq},active: {id},latest: 0,attached: false,ready: true)=={ok}",bytes(b)));
            }
        } else {
            assert!(legacy.publish_delta("feed", id, j, &d))
        }
        trace.push(legacy.subscriber_count("feed") as u8);
    }
    assert_eq!(sub.rx.try_iter().count(), 32);
    test(
        "ring",
        0,
        format!("ss_check_ring(base: {base},trace: {})", bytes(&trace)),
    );
}

fn legacy_overrides() {
    let hub = PushHub::with_epoch(4);
    hub.publish_skeleton("c", 91, 0, &[], &[]);
    let mut writes = vec![];
    for (i, patches) in [
        (0..64u16)
            .rev()
            .map(|x| (x, ScalarValue::Number(x as f64)))
            .collect::<Vec<_>>(),
        (61..70u16)
            .map(|x| (x, ScalarValue::Number(100.0 + x as f64)))
            .collect(),
        vec![
            (7, ScalarValue::Number(-1.0)),
            (7, ScalarValue::Number(-2.0)),
        ],
    ]
    .into_iter()
    .enumerate()
    {
        let seq = 10 + i as u64;
        let bytes_delta = ScreenBuilder::encode_slot_delta(91, seq, patches.clone());
        assert!(hub.publish_delta("c", 91, seq, &bytes_delta));
        for (key, val) in patches {
            let ScalarValue::Number(v) = val else {
                unreachable!()
            };
            writes.extend((key as u64).to_le_bytes());
            writes.extend(0u64.to_le_bytes());
            writes.extend(v.to_le_bytes());
        }
        let sub = hub.subscribe("c", None, None, 0);
        let frames = &sub.catchup_frames;
        let data = frames[2..frames.len() - 1].concat();
        test(
            "override",
            i,
            format!(
                "ss_check_overrides(s: {},seq: {seq},expected: {})",
                bytes(&writes),
                bytes(&data)
            ),
        );
    }
}
