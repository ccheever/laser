use laser_core::Json;
use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn laser(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_laser"))
        .args(args)
        .output()
        .unwrap()
}
fn lines(bytes: &[u8]) -> Vec<Json> {
    std::str::from_utf8(bytes)
        .unwrap()
        .lines()
        .map(|line| Json::parse(line).unwrap())
        .collect()
}
#[test]
fn version_help_and_usage_are_json_with_revision() {
    for (args, expected_kind, exit) in [
        (vec!["--version"], "version", 0),
        (vec!["--help"], "help", 0),
        (vec!["unknown"], "error", 2),
        (vec!["why", "E_NOT_A_CODE"], "error", 2),
    ] {
        let result = laser(&args);
        assert_eq!(result.status.code(), Some(exit));
        let records = lines(&result.stdout);
        assert_eq!(records.len(), 1);
        assert_eq!(
            records[0].get("kind").and_then(Json::as_str),
            Some(expected_kind)
        );
        assert!(
            records[0]
                .get("revision")
                .and_then(Json::as_str)
                .unwrap()
                .starts_with("sha256:")
        );
    }
    let result = laser(&["--version", "--human"]);
    assert_eq!(String::from_utf8(result.stdout).unwrap(), "laser 0.0.1\n");
}
#[test]
fn every_why_page_is_reachable_from_the_binary() {
    let mut failures = Vec::new();
    for (code, text) in laser_cli::why::PAGES {
        let result = laser(&["why", code]);
        let record = lines(&result.stdout);
        if !result.status.success()
            || record.len() != 1
            || record[0].get("text").and_then(Json::as_str) != Some(*text)
        {
            failures.push(*code);
        }
    }
    assert!(failures.is_empty(), "unreachable pages: {failures:?}");
}
#[test]
fn fixture_listing_reports_total_and_area_mode_expectation_counts() {
    let result = laser(&["--list-fixtures"]);
    assert!(result.status.success());
    let records = lines(&result.stdout);
    let record = &records[0];
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance");
    let fixtures = laser_cli::conformance::discover(&root).unwrap();
    assert_eq!(
        record.get("total").and_then(Json::as_i64),
        Some(fixtures.len() as i64)
    );
    let count = |field| {
        record
            .get(field)
            .unwrap()
            .as_object()
            .unwrap()
            .iter()
            .map(|(_, n)| n.as_i64().unwrap())
            .sum::<i64>()
    };
    assert_eq!(count("areas"), fixtures.len() as i64);
    assert_eq!(count("modes"), fixtures.len() as i64);
    assert_eq!(
        count("expectations"),
        fixtures.iter().map(|f| f.expect.len() as i64).sum::<i64>()
    );
}
#[test]
fn session_stub_responds_to_every_request_and_preserves_ids() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_laser"))
        .args(["pilot", "--session"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(
            b"{\"id\":1,\"op\":\"load\",\"files\":[]}\nnot-json\n{\"id\":2,\"op\":\"retention\"}\n",
        )
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert_eq!(result.status.code(), Some(2));
    let records = lines(&result.stdout);
    assert_eq!(records.len(), 3);
    assert_eq!(records[0].get("id").and_then(Json::as_i64), Some(1));
    assert_eq!(records[2].get("id").and_then(Json::as_i64), Some(2));
    assert_eq!(
        records[2].get("status").and_then(Json::as_str),
        Some("not_implemented")
    );
}
#[test]
fn all_runtime_goldens_are_json_objects_and_counterexamples_have_headers() {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    for root in [
        base.join("tests/conformance"),
        base.join("examples/subscription/negative"),
    ] {
        let fixtures = laser_cli::conformance::discover(&root).unwrap();
        for fixture in fixtures {
            if fixture.mode == "check" {
                continue;
            }
            let expected = std::fs::read(fixture.path.with_extension("expected.jsonl")).unwrap();
            let records = lines(&expected);
            assert!(!records.is_empty(), "{}", fixture.path.display());
            assert!(records.iter().all(|r| r.as_object().is_some()));
        }
    }
}
