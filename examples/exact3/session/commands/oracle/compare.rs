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
    println!("{n} matched");
}
