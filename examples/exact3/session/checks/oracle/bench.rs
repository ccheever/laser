use exact_engine_api::{CallFailureKind as C, FailureKind as F, Reply};
#[allow(dead_code)]
#[path = "../session/src/test_faults.rs"]
mod faults;
mod request_json;
#[path = "../session/src/request_json.rs"]
mod stock;
#[allow(dead_code)]
mod test_faults;
use faults::Failure::{self, Call, Fetch};
use std::hint::black_box;
use std::time::Instant;

use ses_bindings as k;
mod ses_bindings {
    include!(env!("SES_BINDINGS"));
}

fn sample(k_mode: bool, cases: &[(Failure, String)], rounds: usize) -> (u128, usize) {
    let start = Instant::now();
    let mut total = 0;
    for _ in 0..rounds {
        for (i, (kind, name)) in cases.iter().enumerate() {
            let text = if black_box(k_mode) {
                let mut out = vec![0; name.len() + 64];
                let n =
                    k::ses_failure_reply(black_box(i as u32), black_box(name.as_bytes()), &mut out)
                        .unwrap();
                assert!(n >= 0);
                out.truncate(n as usize);
                String::from_utf8(out).unwrap()
            } else {
                match black_box(*kind).reply(black_box(name)) {
                    Reply::Failed { message, .. } => message,
                    Reply::Called(Err(error)) => error.message,
                    _ => unreachable!(),
                }
            };
            total += black_box(text).len();
        }
    }
    (start.elapsed().as_nanos(), total)
}

fn request(k_mode: bool, rounds: usize) -> (u128, usize) {
    let expected = r#"{"b":[true,-1.2,"中"],"a":1.00}"#;
    let issued = [(
        "PATCH".into(),
        "/1".into(),
        r#"{"a":1,"b":[true,-12e-1,"中"]}"#.as_bytes().to_vec(),
    )];
    let start = Instant::now();
    let mut total = 0;
    for _ in 0..rounds {
        let matched = if black_box(k_mode) {
            let body = request_json::parse_expected(Some(black_box(expected))).unwrap();
            request_json::matches_request("PATCH", "/1", body.as_ref(), black_box(&issued)).unwrap()
        } else {
            let body = stock::parse_expected(Some(black_box(expected))).unwrap();
            stock::matches_request("PATCH", "/1", body.as_ref(), black_box(&issued)).unwrap()
        };
        assert!(matched);
        total += usize::from(black_box(matched));
    }
    (start.elapsed().as_nanos(), total)
}

fn delivery(k_mode: bool, rounds: usize) -> (u128, usize) {
    use exact_engine_api::{CapabilityInfo, Work};
    let work = Work {
        capability: CapabilityInfo {
            session: 1,
            ticket: 1,
            generation: 1,
            owner: 0,
            kind: serde_json::from_str(r#""OneShot""#).unwrap(),
        },
        target: "item".into(),
        method: "GET".into(),
        url: "/a".into(),
        headers: vec![],
        body: vec![],
        forced: false,
        cacheable: false,
    };
    let failure = Fetch(F::Timeout);
    let step = failure.step("/".into());
    let expected = failure.reply("/a");
    let msg = format!("{}: stale", step.failure_line().unwrap());
    let start = Instant::now();
    let mut total = 0;
    for _ in 0..rounds {
        let (actual, reply, errors) = if black_box(k_mode) {
            let mut table = test_faults::Table::default();
            assert!(table.arm(black_box(&step)));
            assert!(table.deliver("/a", Some("GET"), |_| Err("stale".into())));
            assert!(table.deliver("/a", Some("GET"), |_| Ok(work.clone())));
            let hit = table.hits.take().pop().unwrap();
            (hit.work, hit.reply, table.messages())
        } else {
            let mut table = faults::Table::default();
            assert!(table.arm(black_box(&step)));
            assert!(table.deliver("/a", Some("GET"), |_| Err("stale".into())));
            assert!(table.deliver("/a", Some("GET"), |_| Ok(work.clone())));
            let hit = table.hits.pop().unwrap();
            (hit.work, hit.reply, table.errors)
        };
        assert_eq!(actual.url, work.url);
        assert_eq!(actual.capability.ticket, work.capability.ticket);
        assert_eq!(reply, expected);
        assert_eq!(errors.as_slice(), std::slice::from_ref(&msg));
        total += black_box(errors).len();
    }
    (start.elapsed().as_nanos(), total)
}

fn main() {
    let kinds = [
        Fetch(F::Network),
        Fetch(F::Timeout),
        Fetch(F::Refused),
        Fetch(F::Status),
        Fetch(F::Decode),
        Call(C::UnknownSource),
        Call(C::BadArguments),
        Call(C::Unavailable),
    ];
    let cases: Vec<_> = kinds
        .into_iter()
        .enumerate()
        .map(|(i, f)| (f, format!("source/{i}/")))
        .collect();
    let side = std::env::args().nth(1).unwrap();
    let mode = std::env::args().nth(2).unwrap();
    let measure = |k, n| {
        if mode == "delivery" {
            delivery(k, n)
        } else if mode == "request" {
            request(k, n)
        } else {
            sample(k, &cases, n)
        }
    };
    if side != "paired" {
        println!("{:?}", measure(side == "k", 200000));
        return;
    }
    for i in 0..13 {
        let a = measure(i % 2 == 1, 20000);
        let b = measure(i % 2 == 0, 20000);
        let c = measure(false, 20000);
        assert!(a.1 == b.1 && b.1 == c.1);
        let (r, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
        if i >= 2 {
            println!("{},{},{},{}", r.0, k.0, c.0, r.1);
        }
    }
}
