// A seeded composition of the two public text interfaces. Inputs here are
// synthetic. No transport, credential backend or external service runs.
use exact_auth_oauth::{AccountSnapshot, AccountState, AuthError, AuthOutcome};
use exact_plan::{builder::PlanBuilder, TypeKind};
extern crate self as ad_bindings;
include!(concat!(env!("AD_ABI"), "/door.rs"));
mod headers {
    include!(concat!(env!("AD_SOURCE"), "/headers.rs"));
}
mod account {
    include!(concat!(env!("AD_SOURCE"), "/account.rs"));
}
fn main() {
    let mut seed = 0xace31u32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 8
    };
    let choose = |r: u32| {
        [
            "",
            "\x01",
            "\0",
            "a",
            "S",
            "other",
            "\r",
            "\n",
            "π",
            "\x01Sa\x01",
            "\x01Sother\x01",
            "\x01S",
            "\x01a\x01",
            "\x01\x01",
            "字",
            "\t",
        ][r as usize % 16]
    };
    let mut counts = [0u32; 3];
    for i in 0..1_000_000 {
        let mut value = String::new();
        for _ in 0..draw() % 9 {
            value.push_str(choose(draw()));
        }
        let seal = match draw() % 5 {
            0 => "",
            1 => "π",
            2 => "\x01",
            _ => "S",
        };
        let answer = match draw() % 6 {
            0 => Err(AuthError::Locked),
            1 => Ok(None),
            2 => Err(AuthError::TokenHttp(429)),
            _ => Ok(Some(choose(draw()).to_owned())),
        };
        let h = vec![
            (choose(draw()).to_owned(), value.clone()),
            ("X".to_string(), "\x01Sa\x01".to_string()),
        ];
        let run = |k: bool| {
            let calls = std::cell::RefCell::new(vec![]);
            let grant = |n: &str| {
                calls.borrow_mut().push((1, n.to_owned()));
                n == "a"
            };
            let read = |n: &str| {
                calls.borrow_mut().push((2, n.to_owned()));
                answer.clone()
            };
            let r = if k {
                headers::fill(h.clone(), seal, grant, read)
            } else {
                exact_auth_door::fill(h.clone(), seal, grant, read)
            };
            (r, calls.into_inner())
        };
        assert_eq!(
            run(false),
            run(true),
            "header {i} {h:?} {seal:?} {answer:?}"
        );
        counts[0] += 1;
        let mut builder = PlanBuilder::new(0, 0);
        let ty = builder.primitive(TypeKind::String);
        let mut fields = vec![];
        for _ in 0..draw() % 8 {
            let names = if i % 2 == 0 {
                [
                    "subject",
                    "state",
                    "error",
                    "subject",
                    "error",
                    "state",
                    "error",
                    value.as_str(),
                ]
            } else {
                [
                    "code",
                    "message",
                    "ok",
                    "retryable",
                    "code",
                    "message",
                    "ok",
                    value.as_str(),
                ]
            };
            fields.push((names[draw() as usize % 8], ty));
        }
        let rec = builder.record("fixture", &fields);
        let plan = builder.plan();
        let state = [
            AccountState::SignedIn,
            AccountState::SignedOut,
            AccountState::Locked,
            AccountState::Unavailable,
        ][draw() as usize % 4];
        assert_eq!(
            account::state_name(state),
            exact_auth_door::state_name(state)
        );
        let s = AccountSnapshot {
            state,
            issuer: String::new(),
            account_key: String::new(),
            subject: value.clone(),
            error: choose(draw()).into(),
            generation: 1,
        };
        let o = AuthOutcome {
            ok: draw() % 2 == 0,
            code: "ok",
            message: value.clone(),
            retryable: draw() % 2 == 0,
        };
        assert_eq!(
            exact_auth_door::account_value(plan, rec, &s),
            account::account_value(plan, rec, &s),
            "account {i} {fields:?} {s:?}"
        );
        counts[1] += 1;
        assert_eq!(
            exact_auth_door::outcome_value(plan, rec, &o),
            account::outcome_value(plan, rec, &o),
            "outcome {i} {fields:?} {o:?}"
        );
        counts[2] += 1;
    }
    println!("{counts:?}");
}
