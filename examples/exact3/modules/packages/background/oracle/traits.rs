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
