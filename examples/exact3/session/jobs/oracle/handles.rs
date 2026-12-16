use super::*;
use serde_json::json;

fn work(h: &mut Handles, dir: &std::path::Path, key: &str, host: &str) {
    stage::write(dir, "launch").unwrap();
    h.work.insert(
        key.to_owned(),
        Work {
            info: WorkHandle {
                handle: key.into(),
                kind: "open".into(),
                host: host.into(),
                url: "/".into(),
                started_at_ms: 0,
                state: "running".into(),
                stage: "launch".into(),
                stage_elapsed_ms: 0,
                verdict: None,
            },
            dir: dir.to_owned(),
            finished: None,
        },
    );
}

fn verdict() -> OpenVerdict {
    OpenVerdict {
        result: json!({"checkpoint":"done"}),
        text: String::new(),
        findings: vec![],
    }
}

pub(crate) fn sample(dir: &std::path::Path) {
    for host in [
        "", "/", "//", ".", "..", ".a", "./web", "web", "ios", "a#2", "web/.", "a//././", "/web",
        "web//x", "web/..", "web/.x", "a\\b", "日本",
    ] {
        let mut parts = std::path::Path::new(host).components();
        let valid = matches!(
            (parts.next(), parts.next()),
            (Some(std::path::Component::Normal(_)), None)
        );
        println!("{}", json!(["valid", host, valid]));
    }
    let mut h = Handles::default();
    let keys = [
        "s/open-2",
        "s/open-10",
        "s/open-1",
        "s/open-21",
        "s/open-11",
    ];
    for (i, key) in keys.iter().enumerate() {
        work(
            &mut h,
            &dir.join(i.to_string()),
            key,
            if i == 2 { "ios" } else { "web" },
        );
    }
    let order = h
        .list()
        .unwrap()
        .iter()
        .map(|w| keys.iter().position(|k| *k == w.handle).unwrap() + 1)
        .collect::<Vec<_>>();
    let busy = h.blocked_host("web").unwrap();
    assert_eq!(busy.code, Code::Busy);
    h.finish(keys[1], verdict(), Instant::now());
    let next = h.blocked_host("web").unwrap();
    println!(
        "{}",
        json!([
            "order",
            keys,
            order,
            busy.message,
            next.message,
            h.blocked_host("unknown").is_some()
        ])
    );
    drop(h);
    for (key, bound, finish, closed) in [
        ("foreign", 86400001_u64, None, false),
        ("open-1", 86400001, None, false),
        ("open-1", 86400000, None, false),
        ("open-1", 0, None, false),
        ("open-1", 0, Some(-1_i32), false),
        ("open-1", 0, Some(0), false),
        ("open-1", 0, Some(1), false),
        ("open-1", 86400000, None, true),
        ("open-1", 7_000, Some(-1), false),
    ] {
        let mut h = Handles::default();
        work(&mut h, dir, "open-1", "ios");
        let (send, recv) = std::sync::mpsc::channel();
        h.wait(19, key.into(), bound, send, "now".into());
        let admitted = h.deadline().is_some();
        if let Some(delta) = finish {
            let at = h.deadline().unwrap() + Duration::from_nanos((delta + 1) as u64)
                - Duration::from_nanos(1);
            h.finish(key, verdict(), at);
        }
        if closed {
            drop(h)
        } else {
            h.wake("now")
        }
        let (action, message) = match recv.try_recv() {
            Err(std::sync::mpsc::TryRecvError::Empty) => (1, String::new()),
            Ok(reply) => {
                assert_eq!(reply.seq, 19);
                match reply.result {
                    Ok(Answer::OpenDone(_)) => {
                        assert_eq!(reply.checkpoint, "done");
                        (2, String::new())
                    }
                    Err(error) => match error.code {
                        Code::Busy => (0, error.message),
                        Code::Malformed => (-2, error.message),
                        Code::Closed => (5, String::new()),
                        Code::Missed => {
                            let (prefix, elapsed) = error.message.rsplit_once(" (").unwrap();
                            assert!(elapsed.strip_suffix(" ms)").unwrap().parse::<u64>().is_ok());
                            (
                                if finish.is_some() { 4 } else { 3 },
                                format!("{prefix} (42 ms)"),
                            )
                        }
                        _ => panic!("{error:?}"),
                    },
                    _ => panic!("unexpected reply"),
                }
            }
            _ => panic!("lost waiter"),
        };
        println!(
            "{}",
            json!(["wait", key, bound, finish, closed, admitted, action, message])
        );
    }
}

pub(crate) fn walk(dir: &std::path::Path) {
    for (registered, app, depth, states) in [
        (false, false, None, None),
        (false, true, None, None),
        (true, false, None, None),
        (true, true, None, None),
        (true, true, Some(0), None),
        (true, true, None, Some(0)),
        (true, true, Some(u32::MAX), Some(u64::MAX)),
    ] {
        let mut h = Handles::default();
        let verifier: crate::Verifier = std::sync::Arc::new(move |_, d, s, m| {
            assert_eq!((d, s, m), (depth, states, Some("merge".into())));
            verdict()
        });
        let (send, recv) = std::sync::mpsc::channel();
        let started = h.verify(
            registered.then_some(&verifier),
            Verify {
                app: app.then_some(dir),
                dir,
                depth,
                states,
                merge: Some("merge".into()),
            },
            send,
        );
        let (state, text) = match started {
            Err(e) if e.code == Code::NoHost => (3, e.message),
            Err(e) if e.code == Code::Malformed => (4, e.message),
            Err(e) => panic!("{e:?}"),
            Ok(info) => {
                h.join();
                assert!(matches!(recv.try_recv(), Ok(Msg::Verified(..))));
                (1, info.url)
            }
        };
        println!(
            "{}",
            json!(["walk", registered, app, depth, states, state, text])
        );
    }
}
