// Access private table results by compiling its exact source alongside the linked crate.
#[allow(dead_code)]
#[path = "../src/test_faults.rs"]
mod private;
use contract_syntax::{CallFailure as C, FetchFailure as F, Step};
use exact_engine_api::{CapabilityInfo, Reply, Work};
use serde_json::{json, Value};

fn work(name: &str) -> Work<CapabilityInfo> {
    Work {
        capability: CapabilityInfo {
            session: 1,
            ticket: 1,
            generation: 1,
            owner: 0,
            kind: serde_json::from_str(r#""OneShot""#).unwrap(),
        },
        target: "item".into(),
        method: "GET".into(),
        url: name.into(),
        headers: vec![],
        body: vec![],
        forced: false,
        cacheable: false,
    }
}

fn law(lines: u32, calls: bool, seed: bool) {
    let mut t = private::Table::default();
    let mut armed = 0;
    for i in 0..lines {
        let name = format!("source/{i}/");
        let failure = if calls {
            private::Failure::Call(exact_engine_api::CallFailureKind::Unavailable)
        } else {
            private::Failure::Fetch(exact_engine_api::FailureKind::Timeout)
        };
        armed += usize::from(t.arm(&failure.step(name)));
    }
    let name = if calls { "source/0/" } else { "source/0/item" };
    let mut hits = vec![];
    for _ in 0..2 {
        hits.push(t.deliver(name, (!calls).then_some("GET"), |_| Ok(work(name))));
    }
    // Counts is cfg(test). Its two readings are taken from the instrumented
    // tests by the separate integrated run. Never infer them from the result.
    println!(
        "{}",
        json!([
            "law",
            lines,
            calls,
            seed,
            armed,
            hits,
            t.hits.len(),
            t.unmet().len()
        ])
    );
}

fn trace(ops: &[(u32, &str, Option<&str>, u32, Option<u32>)]) {
    let mut t = private::Table::default();
    let mut events = vec![];
    for &(op, key, method, kind, times) in ops {
        let span = Default::default();
        let mut reply = Value::Null;
        let mut word = None;
        let accepted = if op <= 1 {
            t.deliver(key, method, |r| {
                reply = match r {
                    Reply::Failed { kind, .. } => json!(kind as u32),
                    Reply::Called(Err(e)) => json!(e.kind as u32 + 5),
                    Reply::Response { status, .. } => json!(status),
                    _ => unreachable!(),
                };
                if op == 0 {
                    Err("stale generation".into())
                } else {
                    Ok(work(key))
                }
            })
        } else {
            let step = match op {
                9 => Step::AnswerFetch {
                    prefix: key.into(),
                    method: method.map(str::to_owned),
                    status: kind as u16,
                    headers: vec![],
                    body: String::new(),
                    span,
                },
                10 => Step::FailFetch {
                    prefix: key.into(),
                    kind: if kind == u32::MAX {
                        None
                    } else {
                        Some([F::Timeout, F::Refused, F::Status, F::Decode][kind as usize])
                    },
                    times,
                    span,
                },
                11 => Step::FailCall {
                    source: key.into(),
                    kind: [C::UnknownSource, C::BadArguments, C::Unavailable][kind as usize],
                    times: times.unwrap(),
                    span,
                },
                12 => Step::PassFetch {
                    prefix: key.into(),
                    span,
                },
                _ => unreachable!(),
            };
            word = step.failure_line();
            if op == 9 {
                word = Some(format!("answer fetch {key:?}"))
            }
            t.arm(&step)
        };
        events.push(json!([
            op,
            key,
            method,
            kind,
            times,
            word,
            accepted,
            reply,
            t.hits.len(),
            t.unmet(),
            t.errors
        ]));
    }
    println!("{}", json!(["trace", events]));
}

fn payloads() {
    let mut table = private::Table::default();
    let prefix = "/reply";
    for (status, body, pairs) in [
        (u16::MAX, "abc\0é", vec![("a", ""), ("a", "中"), ("", "v")]),
        (0, "", vec![]),
        (201, "reused", vec![("x", "y")]),
    ] {
        let headers: Vec<(String, String)> = pairs
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect();
        let step = Step::AnswerFetch {
            prefix: prefix.into(),
            method: None,
            status,
            headers: headers.clone(),
            body: body.into(),
            span: Default::default(),
        };
        assert!(table.arm(&step));
        let mut delivered = None;
        assert!(table.deliver(prefix, Some("GET"), |r| {
            let Reply::Response {
                status,
                headers,
                body,
            } = r
            else {
                unreachable!()
            };
            delivered = Some((status, headers, String::from_utf8(body).unwrap()));
            Ok(work(prefix))
        }));
        println!(
            "{}",
            json!(["payload", status, headers, body, delivered.unwrap()])
        );
    }
}

pub fn emit() {
    payloads();
    for lines in [1, 64] {
        for calls in [false, true] {
            for seed in [false, true] {
                law(lines, calls, seed);
            }
        }
    }
    let name = "https://fixture.example/a";
    let get = Some("GET");
    let post = Some("POST");
    trace(&[
        (10, "https://fixture.example/", None, 2, Some(1)),
        (10, name, None, 3, Some(1)),
        (0, name, get, 0, None),
        (1, name, get, 0, None),
        (1, name, get, 0, None),
        (1, name, get, 0, None),
    ]);
    let url = "/meals/1";
    trace(&[
        (9, "/", None, 500, None),
        (9, "/meals", None, 201, None),
        (9, "/meals", post, 422, None),
        (1, url, post, 0, None),
        (1, url, get, 0, None),
        (12, "/meals", None, 0, None),
        (1, url, post, 0, None),
        (1, url, get, 0, None),
    ]);
    trace(&[
        (10, "", None, 0, None),
        (1, "abc", get, 0, None),
        (10, "a", None, u32::MAX, Some(0)),
        (10, "a", None, 1, Some(2)),
        (10, "a", None, 3, None),
        (9, "a", post, 401, None),
        (0, "a", post, 0, None),
        (1, "a", get, 0, None),
        (1, "a", get, 0, None),
        (12, "unknown", None, 0, None),
        (12, "a", None, 0, None),
        (1, "a", get, 0, None),
    ]);
    trace(&[
        (11, "", None, 0, Some(1)),
        (11, "β", None, 1, Some(2)),
        (11, "A", None, 2, Some(1)),
        (1, "β1", None, 0, None),
        (1, "β", get, 0, None),
        (1, "β", None, 0, None),
        (1, "β", None, 0, None),
        (1, "β", None, 0, None),
        (1, "", None, 0, None),
        (11, "A", None, 0, Some(u32::MAX)),
        (1, "A", None, 0, None),
    ]);
    trace(&[
        (10, "a", None, 0, Some(1)),
        (9, "a", Some(""), 202, None),
        (1, "a", Some(""), 0, None),
        (12, "a", None, 0, None),
        (9, "a", get, 300, None),
        (9, "a", get, 303, None),
        (1, "a", get, 0, None),
        (1, "a", post, 0, None),
    ]);
}
