// Built as an example beside the unmodified exact-session crate.
use exact_engine_api::{CallFailureKind as C, FailureKind as F, Reply};
use exact_session::test_driver::Failure::{Call, Fetch};

mod pack;
mod requests;
#[path = "traces.rs"]
mod traces;
fn main() {
    traces::emit();
    requests::emit();
    let laws = include_str!("../src/test_faults_tests.rs");
    let mut names = vec![String::new(), "a\0\nÿ".into(), "x".repeat(165)];
    for literal in [
        "source/0/",
        "source/0/item",
        "https://fixture.example/a",
        "/meals/1",
    ] {
        assert!(laws.contains(literal));
        names.push(literal.into());
    }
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
    let mut seed = 41_u32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        names.push(format!("source/{seed}/"));
    }
    for (i, kind) in kinds.into_iter().enumerate() {
        for name in &names {
            let (variant, message) = match kind.reply(name) {
                Reply::Failed { kind, message } => (kind as u32, message),
                Reply::Called(Err(error)) => (5 + error.kind as u32, error.message),
                _ => unreachable!(),
            };
            let (op, word, times) = match kind.step(name.clone()) {
                contract_syntax::Step::FailFetch {
                    prefix,
                    kind,
                    times,
                    ..
                } => {
                    assert_eq!(&prefix, name);
                    (10, kind.map_or(u32::MAX, |k| k as u32), times.unwrap())
                }
                contract_syntax::Step::FailCall {
                    source,
                    kind,
                    times,
                    ..
                } => {
                    assert_eq!(&source, name);
                    (11, kind as u32, times)
                }
                _ => unreachable!(),
            };
            println!(
                "{}",
                serde_json::json!([i, name, variant, message, op, word, times])
            );
        }
    }
}
