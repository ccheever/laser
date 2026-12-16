// The original types and the adapter share only the caller's data format.
// Compare actual serializer bytes and the complete deserializer errors.
use super::bridge;
use exact_pkg_background as rust;

fn roundtrip<T: serde::de::DeserializeOwned + serde::Serialize>(
    s: &str,
) -> Result<Vec<u8>, String> {
    serde_json::from_str::<T>(s)
        .and_then(|v| serde_json::to_vec(&v))
        .map_err(|e| e.to_string())
}
macro_rules! compare_type {
    ($input:expr, $($ty:ident)::+) => {{
        let input = &$input;
        assert_eq!(roundtrip::<rust::$($ty)::+>(input),roundtrip::<bridge::$($ty)::+>(input),"{input}");
    }};
}

pub fn compare(ch: char, seed: u64, ms: u64) -> u64 {
    let mut count = 0;
    let text = serde_json::to_string(&ch).unwrap();
    let a = seed & 1 != 0;
    let b = seed & 2 != 0;
    let c = seed & 4 != 0;
    let flags = format!("[{a},{b},{c}]");
    let task = match (seed >> 4) & 7 {
        0 => format!(r#"{{"unmetered":{a},"charging":{b},"discretionary":{c},"ignored":{text}}}"#),
        1 => format!(r#"{{"discretionary":{c},"charging":{a},"charging":{text}}}"#),
        2 => format!(r#"{{"charging":{a},{text}:true}}"#),
        3 => format!("[{a},{b}]"),
        4 => format!("[{text},{b},{c}]"),
        5 => format!("[{a},{b},{c},0]"),
        6 => format!(r#"{{"charging":{a},"discretionary":{c},"unm\u0065tered":{b}}}"#),
        _ => flags.clone(),
    };
    compare_type!(task, TaskConstraints);
    count += 1;
    let registration = format!("[{text},{ms},{flags}]");
    let input = match (seed >> 8) & 7 {
        0 => format!(r#"{{"min_interval_ms":{seed},"constraints":{task},"task_id":{text}}}"#),
        1 => format!(r#"{{"task_id":{text},"task_id":1}}"#),
        2 => format!("[{text},{seed},{task}]"),
        3 => format!("[{text},-1,{}]", flags),
        4 => format!(r#"{{"task_id":{text},"extra":[{{"x":[]}}]}}"#),
        5 => format!("[{text},{ms}]"),
        _ => registration.clone(),
    };
    compare_type!(input, SyncRegistration);
    count += 1;
    let budget = match (seed >> 12) & 7 {
        0 => format!(r#"{{"max_items":{seed},"max_duration_ms":{ms}}}"#),
        1 => format!(r#"{{"max_duration_ms":{seed},"max_duration_ms":{ms}}}"#),
        2 => format!("[{seed},18446744073709551616]"),
        3 => format!("[{seed}]"),
        4 => format!(r#"{{"max_items":{seed}}}"#),
        _ => format!("[{ms},{seed}]"),
    };
    compare_type!(budget, native::HeadlessWakeBudget);
    count += 1;
    let account = match (seed >> 16) & 7 {
        0 => format!(r#"{{"registration":{registration},"x":1,"account_id":{text}}}"#),
        1 => format!(r#"{{"account_id":{text},"account_id":false}}"#),
        2 => format!("[{text},{input}]"),
        3 => format!("[{text}]"),
        4 => format!(r#"{{"account_id":{text}}}"#),
        _ => format!("[{text},{registration}]"),
    };
    compare_type!(account, native::AccountSchedule);
    count += 1;
    let outcome = match (seed >> 20) & 15 {
        0 => format!(r#"{{{text}:{{}}}}"#),
        1 => format!(r#"{{"Unknown":{{"reason":{text}}}}}"#),
        2 => format!(r#"{{"Drained":{{"drained_count":{seed},"drained_count":0}}}}"#),
        3 => r#"{"Drained":[]}"#.into(),
        4 => format!(r#"{{"Unknown":[{text},{ms}]}}"#),
        5 => format!(r#"{{"BudgetExhausted":[{seed}]}}"#),
        6 => format!(r#"{{"BudgetExhausted":{{"remaining_items":{seed}}}}}"#),
        7 => format!(r#"{{"Drained":[{seed}]}}"#),
        8 => format!(r#"{{"Unknown":[{text},{ms},{seed}]}}"#),
        9 => format!(r#"{{"BudgetExhausted":[{seed},{ms}]}}"#),
        10 | 11 => format!(
            r#"{{"Unknown":{{"drained_before_stop":{ms},"interrupted_items":{seed},"reason":{text}}}}}"#
        ),
        12 | 13 => format!(r#"{{"Drained":{{"drained_count":{seed}}}}}"#),
        _ => format!(r#"{{"BudgetExhausted":{{"remaining_items":{seed},"drained_count":{ms}}}}}"#),
    };
    compare_type!(outcome, native::WakeOutcome);
    count += 1;
    count
}

pub fn identifiers() {
    use serde::de::value::{BorrowedBytesDeserializer, Error, MapDeserializer};
    use serde::Deserialize;
    macro_rules! flags {
        ($pairs:expr) => {{
            let read = || MapDeserializer::<_, Error>::new($pairs.into_iter());
            assert_eq!(
                rust::TaskConstraints::deserialize(read())
                    .map(|v| serde_json::to_vec(&v).unwrap())
                    .map_err(|e| e.to_string()),
                bridge::TaskConstraints::deserialize(read())
                    .map(|v| serde_json::to_vec(&v).unwrap())
                    .map_err(|e| e.to_string())
            );
        }};
    }
    for i in [0_u64, 1, 2, 3, 1 << 32, u64::MAX] {
        flags!([(i, true), (2, false), (1, true), (0, false)]);
    }
    for tag in 0..=255u8 {
        let bytes = |b| BorrowedBytesDeserializer::<Error>::new(b);
        let unknown = [tag];
        flags!([
            (bytes(&unknown), true),
            (bytes(b"charging"), true),
            (bytes(b"unmetered"), false),
            (bytes(b"discretionary"), false)
        ]);
    }
    for size in [0, 1, 127, 128, 129, 4096] {
        let nested = format!("{}0{}", "[".repeat(size), "]".repeat(size));
        compare_type!(format!("{{\"ignored\":{nested},\"charging\":false,\"discretionary\":false,\"unmetered\":true}}"), TaskConstraints);
        compare_type!(
            format!(
                r#"["{}",18446744073709551615,[true,false,true]]"#,
                "z".repeat(size)
            ),
            SyncRegistration
        );
    }
}
