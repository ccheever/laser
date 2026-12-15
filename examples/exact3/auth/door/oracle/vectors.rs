use exact_auth_door::{account_value, outcome_value, state_name};
use exact_auth_oauth::{AccountSnapshot, AccountState::*, AuthOutcome};
use exact_plan::{builder::PlanBuilder, TypeKind};
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|x| format!("{x:02x}")).collect()
}
fn main() {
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
                input.extend_from_slice(&(field.len() as u32).to_le_bytes());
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
                    status * bytes.len() as i32,
                    hex(&bytes)
                );
            }
        }
    }
}
