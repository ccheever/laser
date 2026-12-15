use crate::{api::*, served as r, Refusal, Seed};
use serde_json::json;
#[allow(dead_code)]
mod k {
    include!(concat!(env!("VFY_BUILD"), "/k_served.rs"));
    pub fn seeded(s: &str) -> Option<Seed> {
        seed(s)
    }
}
fn make(i: u32) -> Result<Receipt, Refusal> {
    if i == 0 {
        return Err(Refusal::Failed("bad".into()));
    }
    if i == 1 {
        return Err(Refusal::NoApp("gone".into()));
    }
    let evidence = Evidence::Checked(Validation::termination());
    let inputs = vec!["open /".into(), "back".into()];
    let example = Counterexample {
        inputs: inputs.clone(),
    }
    .replayed(1, 1, "c".into(), inputs.clone())
    .unwrap()
    .with_test_contract("x".into(), &inputs, "c")
    .unwrap();
    let mut claims = Fact::ALL.map(|f| Claim::held(f, evidence.clone(), "ok".into(), vec![]));
    let mut props = vec![];
    if i > 2 {
        claims[2] = Claim::refuted(
            Fact::Urls,
            evidence.clone(),
            example.clone(),
            "bad".into(),
            vec![],
        );
        props.push(Claim::authored(
            "x".into(),
            Outcome::False {
                evidence,
                counterexample: example,
            },
            "bad".into(),
        ));
    }
    if i > 3 {
        claims[1] = Claim::unknown(Fact::Termination, "slow".into(), "again".into());
        props.push(Claim::authored(
            "y".into(),
            Outcome::Unknown {
                obligation: "unread".into(),
            },
            "?".into(),
        ));
    }
    Ok(Receipt::with_properties("app".into(), vec!["test".into()], claims.into(), props).unwrap())
}
pub fn run() {
    for s in [
        "",
        "restores-panic",
        "request-skips-presentation",
        "call-skips-later-cancelled",
        "request-stops-at-first-failure",
        "request-wrong-failure-word",
        "result-redirects-duplicate",
        "termination-omits-render",
        "termination-drops-warning",
        "scene-skips-unread",
        "timer-skips-deadline",
        "url-uses-live",
        "other",
    ] {
        std::env::set_var(r::SEED, s);
        let a = r::oracle_seed();
        assert_eq!(a, k::seeded(s));
        println!("{}", json!([s, (a == Some(Seed::RestoresPanic)) as u32]));
    }
    std::env::remove_var(r::SEED);
    for i in 0..5 {
        assert_eq!(
            json!(r::receipt(make(i))),
            json!(k::receipt(make(i))),
            "{i}"
        );
    }
    for m in [
        None,
        Some("path"),
        Some("key"),
        Some("exact-state"),
        Some("wrong"),
    ] {
        let p = std::path::Path::new("no-such-session-verifier-app");
        assert_eq!(
            json!(r::served(p, None, None, m.map(String::from))),
            json!(k::served(p, None, None, m.map(String::from)))
        );
    }
}
pub fn bench() {
    use std::{hint::black_box, time::Instant};
    eprintln!("served wire_frames=96");
    let measure = |laser: bool| {
        let start = Instant::now();
        for _ in 0..128 {
            black_box(if laser {
                k::receipt(make(4))
            } else {
                r::receipt(make(4))
            });
        }
        start.elapsed().as_nanos()
    };
    black_box((measure(true), measure(false)));
    for i in 0..21 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("served {r} {k} {}", measure(false));
    }
}
