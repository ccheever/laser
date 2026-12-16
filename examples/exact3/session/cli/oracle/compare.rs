use exact_diag::{ids, Applicability, Diagnostic, Fix};
use exact_session::api;
include!("private/close.rs");
mod k {
    include!("private/bindings.rs");
}
mod linked {
    include!("private/adapter.rs");
}

use exact_engine_api::{ArmedDeadline, Cause, ClockFiring, Deadline, Event, Turn, Verdict};
include!("private/turns.rs");
mod clock {
    include!("private/clock_adapter.rs");
}

fn main() {
    let mut n = 0;
    for line in include_str!("private/vectors.jsonl").lines() {
        let (left, stock): (api::Ended, Vec<Diagnostic>) = serde_json::from_str(line).unwrap();
        assert_eq!(linked::not_saved(&left), stock);
        let messages = edits_not_saved(&left)
            .into_iter()
            .map(|d| d.message)
            .collect::<Vec<_>>();
        assert_eq!(linked::summary(&left), messages.join("\n"));
        n += 1;
    }
    for line in include_str!("private/clock.jsonl").lines() {
        let (kind, data, expected): (String, serde_json::Value, serde_json::Value) =
            serde_json::from_str(line).unwrap();
        if kind == "clock" {
            let word = data.as_str().unwrap_or_default();
            assert_eq!(
                k::ses_cli_clock(word.as_bytes()).unwrap(),
                expected.as_i64().unwrap()
            );
        } else {
            assert_eq!(kind, "time");
            let input: Vec<(u8, bool, u64)> = serde_json::from_value(data).unwrap();
            let trace = turns(
                &input
                    .into_iter()
                    .map(|(code, ok, bits)| (code, ok, f64::from_bits(bits)))
                    .collect::<Vec<_>>(),
            );
            assert_eq!(
                clock::clock_time(&trace).to_bits(),
                expected.as_u64().unwrap()
            );
        }
        n += 1;
    }
    for line in include_str!("private/settlement.jsonl").lines() {
        check_settlement(line);
        n += 1;
    }
    for line in include_str!("private/refusal.jsonl").lines() {
        let ((kind, number, detail, host), stock): (
            (u32, u64, String, Option<String>),
            Diagnostic,
        ) = serde_json::from_str(line).unwrap();
        assert_eq!(
            linked::refused(kind, number, &detail, host.as_deref()),
            stock
        );
        n += 1;
    }
    n += traces::check();
    n += steps::check();
    println!("{n} matched");
}

mod result {
    include!("private/settlement_adapter.rs");
}

fn check_settlement(line: &str) {
    use exact_engine_api::{CapabilityInfo, Kind, Work};
    use serde_json::Value;
    let row: Vec<Value> = serde_json::from_str(line).unwrap();
    match row[0].as_str().unwrap() {
        "work" => {
            let (ticket, target, method, url, forced, body) =
                serde_json::from_value(row[1].clone()).unwrap();
            let item = Work {
                capability: CapabilityInfo {
                    ticket,
                    session: 1,
                    generation: 2,
                    owner: 3,
                    kind: Kind::OneShot,
                },
                target,
                method,
                url,
                forced,
                body,
                headers: vec![],
                cacheable: false,
            };
            assert_eq!(result::released(&item), row[2]);
        }
        "settled" => {
            let (checkpoint, url, work, cancelled, code, cause): (
                String,
                String,
                Vec<Value>,
                Vec<u64>,
                usize,
                Option<String>,
            ) = serde_json::from_value(row[1].clone()).unwrap();
            let (value, text) = result::settled_at(
                &checkpoint,
                &url,
                &work,
                &cancelled,
                Verdict::ALL.get(code).copied(),
                cause.as_deref(),
            );
            assert_eq!(value, row[2]);
            assert_eq!(text, row[3].as_str().unwrap());
        }
        _ => panic!("bad capture"),
    }
}

mod engine {
    use super::{linked, result};
    include!("private/engine_adapter.rs");
}
mod traces {
    include!("private/trace.rs");
}
mod host {
    use super::{linked, result};
    include!("private/step_adapter.rs");
}
mod steps {
    include!("private/step_trace.rs");
}
