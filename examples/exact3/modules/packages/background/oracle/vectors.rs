use exact_pkg_background::*;
use serde_json::json;

mod bg_refusals;
mod doors;
fn codec<T: serde::de::DeserializeOwned + serde::Serialize>(shape: u32, data: &str) {
    eprintln!("READ {shape}");
    let value = serde_json::from_str::<T>(data).unwrap();
    eprintln!("WRITE {shape}");
    assert_eq!(serde_json::to_string(&value).unwrap(), data);
    eprintln!("END {shape}");
}
fn main() {
    codec::<TaskConstraints>(
        1,
        r#"{"unmetered":true,"charging":false,"discretionary":true}"#,
    );
    codec::<SyncRegistration>(
        2,
        r#"{"task_id":"z","min_interval_ms":1,"constraints":{"unmetered":true,"charging":false,"discretionary":true}}"#,
    );

    codec::<native::HeadlessWakeBudget>(3, r#"{"max_duration_ms":120,"max_items":8}"#);
    codec::<native::AccountSchedule>(
        4,
        r#"{"account_id":"x","registration":{"task_id":"z","min_interval_ms":1,"constraints":{"unmetered":false,"charging":true,"discretionary":false}}}"#,
    );
    codec::<native::WakeOutcome>(6, r#"{"Drained":{"drained_count":1}}"#);
    codec::<native::WakeOutcome>(
        7,
        r#"{"Unknown":{"reason":"🦋","drained_before_stop":3,"interrupted_items":4}}"#,
    );
    codec::<native::WakeOutcome>(
        8,
        r#"{"BudgetExhausted":{"drained_count":2,"remaining_items":1}}"#,
    );
    doors::vectors();
    native_vectors();
    reducer();
    redirects();
    println!(
        "{}",
        json!(["schema", serde_json::to_string(&schema()).unwrap()])
    );
    let mut seed = 0xc0ffee_u64;
    for (id, ms) in [
        ("overflow", 1 << 63),
        ("", 0),
        (" ", 15000),
        ("\u{2000}\u{85}\t", u64::MAX),
        ("\u{200b}", 15000),
        ("x", 0),
        ("x", 14999),
        ("x", 15000),
        ("x", 15001),
        ("x", i64::MAX as u64),
        ("x", u64::MAX),
        ("notes-sync", 30000),
    ]
    .into_iter()
    .chain((0..12).map(|_| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ("🌕", seed)
    })) {
        let reg = SyncRegistration {
            task_id: id.into(),
            min_interval_ms: ms,
            constraints: TaskConstraints {
                unmetered: false,
                charging: false,
                discretionary: false,
            },
        };
        let msg = match validate_sync_registration(&reg) {
            Ok(()) => String::new(),
            Err(BackgroundError::InvalidConstraint(msg)) => msg,
            other => panic!("{other:?}"),
        };
        println!("{}", json!(["validate", id, ms, msg]));
    }
    use exact_module_door::DoorError;
    for outcome in [
        Ok(json!(true)),
        Ok(json!(false)),
        Err(DoorError::SessionDestroyed {
            session_id: u64::MAX,
        }),
        Err(DoorError::Custom {
            code: "INVALID_CONSTRAINT".into(),
            message: format!(
                "{:?}",
                BackgroundError::InvalidConstraint("task_id must be non-empty".into())
            ),
        }),
        Err(DoorError::Custom {
            code: "UnknownOperation".into(),
            message: "unsupported background operation \x60enqueueTransfer\x60".into(),
        }),
    ] {
        println!(
            "{}",
            json!([
                "settled_reply",
                outcome,
                outcome.as_ref().map_err(|e| format!("{e:?}"))
            ])
        );
    }
    bg_refusals::vectors();
    for value in [
        "\0",
        "\x08",
        "\x0b",
        "\x0c",
        "\x7f",
        "\u{85}",
        "\u{200b}",
        "ascii",
        "\n\t\"\\",
        "'",
        "\u{301}x\u{301}",
        "🦀\u{200d}",
    ] {
        let err = DoorError::Custom {
            code: "UnknownOperation".into(),
            message: format!("unsupported background operation \x60op{value}x\x60"),
        };
        println!(
            "{}",
            json!(["settled_reply", {"Err":err}, {"Err":format!("{err:?}")}])
        );
    }
    let mut g = exact_module_door::SessionGrants::default();
    g.allow_url_origin(
        "net.fetch",
        exact_grants::Origin::new("https", "api.example", 443),
    );
    for url in [
        "https://bpi.example/file",
        "https://api.examplf/file",
        "https://api.example/file",
    ] {
        let result = match validate_redirect_chain(&g, &[url]) {
            Ok(()) => json!([0, 0, ""]),
            Err(BackgroundError::RedirectGrantDenied { hop, url }) => json!([2, hop, url]),
            other => panic!("{other:?}"),
        };
        println!(
            "{}",
            json!([
                "redirect",
                [["net.fetch", "https", "api.example", 443]],
                [url],
                result
            ])
        );
    }
    audit_edges();
}

fn redirects() {
    use exact_grants::Origin;
    use exact_module_door::SessionGrants;
    let mut g = SessionGrants::default();
    for (cap, scheme, host, port) in [
        ("net.fetch", "https", "api.example", 443),
        ("net.fetch", "https", "cdn.example", 443),
        ("net.fetch", "https", "[::1]", 8443),
        ("net.fetch", "https", "[::1]", 443),
        ("net.fetch", "http", "api.example", 80),
        ("net.fetch", "http", "[x]", 65535),
        ("net.fetch", "https", "ø", 0),
        ("foreign", "https", "attacker.example", 443),
    ] {
        g.allow_url_origin(cap, Origin::new(scheme, host, port));
    }
    let record = |g: &SessionGrants, urls: &[&str]| {
        let grants: Vec<_> = g
            .url_origins
            .iter()
            .flat_map(|(k, v)| v.iter().map(move |o| json!([k, o.scheme, o.host, o.port])))
            .collect();
        let result = match validate_redirect_chain(g, urls) {
            Ok(()) => json!([0, 0, ""]),
            Err(BackgroundError::InvalidRedirectUrl { hop, url }) => json!([1, hop, url]),
            Err(BackgroundError::RedirectGrantDenied { hop, url }) => json!([2, hop, url]),
            r => panic!("{r:?}"),
        };
        println!("{}", json!(["redirect", grants, urls, result]));
    };
    record(&g, &[]);
    record(&SessionGrants::default(), &["https://api.example/file"]);
    record(
        &g,
        &["https://api.example/file", "https://cdn.example/blob"],
    );
    record(
        &g,
        &["https://api.example/file", "https://attacker.example/steal"],
    );
    record(&g, &["https://[::1]:8443/upload", "https://[::1]/done"]);
    record(
        &g,
        &[
            "https://api.example",
            "http://API.EXAMPLE",
            "ftp://x",
            "https://other",
        ],
    );
    for url in [
        "https://[::1]:notaport/x",
        "https://api.example:bad/x",
        "http://API.EXAMPLE?hi",
        "HTTPS://api.EXAMPLE#x",
        "https://api.example:80",
        "https://[::1]:",
        "http://[x]:65535",
        "https://[]",
        "https://[a",
        "https://[x]x443",
        "https://[x]foo",
        "https://ø:0000",
        "https://x:65536",
        "https://x:",
        "https://:3",
        "https://x:y:3",
        "https://",
        "http://u@x",
        "https://a b",
        "https://a\\b",
        "https://\t",
        "https://\x7f",
        "https://api.example/file @",
        "https:/a",
        "https://api.example:000443/",
        "https://api.example:+443",
        "x",
        "://",
        "",
    ] {
        record(&g, &[url]);
    }
    record(
        &g,
        &["https://api.example", "https://bad.example", "broken"],
    );
    record(&g, &["broken", "https://bad.example"]);
}

fn reducer() {
    use exact_module_door::Binding;
    use exact_module_doubles::{L1Reducer, ReducerInput, StepEnv};
    use exact_module_schema::Target;
    let env = StepEnv {
        now_ms: 0,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: Binding::Double,
    };
    let r = BackgroundReducer;
    let mut state = r.initial_state();
    println!("{}", json!(["initial", state]));
    let call = |id, op: &str, args| ReducerInput::Call {
        request_id: id,
        operation: op.into(),
        args: serde_json::from_value(args).unwrap(),
    };
    let done = |id, key: &str, ok, payload| ReducerInput::DurableResult {
        durable_op_id: id,
        idempotency_key: key.into(),
        ok,
        payload,
    };
    let upload = call(
        2,
        "enqueueTransfer",
        json!({"transferId":"up-42","url":"https://uploads.example/blob/42"}),
    );
    for (n, input) in [
        call(
            1,
            "registerSync",
            json!({"taskId":"nightly-backup","minIntervalMs":60000,"unmetered":true}),
        ),
        upload.clone(),
        done(2, "transfer:up-42", true, json!({"bytesTransferred":4096})),
        call(
            3,
            "enqueueTransfer",
            json!({"transferId":"up-42","url":"https://uploads.example/blob/42"}),
        ),
        done(3, "transfer:up-42", false, json!({})),
        call(
            1,
            "registerSync",
            json!({"taskId":"notes.outbox.drain","minIntervalMs":60000,"unmetered":true}),
        ),
        call(2, "unregisterSync", json!({"taskId":"notes.outbox.drain"})),
        call(3, "unregisterSync", json!({"taskId":"notes.outbox.drain"})),
        call(
            u64::MAX,
            "registerSync",
            json!({"taskId":"\\\"🌅","charging":true,"minIntervalMs":-5}),
        ),
        call(
            9,
            "registerSync",
            json!({"taskId":"\t","minIntervalMs":i64::MIN}),
        ),
        call(
            10,
            "registerSync",
            json!({"taskId":"a","minIntervalMs":u64::MAX}),
        ),
        call(
            11,
            "registerSync",
            json!({"taskId":"nightly-backup","minIntervalMs":i64::MAX}),
        ),
        call(
            12,
            "registerSync",
            json!({"taskId":0,"charging":1,"minIntervalMs":1.5}),
        ),
        call(13, "unregisterSync", json!({})),
        call(14, "enqueueTransfer", json!({})),
        done(14, "transfer:", true, json!({})),
        done(15, "no-prefix", true, json!({"bytesTransferred":u64::MAX})),
        done(
            16,
            "transfer:transfer:abc",
            true,
            json!({"bytesTransferred":-1}),
        ),
        call(17, "unknown", json!({})),
        ReducerInput::Cancel { request_id: 17 },
        upload,
        done(2, "transfer:up-42", true, json!({"bytesTransferred":1})),
    ]
    .into_iter()
    .enumerate()
    {
        if n == 3 {
            state.session = r.initial_state().session;
        }
        if n == 5 {
            state = r.initial_state();
        }
        let (next, effects) = r.step(&state, &input, &env);
        println!("{}", json!(["step", [state, input], [next, effects]]));
        state = next;
        println!(
            "{}",
            json!(["ids", state.durable, registered_sync_ids(&state.durable)])
        );
    }
    for durable in [
        json!({}),
        json!({"syncTasks":false}),
        json!({"syncTasks":{"z":{},"x":{"minIntervalMs":u64::MAX}}}),
    ] {
        println!("{}", json!(["ids", durable, registered_sync_ids(&durable)]));
    }
}

fn err(e: BackgroundError) -> serde_json::Value {
    match e {
        BackgroundError::Destroyed => json!("Destroyed"),
        BackgroundError::InvalidConstraint(msg) => json!({"InvalidConstraint":msg}),
        BackgroundError::UnknownTask(id) => json!({"UnknownTask":id}),
        _ => panic!("{e:?}"),
    }
}

fn native_vectors() {
    use native::{HeadlessWakeBudget, NativeBackgroundHost};
    let b = HeadlessWakeBudget::default();
    println!("{}", json!(["default", [b.max_duration_ms, b.max_items]]));
    let mut seed = 42u64;
    for (session, limit, items, id) in [
        (10, 5000, 4, "drain-1"),
        (20, 25000, 64, "drain-b"),
        (1, 25000, 64, "notes-sync"),
        (u64::MAX, u64::MAX, 4, "ß\n"),
        (0, 0, 0, "a"),
        (2, 999, 64, "outbox"),
    ] {
        let mut host = NativeBackgroundHost::new(
            session,
            1,
            HeadlessWakeBudget {
                max_duration_ms: limit,
                max_items: items,
            },
        );
        let mut log = vec![json!([["new", session, 1, [limit, items]], null])];
        log.push(json!([["session"], host.session_id()]));
        log.push(json!([["generation"], host.generation()]));
        log.push(json!([["dead"], host.is_destroyed()]));
        log.push(json!([["scoped", "outbox"], host.scoped_task_id("outbox")]));
        for (account, task, ms) in [("acct-1", id, 30000), ("acct-2", "drain-2", 30000)] {
            if task != id && session != 10 {
                continue;
            }
            register(&mut log, &mut host, account, task, ms, session != 1);
        }
        log.push(json!([["ids"], host.active_task_ids()]));
        for (pending, cost, expiry) in [
            (5, 500, Some(2)),
            (10, 500, None),
            (3, 100, None),
            (6, 100, Some(2)),
            (0, 0, Some(0)),
            (4, 0, Some(4)),
            (5, 0, Some(4)),
            (4, u64::MAX, None),
            (3, 5000, None),
            (1, 5000, None),
            (3, 1, Some(0)),
            (usize::MAX, u64::MAX, Some(1)),
        ]
        .into_iter()
        .chain((0..3).map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (
                usize::try_from(seed % 30).unwrap(),
                (seed >> 32) % 4000,
                Some(usize::try_from(seed % 6).unwrap()),
            )
        })) {
            let res = host
                .run_headless_wake(id, pending, cost, expiry)
                .map_err(err);
            log.push(json!([["wake", id, pending, cost, expiry], res]));
        }
        log.push(json!([["history"], host.wake_history()]));
        let res = host.cancel_account_schedules("acct-1").map_err(err);
        log.push(json!([["cancelAccount", "acct-1"], res]));
        log.push(json!([["ids"], host.active_task_ids()]));
        let res = host.run_headless_wake(id, 1, 100, None).map_err(err);
        log.push(json!([["wake", id, 1, 100, null], res]));
        host.destroy();
        log.push(json!([["destroy"], null]));
        log.push(json!([["dead"], host.is_destroyed()]));
        log.push(json!([["history"], host.wake_history()]));
        log.push(json!([["ids"], host.active_task_ids()]));
        log.push(json!([
            ["wake", "drain-2", 1, 100, null],
            host.run_headless_wake("drain-2", 1, 100, None).map_err(err)
        ]));
        println!("{}", json!(["host", log]));
    }
    let mut host = NativeBackgroundHost::new(2, 3, b);
    let mut log = vec![json!([
        ["new", 2, 3, [b.max_duration_ms, b.max_items]],
        null
    ])];
    for (account, id, ms) in [
        (" \t", "", 0),
        ("a", "\u{3000}", 0),
        ("a", "\n", 20000),
        ("a", "x", 14999),
        ("a", "x", u64::MAX),
        ("a", "z", 15000),
        ("b", "a", 15000),
        ("a", "b", 16000),
        ("a", "a", 18000),
        ("b", "b", 19999),
        ("a", "a\n", 30000),
    ] {
        register(&mut log, &mut host, account, id, ms, true);
        log.push(json!([["ids"], host.active_task_ids()]));
    }
    for _ in 0..2 {
        log.push(json!([
            ["cancelAccount", "a"],
            host.cancel_account_schedules("a").map_err(err)
        ]));
        log.push(json!([["ids"], host.active_task_ids()]));
    }
    for _ in 0..3 {
        log.push(json!([["schedule",["","unregisterSync",{"taskId":"b"}]],host.unregister_sync("b").map_err(err)]));
        host.destroy();
        log.push(json!([["destroy"], null]));
    }
    register(&mut log, &mut host, "a", "x", 20000, false);
    register(&mut log, &mut host, "", "", 0, false);
    log.push(json!([
        ["cancelAccount", "a"],
        host.cancel_account_schedules("a").map_err(err)
    ]));
    println!("{}", json!(["host", log]));
}

