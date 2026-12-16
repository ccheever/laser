// Compare the release ABI against the unmodified package. Walk the scalar
// space in order and vary the surrounding grammar with a deterministic seed.
#[allow(dead_code)]
mod bridge;
use bridge::background as k;
#[path = "doors/traits.rs"]
mod traits;
use exact_grants::Origin;
use exact_module_door::{Binding, CallOrigin, DoorError, ModuleDoor, SessionGrants};
use exact_module_doubles::{L1Reducer, ReducerInput, StepEnv};
use exact_module_schema::Target;
use exact_pkg_background::{native::*, *};
use serde_json::json;

fn wire(v: &impl serde::Serialize) -> Vec<u8> {
    serde_json::to_vec(v).unwrap()
}
fn pack(dst: &mut Vec<u8>, s: &[u8]) {
    dst.extend((s.len() as u32).to_le_bytes());
    dst.extend(s);
}
fn compare(entry: &str, input: &[u8], n: u64, dst: &[u8], expected: &[u8]) {
    if n != expected.len() as u64 || !dst.starts_with(expected) {
        panic!(
            "{entry} input {:?}, expected {:?}, got {n} bytes {:?}",
            String::from_utf8_lossy(input),
            String::from_utf8_lossy(expected),
            String::from_utf8_lossy(&dst[..dst.len().min(n as usize)])
        );
    }
}
fn main() {
    traits::identifiers();
    // Exercise the actual loan boundaries without allocating a 4 GiB fixture.
    for suffix in ["", "x", "\u{3000}", "\u{3000}y"] {
        for ms in [0, 15000, u64::MAX] {
            let id = format!("{}{}", " ".repeat(65535), suffix);
            let r = SyncRegistration {
                task_id: id.clone(),
                min_interval_ms: ms,
                constraints: TaskConstraints {
                    unmetered: false,
                    charging: false,
                    discretionary: false,
                },
            };
            let a = bridge::SyncRegistration {
                task_id: id,
                min_interval_ms: ms,
                constraints: bridge::TaskConstraints {
                    unmetered: false,
                    charging: false,
                    discretionary: false,
                },
            };
            assert_eq!(
                format!("{:?}", validate_sync_registration(&r)),
                format!("{:?}", bridge::validate_sync_registration(&a))
            );
        }
    }
    let long = "a".repeat(131072);
    let mut wide = SessionGrants::default();
    wide.allow_url_origin("net.fetch", Origin::new("https", &long, 443));
    for suffix in ["", "b", ":443", ":65536", "/@"] {
        let url = format!("https://{long}{suffix}");
        let urls = [url.as_str()];
        assert_eq!(
            format!("{:?}", validate_redirect_chain(&wide, &urls)),
            format!("{:?}", bridge::validate_redirect_chain(&wide, &urls))
        );
    }
    let mut seed = 0xc0ffee_u64;
    let mut grants = SessionGrants::default();
    let mut g = vec![];
    for (scheme, host, port) in [
        ("https", "api.example", 443u16),
        ("http", "api.example", 80),
        ("https", "[::1]", 65535),
        ("https", "ø", 0),
    ] {
        grants.allow_url_origin("net.fetch", Origin::new(scheme, host, port));
        for field in ["net.fetch", scheme, host] {
            pack(&mut g, field.as_bytes());
        }
        g.extend(u32::from(port).to_le_bytes());
    }
    let env = StepEnv {
        now_ms: 0,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: Binding::Double,
    };
    let fresh_door =
        || ModuleDoor::new(7, 1, Target::Ios, vec![schema()], Default::default(), false).unwrap();
    let mut door = fresh_door();
    let mut coords = Default::default();
    let snapshot = br#"[7,1,[25000,64],false,{},[],{},[]]"#;
    let (mut tmp, mut buf, mut dst) = ([0; 16384], [0; 16384], [0; 16384]);
    let mut count = 0;
    let mut codecs = 0_u64;
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pick = |offset: u32, items: &[&'static str]| {
            items[((seed >> offset) % items.len() as u64) as usize]
        };
        let text = ch.to_string();
        let err = DoorError::Custom {
            code: text.clone(),
            message: format!("op{ch}x"),
        };
        let s = wire(&json!({"Err":err}));
        let expected = wire(&json!({"Err":format!("{err:?}")}));
        compare(
            "settled_reply",
            &s,
            k::bg_settled_reply(&s, &mut dst).unwrap().into(),
            &dst,
            &expected,
        );

        let ms = [
            0,
            14999,
            15000,
            15001,
            i64::MAX as u64,
            1 << 63,
            u64::MAX,
            seed,
        ][(seed >> 61) as usize];
        codecs += traits::compare(ch, seed, ms);
        let reg = SyncRegistration {
            task_id: text.clone(),
            min_interval_ms: ms,
            constraints: TaskConstraints {
                unmetered: false,
                charging: false,
                discretionary: false,
            },
        };
        let msg = match validate_sync_registration(&reg) {
            Ok(()) => String::new(),
            Err(BackgroundError::InvalidConstraint(m)) => m,
            other => panic!("{other:?}"),
        };
        compare(
            "validate",
            text.as_bytes(),
            k::bg_validate(text.as_bytes(), ms, &mut dst)
                .unwrap()
                .into(),
            &dst,
            msg.as_bytes(),
        );

        let scheme = pick(5, &["http", "https", "HTTPS", "HtTpS", "", "ftps", "https"]);
        let host = pick(
            12,
            &[
                "api.example",
                "API.EXAMPLE",
                "bpi.example",
                "api.examplf",
                "[::1]",
                "[]",
                "[::",
                "ø",
                "",
                "x@y",
                "a:b",
                "x\\y",
            ],
        );
        let port = pick(
            18,
            &[
                "",
                ":",
                ":0",
                ":00443",
                ":80",
                ":65535",
                ":65536",
                ":-1",
                ":+443",
                ":000000000000000000000443",
                "",
            ],
        );
        let sep = pick(27, &["/", "?", "#", "", "/x\n"]);
        let url = if seed & 4 == 0 {
            format!("{scheme}://{host}{ch}{port}{sep}")
        } else {
            format!("{scheme}://{host}{port}{sep}{ch}")
        };
        let chain = ["https://api.example/", url.as_str()];
        let urls = &chain[(seed & 1) as usize..];
        let mut packed = vec![];
        for u in urls {
            pack(&mut packed, u.as_bytes());
        }
        let expected = match validate_redirect_chain(&grants, urls) {
            Ok(()) => 0,
            Err(BackgroundError::InvalidRedirectUrl { hop, url }) => {
                assert_eq!(urls[hop], url);
                (hop as u64) << 32 | 1
            }
            Err(BackgroundError::RedirectGrantDenied { hop, url }) => {
                assert_eq!(urls[hop], url);
                (hop as u64) << 32 | 2
            }
            other => panic!("{other:?}"),
        };
        assert_eq!(k::bg_redirect(&g, &packed).unwrap(), expected, "{urls:?}");

        let actual = match bridge::segmented(&grants, urls, 8 + (seed as usize & 15)) {
            Ok(()) => 0,
            Err(bridge::BackgroundError::InvalidRedirectUrl { hop, url }) => {
                assert_eq!(urls[hop], url);
                (hop as u64) << 32 | 1
            }
            Err(bridge::BackgroundError::RedirectGrantDenied { hop, url }) => {
                assert_eq!(urls[hop], url);
                (hop as u64) << 32 | 2
            }
            other => panic!("{other:?}"),
        };
        assert_eq!(actual, expected, "segmented {urls:?}");

        let mut nested = json!([text, "\n\\\"{}", null]);
        for _ in 0..if count % 8192 == 0 { 32 } else { seed >> 62 } {
            nested = json!({"child":[nested]});
        }
        let mut state = BackgroundReducer.initial_state();
        state.durable["syncTasks"] = json!({"":{"minIntervalMs":-1},"x":{"minIntervalMs":ms},(text.clone()):{"minIntervalMs":seed,"extra":nested}});
        let durable = wire(&state.durable);
        compare(
            "ids",
            &durable,
            k::bg_ids(&durable, &mut dst).unwrap().into(),
            &dst,
            &wire(&registered_sync_ids(&state.durable)),
        );
        let event = if seed & 7 == 0 {
            ReducerInput::DurableResult {
                durable_op_id: seed,
                idempotency_key: format!("transfer:{ch}"),
                ok: seed & 8 == 0,
                payload: nested.clone(),
            }
        } else {
            let args = json!({"taskId":text,"transferId":text,"url":url,"minIntervalMs":ms,"extra":nested});
            ReducerInput::Call {
                request_id: seed,
                operation: pick(
                    33,
                    &["registerSync", "unregisterSync", "enqueueTransfer", "noop"],
                )
                .into(),
                args: serde_json::from_value(args).unwrap(),
            }
        };
        let s = wire(&json!([state, event]));
        let expected = wire(&json!(BackgroundReducer.step(&state, &event, &env)));
        compare(
            "step",
            &s,
            k::bg_step(&s, &mut buf, &mut tmp, &mut dst).unwrap().into(),
            &dst,
            &expected,
        );

        let mut host = NativeBackgroundHost::new(7, 1, HeadlessWakeBudget::default());
        let cmd =
            wire(&json!(["schedule",["a","registerSync",{"taskId":text,"minIntervalMs":ms}]]));
        let expected = match host.register_sync("a", reg) {
            Ok(()) => json!({"Ok":true}),
            Err(BackgroundError::InvalidConstraint(m)) => json!({"Err":{"InvalidConstraint":m}}),
            other => panic!("{other:?}"),
        };
        let pair = k::bg_native(snapshot, &cmd, &mut tmp, &mut buf, &mut dst).unwrap();
        compare("schedule", &cmd, pair & 0xffffffff, &dst, &wire(&expected));
        let updated = if pair >> 32 == 0 {
            snapshot.as_slice()
        } else {
            &buf[..(pair >> 32) as usize]
        };
        let mut ids = [0; 128];
        let m = k::bg_native(updated, br#"["ids"]"#, &mut tmp, &mut dst, &mut ids).unwrap();
        compare("active ids", &cmd, m, &ids, &wire(&host.active_task_ids()));

        // Exercise publication and borrowing independently of the shape of
        // the other snapshot fields. Use the real host's history as oracle.
        for _ in 0..(seed & 3) {
            let _ = host.run_headless_wake(
                &text,
                (seed >> 4) as usize,
                ms,
                (seed & 8 == 0).then_some(3),
            );
        }
        let history = host.wake_history();
        let state = wire(&json!([7,1,[25000,64],false,{(text.clone()):seed},history,{},[]]));
        let span = k::bg_history(&state, false).unwrap();
        let borrowed = k::bg_history(&state, true).unwrap();
        assert_eq!(borrowed, history.len() as u64, "{state:?}");
        assert_eq!(
            &state[(span >> 32) as usize..span as u32 as usize],
            wire(&json!(history)),
            "{state:?}"
        );

        // Drop the external door's diagnostic history between batches.
        if count > 0 && count % 1024 == 0 {
            door = fresh_door();
        }
        let op = format!("missing{ch}");
        let call = json!(["a",op,{"extra":nested},seed,"app"]);
        let cmd = wire(&json!(["call", call]));
        let request = wire(&json!(["admit", call, PACKAGE_ID, false, true, false]));
        let n = k::bg_door(snapshot, &cmd, b"null", &mut tmp, &mut buf, &mut dst).unwrap();
        compare("call", &cmd, n, &dst, &request);
        let args = serde_json::from_value(call[2].clone()).unwrap();
        let err = host
            .call_through_door(
                &mut door,
                &mut coords,
                "a",
                &op,
                args,
                seed,
                CallOrigin::App,
            )
            .unwrap_err();
        let refusal = json!({"Err":err});
        let n = k::bg_door(
            snapshot,
            &request,
            &wire(&refusal),
            &mut tmp,
            &mut buf,
            &mut dst,
        )
        .unwrap();
        compare("admit", &request, n, &dst, &wire(&json!(["done", refusal])));
        count += 1;
    }
    // Rust strings exclude ill-formed UTF-8. Check that the raw ABI refuses
    // every invalid single byte even after an otherwise granted origin.
    for tag in 0..=u8::MAX {
        let mut url = b"https://api.example/".to_vec();
        url.push(tag);
        let mut u = vec![];
        pack(&mut u, &url);
        let invalid = std::str::from_utf8(&url).is_err();
        assert_eq!(
            k::bg_redirect(&g, &u).unwrap(),
            invalid as u64,
            "byte {tag}"
        );
        if invalid {
            assert_eq!(k::bg_validate(&url, 15000, &mut dst).unwrap(), u32::MAX - 1);
            assert_eq!(k::bg_ids(&url, &mut dst).unwrap(), u32::MAX - 1);
            assert_eq!(
                k::bg_step(&url, &mut buf, &mut tmp, &mut dst).unwrap(),
                u32::MAX - 1
            );
            assert_eq!(
                k::bg_native(snapshot, &url, &mut tmp, &mut buf, &mut dst).unwrap(),
                u64::MAX - 1
            );
            assert_eq!(
                k::bg_door(snapshot, &url, b"null", &mut tmp, &mut buf, &mut dst).unwrap(),
                u64::MAX - 1
            );
            assert_eq!(k::bg_settled_reply(&url, &mut dst).unwrap(), u32::MAX - 1);
        }
    }
    println!(
        "{}",
        json!({"bg_settled_reply":count,"bg_validate":count,"bg_ids":count,"bg_step":count,
        "bg_history":count,"bg_codec":codecs,"bg_native":count,"bg_door":count,"bg_redirect":count,"bg_segment":count})
    );
}
