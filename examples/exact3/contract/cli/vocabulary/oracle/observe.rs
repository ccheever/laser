// Supplemental differential observer. The normal test run calls only
// the adapter. Each isolated test lends its own trace path to this run.
use super::*;
use std::io::Write;

pub(super) fn run(
    path: Option<&Path>,
    source: Option<&str>,
    warned: bool,
    mapped: bool,
    original: impl FnOnce() -> Warned,
) -> Warned {
    let Some(log) = std::env::var_os("VOCAB_TURN_LOG") else {
        return vocabulary_driver::drive(path, source, warned, mapped, None);
    };
    let mut out = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(log)
        .unwrap();
    writeln!(out, "begin").unwrap();
    let expected = original();
    let fault = std::env::var("VOCAB_TURN_FAULT").unwrap_or_default();
    let mut stages = Vec::new();
    if matches!(fault.as_str(), "mark" | "discard") {
        let observed = vocabulary_driver::drive(path, source, warned, mapped, Some(&mut stages));
        assert_eq!(stages.last().unwrap()[0], 0);
        let observed = if fault == "discard" {
            expected
        } else {
            observed
        };
        assert!(
            matches!(observed.0, Err(rows) if rows.is_empty()),
            "discarded K publication"
        );
        panic!("observed marked K publication");
    }
    let reference = Some(expected);
    let (expected, got) = match fault.as_str() {
        "stock" => (None, reference.unwrap()),
        "skip" => (reference, (Err(Vec::new()), Vec::new())),
        _ => (
            reference,
            vocabulary_driver::drive(path, source, warned, mapped, Some(&mut stages)),
        ),
    };
    assert!(!stages.is_empty(), "missing K compile turn");
    let expected = expected.unwrap();
    match (&expected.0, &got.0) {
        (Ok((a, am)), Ok((b, bm))) => {
            let bytes = a.encode();
            assert!(bytes == b.encode(), "plan bytes differ");
            assert_eq!(
                am.as_ref().map(|m| m.json(&bytes)),
                bm.as_ref().map(|m| m.json(&bytes))
            );
        }
        (Err(a), Err(b)) => assert_eq!(a, b, "diagnostic mismatch"),
        _ => panic!("compile outcome mismatch"),
    }
    assert_eq!(expected.1, got.1, "warning mismatch");
    writeln!(out, "{:?}", stages).unwrap();
    got
}
