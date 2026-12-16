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
    for s in [
        "null",
        "false",
        "true",
        "0",
        "-1.23",
        "4e-3",
        r#"{"a":[true,4]}"#,
        r#""hello""#,
    ] {
        let mut expected = vec![];
        pack::pack(&stock::Body::parse(s).unwrap(), &mut expected);
        let body = request_json::Body::parse(s).unwrap();
        assert_eq!(expected, request_json::packet::pack(&body));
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
    let n = std::env::args().nth(1).unwrap().parse().unwrap();
    generated(n);
    binary64(n);
    ses_bindings::challenge();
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
// Exercise the public result with two legal inputs. In the challenge
// only the adapter receives the second input. A stock fallback sees
// the caller's original argument. The control must pass on equal input
// and fail exactly where the K-only input changes the observation.
static USED: AtomicUsize = AtomicUsize::new(0);

fn request_trace(alternate: bool, linked: bool) -> String {
    let digit = if alternate { "1" } else { "2" };
    let input = format!("[{}{}]", "1.2,".repeat(220), digit);
    let issued = [("GET".into(), "/".into(), input.as_bytes().to_vec())];
    let invalid = if alternate { "{" } else { "[" };
    let external = if alternate {
        json!([1.0])
    } else {
        json!([-0.0])
    };
    macro_rules! read {
        ($m:ident) => {{
            let parsed = $m::Body::parse(&input).unwrap();
            let error = $m::parse_expected(Some(invalid)).unwrap_err();
            let matched = $m::matches_request("GET", "/", Some(&parsed), &issued);
            let eq = $m::Body::Scalar(external) == $m::Body::Scalar(json!([0.0]));
            let display = $m::Error::Invalid(input.clone()).to_string();
            format!("{parsed:?} {error} {matched:?} {eq} {display}")
        }};
    }
    if linked {
        read!(request_json)
    } else {
        read!(stock)
    }
}

fn fault_trace(alternate: bool, linked: bool) -> String {
    let key = if alternate { "/aa" } else { "/bb" };
    let why = if alternate { "first" } else { "second" };
    let answer = contract_syntax::Step::AnswerFetch {
        prefix: key.into(),
        method: None,
        status: 200,
        headers: vec![("a".into(), key.into())],
        body: key.into(),
        span: Default::default(),
    };
    macro_rules! exercise {
        ($m:ident, $t:ident) => {{
            let f = $m::Failure::Fetch(FailureKind::Timeout);
            let step = f.step(key.into());
            let reply = f.reply(key);
            assert!($t.arm(&step));
            assert!($t.arm(&step));
            let unmet = $t.unmet();
            assert!($t.deliver(key, Some("GET"), |_| Err(why.into())));
            assert!($t.deliver(key, Some("GET"), |_| Ok(work())));
            assert!($t.arm(&answer));
            assert!($t.deliver(key, Some("GET"), |_| Ok(work())));
            format!("{step:?} {reply:?} {unmet:?}")
        }};
    }
    if linked {
        let mut t = test_faults::Table::default();
        let prefix = exercise!(test_faults, t);
        let present = t.probe(key, Some("GET")) != 0;
        t.observe_carrier(alternate);
        format!(
            "{prefix} {present} {} {:?} {:?}",
            t.carrier_asks(),
            t.take_messages(),
            t.hits.take()
        )
    } else {
        let mut t = reference::Table::default();
        let prefix = exercise!(reference, t);
        t.carrier_asks += usize::from(alternate);
        let hits = std::mem::take(&mut t.hits);
        let present = t.deliver(key, Some("GET"), |_| Ok(work()));
        format!(
            "{prefix} {present} {} {:?} {:?}",
            t.carrier_asks, t.errors, hits
        )
    }
}

fn challenged<const ENTRY: usize, const FALLBACK: bool>(
    trace: fn(bool, bool) -> String,
    shifted: bool,
) -> Option<bool> {
    let caller = trace(false, false);
    let expected = trace(shifted, false);
    USED.store(0, Ordering::SeqCst);
    let actual = trace(shifted, true);
    if USED.load(Ordering::SeqCst) & (1 << ENTRY) == 0 {
        return None;
    }
    assert_eq!(actual, expected);
    let returned = if FALLBACK { caller } else { actual };
    Some(returned == expected)
}

fn stock_control<const ENTRY: usize>() {
    let traces: [fn(bool, bool) -> String; 2] = [request_trace, fault_trace];
    let mut reached = false;
    for trace in traces {
        if challenged::<ENTRY, false>(trace, false).is_none() {
            continue;
        }
        reached = true;
        assert_eq!(challenged::<ENTRY, false>(trace, true), Some(true));
        assert_eq!(challenged::<ENTRY, true>(trace, false), Some(true));
        assert_eq!(challenged::<ENTRY, true>(trace, true), Some(false));
    }
    assert!(
        reached,
        "no public observation for {}",
        ses_bindings::ENTRIES[ENTRY]
    );
    println!("{}", ses_bindings::ENTRIES[ENTRY]);
}

// Stateful differential. Reuse the table after a drain, and vary each
// spelling, credit, call/fetch tag, admission result and replacement.
fn generated(count: usize) {
    use exact_engine_api::CallFailureKind;
    let mut seed = 0x9e3779b97f4a7c15u64;
    let work = work();
    let mut totals = [0usize; 4];
    for i in 0..count {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let text = ["", "\0\n", "é", "🚪", "\\\"", "\u{7f}", "\r\t", "中"];
        let name = format!("/{}{:x}", text[i % text.len()], seed);
        let variant = seed % 8;
        let fetch = variant < 5;
        let method = fetch.then_some("GET");
        let f = if fetch {
            reference::Failure::Fetch(
                [
                    FailureKind::Network,
                    FailureKind::Timeout,
                    FailureKind::Refused,
                    FailureKind::Status,
                    FailureKind::Decode,
                ][variant as usize],
            )
        } else {
            reference::Failure::Call(
                [
                    CallFailureKind::UnknownSource,
                    CallFailureKind::BadArguments,
                    CallFailureKind::Unavailable,
                ][variant as usize - 5],
            )
        };
        let step = f.step(name.clone());
        let mut a = reference::Table::default();
        let mut b = test_faults::Table::default();
        assert_eq!(a.arm(&step), b.arm(&step), "{i} {name:?}");
        if i % 7 == 0 {
            assert_eq!(a.arm(&step), b.arm(&step), "{i} {name:?}");
        }
        assert_eq!(a.unmet(), b.unmet(), "{i} {name:?}");
        let mut key = name.clone();
        if i % 5 == 0 {
            key.insert(0, '!')
        } else if fetch {
            key.push('X')
        }
        for turn in 0..2 {
            let refuse = turn == 0 && seed & 16 != 0;
            let result = || {
                if refuse {
                    Err(name.clone())
                } else {
                    Ok(work.clone())
                }
            };
            let (mut r, mut k) = (None, None);
            let stock = a.deliver(&key, method, |v| {
                r = Some(v);
                result()
            });
            let linked = b.deliver_ticket(seed, &key, method, |ticket, v| {
                assert_eq!(ticket, seed);
                k = Some(v);
                result()
            });
            assert_eq!((stock, r), (linked, k), "{i} {key:?} {step:?}");
            assert_eq!(a.errors, b.messages(), "{i} {key:?}");
            totals[if !stock {
                0
            } else if refuse {
                1
            } else {
                2
            }] += 1;
        }
        assert_eq!(a.unmet(), b.unmet(), "{i} {name:?}");
        assert_eq!(a.errors, b.take_messages(), "{i} {name:?}");
        let got = b.hits.take();
        assert_eq!(a.hits.len(), got.len(), "{i} {name:?}");
        for (r, k) in a.hits.iter().zip(got) {
            assert_eq!(r.reply, k.reply, "{i} {name:?}");
            assert_eq!(r.work, k.work, "{i} {name:?}");
        }
        if i % 31 == 0 {
            assert_eq!(a.arm(&step), b.arm(&step), "{i} {name:?}");
            assert_eq!(
                a.deliver(&name, method, |_| Ok(work.clone())),
                b.deliver(&name, method, |_| Ok(work.clone())),
                "{i} {name:?}"
            );
            assert_eq!(b.hits.take().len(), 1, "{i} {name:?}");
            totals[3] += 1;
        }
    }
    assert_eq!(totals[..3].iter().sum::<usize>(), count * 2);
    println!(
        "{count} {} {} {} {}",
        totals[0], totals[1], totals[2], totals[3]
    );
}
mod pack;

fn binary64(n: usize) {
    // Nonfinite numbers are outside serde_json::Number. Exercise the
    // full bit domain at the numeric boundary and compare every valid
    // public Number against the unmodified Body::Scalar equality.
    let special = [
        0,
        (-0.0f64).to_bits(),
        f64::INFINITY.to_bits(),
        f64::NEG_INFINITY.to_bits(),
        f64::NAN.to_bits(),
        1,
        0x8000000000000001,
        0x7ff0000000000001,
        0xfff8000000000001,
        f64::MAX.to_bits(),
    ];
    let mut state = 0x6789abcd1234fedcu64;
    let mut finite = 0;
    let mut other = 0;
    for i in 0..n {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let bits = special.get(i).copied().unwrap_or(state);
        let x = f64::from_bits(bits);
        let key = if x == 0.0 { 0 } else { x.to_bits() };
        assert_eq!(
            ses_bindings::ses_float_key(bits).unwrap(),
            key,
            "{i} {bits:x}"
        );
        let row = ses_bindings::SesBody {
            tag: 9,
            ..Default::default()
        };
        let mut dst = [0; 9];
        assert_eq!(
            ses_bindings::ses_checks_field(&row, &[], bits, &mut dst).unwrap(),
            9
        );
        assert_eq!(
            (dst[0], &dst[1..]),
            (9, &key.to_le_bytes()[..]),
            "{i} {bits:x}"
        );
        if let Some(a) = serde_json::Number::from_f64(x) {
            let y = if i % 2 == 0 { -x } else { x };
            let b = serde_json::Number::from_f64(y).unwrap();
            let (a, b) = (serde_json::Value::Number(a), serde_json::Value::Number(b));
            let lhs = request_json::Body::Scalar(a.clone());
            let rhs = request_json::Body::Scalar(b.clone());
            assert_eq!(request_json::packet::pack(&lhs), dst, "{i} {bits:x}");
            assert_eq!(
                stock::Body::Scalar(a) == stock::Body::Scalar(b),
                lhs == rhs,
                "{i} {bits:x}"
            );
            finite += 1;
        } else {
            assert!(!x.is_finite());
            other += 1;
        }
    }
    println!("{} {finite} {other}", finite + other);
}
