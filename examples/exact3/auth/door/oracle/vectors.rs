use exact_auth_door::{account_value, outcome_value, state_name};
use exact_auth_oauth::{AccountSnapshot, AccountState::*, AuthOutcome};
use exact_plan::{builder::PlanBuilder, TypeKind};
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|x| format!("{x:02x}")).collect()
}
mod decisions;
#[allow(dead_code)]
#[path = "../src/shared.rs"]
mod original_store;
mod store;
#[path = "../tests/support/mod.rs"]
mod support;
mod workflow;
fn main() {
    store::cases();
    store::refused_directories();
    workflow::cases();
    decisions::cases();
    headers();
    let mut seed = 0x975ab31u32;
    let names = [
        "state",
        "subject",
        "error",
        "ok",
        "code",
        "message",
        "retryable",
        "other",
        "a\0b",
        "É",
        "",
    ];
    for (i, state) in [SignedOut, SignedIn, Locked, Unavailable]
        .into_iter()
        .enumerate()
    {
        println!("state\t{i}\t{}", state_name(state));
        let snapshot = AccountSnapshot {
            state,
            subject: "alice".into(),
            issuer: "".into(),
            account_key: "".into(),
            generation: 1,
            error: "é".into(),
        };
        let outcome = AuthOutcome {
            ok: i & 1 != 0,
            retryable: i & 2 != 0,
            code: "token_transport",
            message: "fixture".into(),
        };
        for n in 0..14 {
            let mut builder = PlanBuilder::new(0, 0);
            let string = builder.primitive(TypeKind::String);
            let fields = match n {
                0 => vec!["state", "subject", "error"],
                1 => vec!["ok", "code", "message", "retryable"],
                2 => vec![],
                3 => vec!["error", "subject", "subject", "state"],
                4 => vec!["retryable", "message", "code", "ok"],
                _ => (0..n % 6 + 1)
                    .map(|_| {
                        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        names[seed as usize % names.len()]
                    })
                    .collect(),
            };
            let ty = builder.record(
                "fixture",
                &fields
                    .iter()
                    .map(|&name| (name, string))
                    .collect::<Vec<_>>(),
            );
            let mut input = vec![];
            for field in fields {
                input.extend_from_slice(
                    &u32::try_from(field.len())
                        .expect("field length")
                        .to_le_bytes(),
                );
                input.extend_from_slice(field.as_bytes());
            }
            for which in [false, true] {
                let result = if which {
                    outcome_value(builder.plan(), ty, &outcome)
                } else {
                    account_value(builder.plan(), ty, &snapshot)
                };
                let (a, b, ok, retryable) = if which {
                    (
                        outcome.code,
                        outcome.message.as_str(),
                        outcome.ok,
                        outcome.retryable,
                    )
                } else {
                    (
                        snapshot.subject.as_str(),
                        snapshot.error.as_str(),
                        false,
                        false,
                    )
                };
                let (status, bytes) = match result {
                    Ok(v) => (1, v.to_bytes()),
                    Err(e) => (-1, e.into_bytes()),
                };
                println!(
                    "record\t{}\t{which}\t{i}\t{}\t{}\t{ok}\t{retryable}\t{}\t{}",
                    hex(&input),
                    hex(a.as_bytes()),
                    hex(b.as_bytes()),
                    status * i32::try_from(bytes.len()).expect("vector length"),
                    hex(&bytes)
                );
            }
        }
    }
}

fn headers() {
    use exact_auth_door::fill;
    use exact_auth_oauth::AuthError;
    use std::cell::RefCell;
    let seal = "0123456789abcdef0123456789abcdef";
    let handle = format!("\x01{seal}auth.access_token\x01");
    let bad = format!("\x01{seal}other\x01");
    let wrong = format!("\x01{}auth.access_token\x01", "f".repeat(32));
    let mut cases = vec![
        ("Accept", "application/json".to_string(), seal, 1, ""),
        (
            "Authorization",
            format!("Bearer {handle}"),
            seal,
            1,
            "token-of-auth.access_token",
        ),
        ("Authorization", bad.clone(), seal, 1, "v"),
        ("Authorization", wrong, seal, 1, "v"),
        ("Authorization", handle.clone(), "", 1, "v"),
        ("Authorization", handle.clone(), seal, 0, ""),
        ("Authorization", handle.clone(), seal, 2, ""),
        ("X", format!("π{handle}{handle}終"), seal, 1, "a"),
        ("X", format!("{handle}{bad}"), seal, 1, "a"),
        ("X", format!("\x01{seal}\x01"), seal, 1, ""),
        ("X", format!("\x01{seal}x"), seal, 1, ""),
        ("X", format!("\x01{seal}"), seal, 1, ""),
        ("X", "\x01".into(), seal, 1, ""),
        ("X", String::new(), seal, 1, ""),
    ];
    // The first refusal must stop scanning. Neither a later malformed
    // handle nor an earlier successful read may change its diagnostic.
    for reply in [0, 1, 2] {
        cases.push(("Order", format!("{bad}{handle}"), seal, reply, "\r"));
        cases.push(("Order", format!("{handle}{bad}"), seal, reply, "\r"));
        cases.push(("Order", format!("{handle}\x01"), seal, reply, "\n"));
        cases.push(("Order", format!("\x01oops{handle}"), seal, reply, "ok"));
    }
    cases.push(("Order", format!("{handle}{bad}"), seal, 1, "ok"));
    cases.push(("Order", format!("{handle}\x01"), seal, 1, "ok"));
    for s in ["", "a\nb", "\r", "\0", "\x01", "a\tb", "世界"] {
        cases.push(("Authorization", handle.clone(), seal, 1, s));
    }
    for (header, value, seal, reply, answer) in cases {
        let calls = RefCell::new(Vec::new());
        let result = fill(
            vec![(header.into(), value.clone())],
            seal,
            |name| {
                calls
                    .borrow_mut()
                    .push(format!("1{}", hex(name.as_bytes())));
                name == "auth.access_token"
            },
            |name| {
                calls
                    .borrow_mut()
                    .push(format!("2{}", hex(name.as_bytes())));
                match reply {
                    0 => Ok(None),
                    1 => Ok(Some(answer.into())),
                    _ => Err(AuthError::Locked),
                }
            },
        );
        let (status, bytes) = match result {
            Ok(h) => (3, h[0].1.clone()),
            Err(e) => (5, e),
        };
        let text = if reply == 2 {
            AuthError::Locked.to_string()
        } else {
            answer.to_string()
        };
        println!(
            "header\t{}\t{}\t{}\t{reply}\t{}\t{}\t{status}\t{}",
            hex(header.as_bytes()),
            hex(value.as_bytes()),
            hex(seal.as_bytes()),
            hex(text.as_bytes()),
            calls.into_inner().join(","),
            if bytes.is_empty() {
                "-".into()
            } else {
                hex(bytes.as_bytes())
            }
        );
    }
}
