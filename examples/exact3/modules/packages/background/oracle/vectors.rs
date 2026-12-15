use exact_pkg_background::*;
use serde_json::json;

fn main() {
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
