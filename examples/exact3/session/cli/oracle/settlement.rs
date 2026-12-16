use exact_engine_api::{CapabilityInfo, Kind, Verdict, Work};
use exact_op::Outcome;
use serde_json::{json, Value};
include!("private/settlement.rs");

fn release(ticket: u64, target: &str, method: &str, url: &str, forced: bool, body: &[u8]) -> Value {
    let item = Work {
        capability: CapabilityInfo {
            ticket,
            session: 1,
            generation: 2,
            owner: 3,
            kind: Kind::OneShot,
        },
        target: target.into(),
        method: method.into(),
        url: url.into(),
        forced,
        body: body.to_vec(),
        headers: vec![("name".into(), "value".into())],
        cacheable: false,
    };
    let value = released(&item);
    println!(
        "{}",
        json!(["work", [ticket, target, method, url, forced, body], value])
    );
    value
}

fn result(
    checkpoint: &str,
    url: &str,
    work: Vec<Value>,
    cancelled: Vec<u64>,
    verdict: Option<Verdict>,
    why: Option<&str>,
) {
    let mut done = settled_at(
        checkpoint.into(),
        url.into(),
        work.clone(),
        cancelled.clone(),
    );
    if let Some(v) = verdict {
        report_reply_refusal(&mut done, v, why);
    }
    assert!(done.findings.is_empty() && done.next.is_empty() && done.artifacts.is_empty());
    let tag = verdict.map_or(22, |v| Verdict::ALL.iter().position(|k| *k == v).unwrap());
    println!(
        "{}",
        json!([
            "settled",
            [checkpoint, url, work, cancelled, tag, why],
            done.result,
            done.text
        ])
    );
}

fn main() {
    let empty = release(0, "", "", "", false, b"");
    let plain = release(1, "notes", "GET", "/list", true, b"test");
    let complex = release(
        u64::MAX,
        "\"1\"",
        "POST",
        "/\u{1}💡",
        true,
        b"\\\n\r\t\0\x08\x0c\x7f\"\xff\xf0\x9f\x92",
    );
    for body in [
        &b"\xc2"[..],
        b"\xe2\x82\xff",
        b"\xf0\x9fA",
        b"\xed\xa0\x80",
        b"\xf4\x90",
        b"\xf5\xc0\xff",
        b"a\0b",
        "文🪶".as_bytes(),
    ] {
        release(10, "x", "PUT", "/a", false, body);
    }
    let mut seed = 0x9db5714a_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed >> 32
    };
    for n in 1..=16 {
        let data: Vec<u8> = (0..n).map(|_| next() as u8).collect();
        release(next(), "collection", "PATCH", "/write", n % 2 == 0, &data);
    }
    result("", "", vec![], vec![], None, None);
    result(
        "0.0000000000000000",
        "/",
        vec![empty.clone()],
        vec![0],
        None,
        None,
    );
    result(
        "foo\n\"",
        "/%\t\\",
        vec![plain.clone(), complex, empty.clone()],
        vec![0, u64::MAX, 7, 7],
        None,
        None,
    );
    for verdict in Verdict::ALL {
        result("2.0", "/1", vec![], vec![], Some(*verdict), None);
    }
    for verdict in [Verdict::CommitRefused, Verdict::ReplyRefused] {
        for why in [Some(""), Some("lost 🪶"), Some("a\nb\0\\\"")] {
            result(
                "1.x",
                "/2",
                vec![plain.clone(), plain.clone()],
                vec![1, 2],
                Some(verdict),
                why,
            );
        }
    }
}