fn register(
    log: &mut Vec<serde_json::Value>,
    host: &mut native::NativeBackgroundHost,
    acct: &str,
    id: &str,
    ms: u64,
    d: bool,
) {
    let reg = SyncRegistration {
        task_id: id.into(),
        min_interval_ms: ms,
        constraints: TaskConstraints {
            unmetered: false,
            charging: false,
            discretionary: d,
        },
    };
    let res = host.register_sync(acct, reg).map(|()| true).map_err(err);
    log.push(json!([["schedule",[acct,"registerSync",{"taskId":id,"minIntervalMs":ms,"charging":false,"unmetered":false,"discretionary":d}]],res]));
}

// Deliberately separate traces. Both near-saturation costs must be
// independently observable, even if the first comparison fails.
fn audit_edges() {
    use native::{HeadlessWakeBudget, NativeBackgroundHost};
    let finite = u64::MAX - 1;
    for limit in [finite, u64::MAX] {
        for cost in [u64::MAX, finite / 2] {
            let budget = HeadlessWakeBudget {
                max_duration_ms: limit,
                max_items: 10,
            };
            let mut host = NativeBackgroundHost::new(5, 1, budget);
            let mut log = vec![json!([["new", 5, 1, [limit, 10]], null])];
            register(&mut log, &mut host, "acct", "t", 30000, false);
            let result = host.run_headless_wake("t", 3, cost, None).map_err(err);
            log.push(json!([["wake", "t", 3, cost, null], result]));
            log.push(json!([["history"], host.wake_history()]));
            println!("{}", json!(["host", log]));
        }
    }
    // Direct wire cases reach text that ModuleDoor normally filters out.
    for (code, message) in [("", "x"), ("x", ""), ("e\u{301}", "a\u{301}"), ("x", "y")] {
        let err = exact_module_door::DoorError::Custom {
            code: code.into(),
            message: message.into(),
        };
        println!(
            "{}",
            json!(["settled_reply", {"Err":err}, {"Err":format!("{err:?}")}])
        );
    }
}
