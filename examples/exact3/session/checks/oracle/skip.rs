// Link both the unmodified crate and the production adapter. Only the
// copy of the generated FFI used by this probe has the injected faults.
#![allow(dead_code)]
use exact_engine_api::{CapabilityInfo, FailureKind, Work};
use exact_session::request_json as stock;
use serde_json::json;
use std::sync::atomic::{AtomicUsize, Ordering};
#[path = "../src/test_faults.rs"]
mod reference;
mod request_json;
mod ses_bindings;
mod test_faults;
static REPLACE: AtomicUsize = AtomicUsize::new(0);
static SKIP: AtomicUsize = AtomicUsize::new(0);

fn work() -> Work<CapabilityInfo> {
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
        url: "/z".into(),
        headers: vec![],
        body: vec![],
        forced: false,
        cacheable: false,
    }
}

fn compare() {
    let v = r#"{"z":[true,1.0]}"#;
    let stock = stock::Body::parse(v).unwrap();
    let actual = request_json::Body::parse(v).unwrap();
    assert_eq!(format!("{stock:?}"), format!("{actual:?}"));
    assert_eq!(
        stock::parse_expected(Some("{")).unwrap_err(),
        request_json::parse_expected(Some("{")).unwrap_err()
    );
    let issued = [("GET".into(), "/z".into(), v.as_bytes().to_vec())];
    assert_eq!(
        stock::matches_request("GET", "/z", Some(&stock), &issued),
        request_json::matches_request("GET", "/z", Some(&actual), &issued)
    );
    let wide = format!("[{}0]", "-1.25,".repeat(200));
    for text in [&wide[..], "1e9223372036854775808", r#"{"b":0,"a":-0.02}"#] {
        assert_eq!(
            format!("{:?}", stock::Body::parse(text)),
            format!("{:?}", request_json::Body::parse(text))
        );
        assert_eq!(
            stock::parse_expected(Some(text)).err(),
            request_json::parse_expected(Some(text)).err()
        );
    }
    let message = "x".repeat(65535) + "🎨";
    assert_eq!(
        request_json::Error::Invalid(message.clone()).to_string(),
        message
    );
    let values = [
        json!(null),
        json!(""),
        json!({"a":[1, -3, 0.0]}),
        json!({"a":[1, -3, -0.0]}),
        json!(1.2),
        json!(-4.4),
        json!(u64::MAX),
    ];
    for a in &values {
        for b in &values {
            assert_eq!(
                stock::Body::Scalar(a.clone()) == stock::Body::Scalar(b.clone()),
                request_json::Body::Scalar(a.clone()) == request_json::Body::Scalar(b.clone())
            );
        }
    }
    let mut r = reference::Table::default();
    let mut k = test_faults::Table::default();
    let a = reference::Failure::Fetch(FailureKind::Status);
    let b = test_faults::Failure::Fetch(FailureKind::Status);
    assert_eq!(a.reply("/z"), b.reply("/z"));
    for key in ["/z", "/a", "/a"] {
        let step = a.step(key.into());
        let bridge = b.step(key.into());
        assert_eq!(format!("{step:?}"), format!("{bridge:?}"));
        assert_eq!(r.arm(&step), k.arm(&bridge));
        assert_eq!(r.unmet(), k.unmet());
        assert_eq!(r.errors, k.messages());
    }
    for configured in [true, false, true] {
        r.carrier_asks += usize::from(configured);
        assert_eq!(r.carrier_asks as u64, k.observe_carrier(configured));
        assert_eq!(r.carrier_asks, k.carrier_asks());
    }
    let refused = r.deliver("/z", Some("GET"), |_| Err("refused".into()));
    assert_eq!(
        refused,
        k.deliver_ticket(u64::MAX, "/z", Some("GET"), |ticket, _| {
            assert_eq!(ticket, u64::MAX);
            Err("refused".into())
        })
    );
    assert_eq!(r.errors, k.messages());
    let result = r.deliver("/z", Some("GET"), |_| Ok(work()));
    assert_eq!(result, k.probe("/z", Some("GET")) != 0);
    assert_eq!(result, k.deliver("/z", Some("GET"), |_| Ok(work())));
    for status in [u16::MAX, 0, 201] {
        let step = contract_syntax::Step::AnswerFetch {
            prefix: "/reply".into(),
            method: None,
            status,
            headers: vec![("a".into(), String::new()), ("a".into(), "中".into())],
            body: "abc\0é".into(),
            span: Default::default(),
        };
        assert_eq!(r.arm(&step), k.arm(&step));
        let mut stock = None;
        let mut linked = None;
        assert!(r.deliver("/reply", Some("GET"), |v| {
            stock = Some(v);
            Ok(work())
        }));
        assert!(k.deliver("/reply", Some("GET"), |v| {
            linked = Some(v);
            Ok(work())
        }));
        assert_eq!(stock, linked);
    }
    for _ in 0..40 {
        assert_eq!(
            r.deliver("/reply", Some("GET"), |_| Ok(work())),
            k.deliver("/reply", Some("GET"), |_| Ok(work()))
        );
    }
    assert_eq!(r.hits.len(), k.hits.len());
    assert_eq!(
        format!("{:?}", &r.hits[2..]),
        format!("{:?}", k.hits.from(2).collect::<Vec<_>>())
    );
    assert_eq!(format!("{:?}", r.hits), format!("{:?}", k.hits.take()));
    assert!(k.hits.is_empty());
    assert_eq!(std::mem::take(&mut r.errors), k.take_messages());
    assert_eq!(r.errors, k.messages());
    assert_eq!(r.unmet(), k.unmet());
}

// Compare the typed public projections independently of the packet oracle.
fn projections() {
    for line in include_str!("ses_vectors.jsonl").lines() {
        let row: serde_json::Value = serde_json::from_str(line).unwrap();
        match row[0].as_str() {
            Some("parse") => {
                let input = row[1].as_str().unwrap();
                assert_eq!(
                    format!("{:?}", stock::Body::parse(input)),
                    format!("{:?}", request_json::Body::parse(input)),
                    "{input:?}"
                );
                assert_eq!(
                    format!("{:?}", stock::parse_expected(Some(input))),
                    format!("{:?}", request_json::parse_expected(Some(input))),
                    "{input:?}"
                );
            }
            Some("match") => {
                let method = row[1].as_str().unwrap();
                let url = row[2].as_str().unwrap();
                let text = row[3].as_str();
                let a = stock::parse_expected(text).unwrap();
                let b = request_json::parse_expected(text).unwrap();
                let payload: Vec<u8> = serde_json::from_value(row[8].clone()).unwrap();
                let issued = vec![
                    (
                        row[6].as_str().unwrap().to_owned(),
                        row[7].as_str().unwrap().to_owned(),
                        payload
                    );
                    row[5].as_u64().unwrap() as usize
                ];
                assert_eq!(
                    stock::matches_request(method, url, a.as_ref(), &issued),
                    request_json::matches_request(method, url, b.as_ref(), &issued),
                    "{line}"
                );
            }
            _ => {}
        }
    }
}

fn main() {
    projections();
    compare();
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for (mode, selector) in [("skip", &SKIP), ("replace answer", &REPLACE)] {
        for (i, name) in ses_bindings::ENTRIES.iter().enumerate() {
            selector.store(i + 1, Ordering::SeqCst);
            let rejected = std::panic::catch_unwind(compare).is_err();
            selector.store(0, Ordering::SeqCst);
            if !rejected {
                std::panic::set_hook(hook);
                panic!("accepted {mode} for {name}");
            }
            println!("{name}");
        }
    }
}
