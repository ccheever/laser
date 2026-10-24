use laser_cli::conformance;
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

#[test]
fn conformance_corpus() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance");
    let report = conformance::run_directory(Path::new(env!("CARGO_BIN_EXE_laser")), &root).unwrap();
    eprintln!(
        "conformance: {} passed, {} unverified, {} failed",
        report.passed,
        report.unverified,
        report.failures.len()
    );
    eprintln!(
        "unverified mismatches ({}):\n{}",
        report.unverified_mismatches.len(),
        report.unverified_mismatches.join("\n\n")
    );
    assert!(
        report.failures.is_empty(),
        "{}",
        report.failures.join("\n\n")
    );
}

#[test]
fn indexed_field_move_is_rejected_in_pilot_and_both_native_targets() {
    let input = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/evaluation/assignment_moved_leaf.lsr");
    for target in [
        vec![],
        vec!["--target", "native", "--emitter", "c"],
        vec!["--target", "native", "--emitter", "rust"],
    ] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_laser"))
            .arg("test")
            .arg(&input)
            .args(&target)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{target:?}");
        let text = String::from_utf8(output.stdout).unwrap();
        let records: Vec<_> = text
            .lines()
            .map(|line| laser_core::Json::parse(line).unwrap())
            .collect();
        let codes: Vec<_> = records
            .iter()
            .filter(|r| r.get("kind").and_then(laser_core::Json::as_str) == Some("diagnostic"))
            .map(|r| r.get("code").and_then(laser_core::Json::as_str).unwrap())
            .collect();
        assert_eq!(codes, ["E_MOVE_OUT_OF_PLACE"], "{target:?}: {text}");
        assert!(
            !records
                .iter()
                .any(|r| r.get("kind").and_then(laser_core::Json::as_str) == Some("trap")),
            "{target:?}: {text}"
        );
        let summary = records.last().unwrap();
        for (field, expected) in [("passed", 0), ("errors", 1)] {
            assert_eq!(
                summary.get(field).and_then(laser_core::Json::as_i64),
                Some(expected),
                "{target:?}: {text}"
            );
        }
    }
}

#[test]
fn impure_clauses_and_condition_moves_are_refused_before_every_executor() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance/specification");
    for fixture in [
        "clause_assignment",
        "clause_decreases_assignment",
        "clause_decreases_move",
        "clause_decreases_own",
        "clause_effectful_call",
        "clause_indirect_call",
        "clause_ghost_read",
        "clause_inout_argument",
        "clause_inout_receiver",
        "clause_move_block",
        "clause_own_argument",
        "clause_own_receiver",
        "condition_move",
        "condition_continue_move",
        "condition_operand_move",
        "requires_owner_direct",
        "ensures_owner_direct",
        "decreases_owner_direct",
        "decreases_owner_indirect",
        "decreases_owner_callback",
        "decreases_callback_unknown",
        "invariant_owner_direct",
        "invariant_owner_indirect",
        "ghost_owner_direct",
        "ghost_owner_indirect",
    ] {
        for target in [
            vec![],
            vec!["--target", "native", "--emitter", "c"],
            vec!["--target", "native", "--emitter", "rust"],
        ] {
            let output = std::process::Command::new(env!("CARGO_BIN_EXE_laser"))
                .arg("test")
                .arg(root.join(format!("{fixture}.lsr")))
                .args(&target)
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(1), "{fixture} {target:?}");
            let text = String::from_utf8(output.stdout).unwrap();
            let records = text
                .lines()
                .map(|s| laser_core::Json::parse(s).unwrap())
                .collect::<Vec<_>>();
            let expected = if fixture.starts_with("condition_") {
                "E_USE_AFTER_MOVE"
            } else if fixture.contains("_owner_") {
                "E_SPEC_RECURSION"
            } else {
                "E_UNSUPPORTED"
            };
            let diagnostics = records
                .iter()
                .filter(|r| {
                    r.get("kind").and_then(laser_core::Json::as_str) == Some("diagnostic")
                        && r.get("severity").and_then(laser_core::Json::as_str) == Some("error")
                })
                .collect::<Vec<_>>();
            assert!(!diagnostics.is_empty(), "{fixture} {target:?}: {text}");
            assert!(
                diagnostics
                    .iter()
                    .all(|r| r.get("code").and_then(laser_core::Json::as_str) == Some(expected)),
                "{fixture} {target:?}: {text}"
            );
            assert!(
                !records
                    .iter()
                    .any(|r| r.get("kind").and_then(laser_core::Json::as_str) == Some("trap")),
                "{fixture} {target:?}: {text}"
            );
        }
    }
}

#[test]
fn reviewer_c_clause_invocations_have_explicit_pilot_c_and_rust_verdicts() {
    use laser_core::Json;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance/specification");
    for (fixture, pilot, native, count) in [
        (
            "reviewer_c1_invariant_unknown",
            "E_UNSUPPORTED",
            "E_UNSUPPORTED",
            1,
        ),
        (
            "reviewer_c1_decreases_unknown",
            "E_UNSUPPORTED",
            "E_UNSUPPORTED",
            1,
        ),
        (
            "reviewer_c1_guarded_unknown",
            "E_UNSUPPORTED",
            "E_UNSUPPORTED",
            1,
        ),
        ("reviewer_c1_function_value", "passed", "passed", 0),
        (
            "reviewer_c1_function_value_owner",
            "E_SPEC_RECURSION",
            "E_SPEC_RECURSION",
            1,
        ),
        ("reviewer_c2_callsite_measure", "passed", "E_UNSUPPORTED", 0),
        ("reviewer_c3_known_measure", "passed", "E_UNSUPPORTED", 0),
        (
            "reviewer_c4_decreases_cycle",
            "E_SPEC_RECURSION",
            "E_SPEC_RECURSION",
            2,
        ),
        (
            "reviewer_c4_clause_ghost_cycle",
            "E_SPEC_RECURSION",
            "E_SPEC_RECURSION",
            2,
        ),
    ] {
        for (target, expected) in [
            (vec![], pilot),
            (vec!["--ghost"], pilot),
            (vec!["--target", "native", "--emitter", "c"], native),
            (vec!["--target", "native", "--emitter", "rust"], native),
        ] {
            let output = std::process::Command::new(env!("CARGO_BIN_EXE_laser"))
                .arg("test")
                .arg(root.join(format!("{fixture}.lsr")))
                .args(&target)
                .output()
                .unwrap();
            let text = String::from_utf8(output.stdout).unwrap();
            let label = format!("{fixture} {target:?}: {text}");
            assert_eq!(
                output.status.code(),
                Some(i32::from(expected != "passed")),
                "{label}"
            );
            let records = text
                .lines()
                .map(|line| Json::parse(line).unwrap())
                .collect::<Vec<_>>();
            let diagnostics = records
                .iter()
                .filter(|r| {
                    r.get("kind").and_then(Json::as_str) == Some("diagnostic")
                        && r.get("severity").and_then(Json::as_str) == Some("error")
                })
                .collect::<Vec<_>>();
            if expected == "passed" {
                assert!(diagnostics.is_empty(), "{label}");
                let tests = records
                    .iter()
                    .filter(|r| r.get("kind").and_then(Json::as_str) == Some("test"))
                    .collect::<Vec<_>>();
                assert!(!tests.is_empty(), "{label}");
                assert!(
                    tests
                        .iter()
                        .all(|r| r.get("status").and_then(Json::as_str) == Some("passed")),
                    "{label}"
                );
            } else {
                assert_eq!(
                    diagnostics.len(),
                    if count == 0 { 1 } else { count },
                    "{label}"
                );
                assert!(
                    diagnostics
                        .iter()
                        .all(|r| r.get("code").and_then(Json::as_str) == Some(expected)),
                    "{label}"
                );
                if count == 0 {
                    assert!(text.contains("function decreases clause"), "{label}");
                }
            }
            assert!(
                !records
                    .iter()
                    .any(|r| r.get("kind").and_then(Json::as_str) == Some("trap")),
                "{label}"
            );
        }
    }
}

#[test]
fn native_ghost_execution_is_explicitly_unsupported() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance/specification");
    for fixture in ["ghost_property_slots", "property_isolation"] {
        for emitter in ["c", "rust"] {
            let output = std::process::Command::new(env!("CARGO_BIN_EXE_laser"))
                .arg("test")
                .arg(root.join(format!("{fixture}.lsr")))
                .args(["--ghost", "--target", "native", "--emitter", emitter])
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(1));
            let text = String::from_utf8(output.stdout).unwrap();
            assert!(text.contains("\"code\":\"E_UNSUPPORTED\""), "{text}");
            assert!(!text.contains("\"kind\":\"build\""), "{text}");
        }
    }
}

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "laser-cli-runner-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("{e}"),
            }
        }
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn runner_collects_failures_and_counts_unverified() {
    let dir = Temp::new();
    for (name, status) in [
        ("passing", ""),
        ("failing", ""),
        ("pending", "//! status: unverified\n"),
    ] {
        std::fs::write(dir.0.join(format!("{name}.lsr")), format!("//! mode: check\n//! expect: ok\n//! note: synthetic runner test\n{status}fn main() {{}}\n")).unwrap();
    }
    let mut calls = Vec::new();
    let report = conformance::run_directory_with(&dir.0, |fixture| {
        calls.push(fixture.name.clone());
        Ok(if fixture.name == "passing" {
            (
                0,
                "{\"kind\":\"summary\",\"command\":\"check\",\"errors\":0}\n".into(),
                Vec::new(),
            )
        } else {
            (
                1,
                "{\"kind\":\"summary\",\"command\":\"check\",\"errors\":1}\n".into(),
                Vec::new(),
            )
        })
    })
    .unwrap();
    assert_eq!(report.passed, 1);
    assert_eq!(report.unverified, 1);
    assert_eq!(report.failures.len(), 1);
    assert!(report.failures[0].contains("failing.lsr"));
    assert_eq!(report.unverified_mismatches.len(), 1);
    assert!(report.unverified_mismatches[0].contains("pending.lsr"));
    assert_eq!(calls, ["failing", "passing", "pending"]);
}

#[cfg(unix)]
#[test]
fn process_runner_executes_all_synthetic_fixtures() {
    use std::os::unix::fs::PermissionsExt;
    let dir = Temp::new();
    for name in ["passing", "failing_a", "failing_b"] {
        std::fs::write(
            dir.0.join(format!("{name}.lsr")),
            "//! mode: check\n//! expect: ok\n//! note: synthetic process fixture\nfn main() {}\n",
        )
        .unwrap();
    }
    let binary = dir.0.join("fake-laser");
    std::fs::write(&binary, "#!/bin/sh\ncase \"$2\" in\n  *passing.lsr) echo '{\"kind\":\"summary\",\"command\":\"check\",\"errors\":0}'; exit 0 ;;\n  *) echo '{\"kind\":\"summary\",\"command\":\"check\",\"errors\":1}'; exit 1 ;;\nesac\n").unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o700)).unwrap();
    let report = conformance::run_directory(&binary, &dir.0).unwrap();
    assert_eq!(report.passed, 1);
    assert_eq!(report.failures.len(), 2);
    assert!(report.failures[0].contains("failing_a"));
    assert!(report.failures[1].contains("failing_b"));
}

#[test]
fn independent_post_state_oracle_rejects_noop_mutator() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let path = root.join("tests/conformance/determinism/mutator_real.lsr");
    let fixture =
        conformance::parse_fixture(path.clone(), &root, &std::fs::read_to_string(path).unwrap())
            .unwrap();
    let noop = std::fs::read_to_string(
        root.join("examples/subscription/negative/noop_mutator.expected.jsonl"),
    )
    .unwrap();
    let error = conformance::compare(&fixture, 0, &noop).unwrap_err();
    assert!(error.contains("records differ"));
    assert!(error.contains("args"));
}

#[test]
fn package_revision_is_sorted_and_changes_with_source_text() {
    let dir = Temp::new();
    let a = dir.0.join("a.lsr");
    let b = dir.0.join("b.lsr");
    std::fs::write(&a, "fn a() {}\n").unwrap();
    std::fs::write(&b, "fn b() {}\n").unwrap();
    let check = |paths: &[&Path]| {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_laser"))
            .arg("check")
            .args(paths)
            .output()
            .unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        let record = laser_core::Json::parse(text.lines().last().unwrap()).unwrap();
        record
            .get("revision")
            .and_then(laser_core::Json::as_str)
            .unwrap()
            .to_string()
    };
    let original = check(&[&a, &b]);
    assert_eq!(original, check(&[&b, &a]));
    assert_eq!(original, check(&[&dir.0]));
    std::fs::write(&a, "fn a() { 1 }\n").unwrap();
    assert_ne!(original, check(&[&a, &b]));
}

#[test]
fn unverified_golden_header_disagreement_fails_without_skipping_execution() {
    let dir = Temp::new();
    std::fs::write(dir.0.join("pending.lsr"), "//! mode: run\n//! expect: ok\n//! note: synthetic golden consistency check\n//! status: unverified\nfn main(caps: Caps) {}\n").unwrap();
    std::fs::write(
        dir.0.join("pending.expected.jsonl"),
        "{\"kind\":\"run\",\"status\":\"trap\"}\n",
    )
    .unwrap();
    let mut calls = 0;
    let report = conformance::run_directory_with(&dir.0, |_| {
        calls += 1;
        Ok((
            0,
            "{\"kind\":\"run\",\"status\":\"ok\"}\n".into(),
            Vec::new(),
        ))
    })
    .unwrap();
    assert_eq!(calls, 1);
    assert_eq!(report.unverified, 1);
    assert_eq!(report.failures.len(), 1);
    assert!(report.failures[0].contains("golden disagrees with expect header"));
    assert_eq!(report.unverified_mismatches.len(), 1);
}

#[test]
fn branch_closure_fixture_requires_the_capture_diagnostic() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance");
    let path = root.join("views/unsupported_analysis.lsr");
    let fixture =
        conformance::parse_fixture(path.clone(), &root, &std::fs::read_to_string(path).unwrap())
            .unwrap();
    assert!(fixture.expect.contains(&conformance::Expectation::Error(
        "E_CLOSURE_CAPTURES_VIEW".into(),
        None
    )));
    let unsupported_only =
        "{\"kind\":\"diagnostic\",\"severity\":\"error\",\"code\":\"E_UNSUPPORTED\"}\n";
    assert!(
        conformance::compare(&fixture, 1, unsupported_only)
            .unwrap_err()
            .contains("missing error E_CLOSURE_CAPTURES_VIEW")
    );
}

#[test]
fn subscription_negative_corpus() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/subscription/negative");
    let report = conformance::run_directory(Path::new(env!("CARGO_BIN_EXE_laser")), &root).unwrap();
    eprintln!(
        "subscription negatives: {} passed, {} unverified, {} failed\nunverified mismatches ({}):\n{}",
        report.passed,
        report.unverified,
        report.failures.len(),
        report.unverified_mismatches.len(),
        report.unverified_mismatches.join("\n\n")
    );
    assert!(
        report.failures.is_empty(),
        "{}",
        report.failures.join("\n\n")
    );
}

#[test]
fn runner_checks_inline_and_file_stdout_separately_from_records() {
    let dir = Temp::new();
    for (name, header) in [
        ("inline", "\"λ\\npartial\""),
        ("file", "output.txt"),
        ("empty", "\"\""),
    ] {
        std::fs::write(dir.0.join(format!("{name}.lsr")), format!("//! mode: run\n//! expect: ok\n//! stdout: {header}\n//! note: separate streams\nfn main(caps: Caps) {{}}\n")).unwrap();
        std::fs::write(
            dir.0.join(format!("{name}.expected.jsonl")),
            "{\"kind\":\"run\",\"status\":\"ok\"}\n",
        )
        .unwrap();
    }
    std::fs::write(dir.0.join("output.txt"), "λ\npartial").unwrap();
    let execute = |fixture: &conformance::Fixture| {
        Ok((
            0,
            "{\"kind\":\"run\",\"status\":\"ok\"}\n".into(),
            if fixture.name == "empty" {
                Vec::new()
            } else {
                "λ\npartial".as_bytes().to_vec()
            },
        ))
    };
    let report = conformance::run_directory_with(&dir.0, execute).unwrap();
    assert_eq!(report.passed, 3);
    assert!(report.failures.is_empty(), "{:?}", report.failures);
    let report = conformance::run_directory_with(&dir.0, |_| {
        Ok((
            0,
            "{\"kind\":\"run\",\"status\":\"ok\"}\n".into(),
            "λ\npartial\n".as_bytes().to_vec(),
        ))
    })
    .unwrap();
    assert_eq!(report.failures.len(), 3);
    assert!(
        report
            .failures
            .iter()
            .all(|e| e.contains("application stdout differs"))
    );
}

#[test]
fn determinism_replays_application_bytes_as_well_as_records() {
    let dir = Temp::new();
    std::fs::create_dir(dir.0.join("determinism")).unwrap();
    std::fs::write(dir.0.join("determinism/replay.lsr"), "//! mode: run\n//! expect: ok\n//! stdout: \"first\"\n//! note: replay bytes\nfn main(caps: Caps) {}\n").unwrap();
    std::fs::write(
        dir.0.join("determinism/replay.expected.jsonl"),
        "{\"kind\":\"run\",\"status\":\"ok\"}\n",
    )
    .unwrap();
    let mut calls = 0;
    let report = conformance::run_directory_with(&dir.0, |_| {
        calls += 1;
        Ok((
            0,
            "{\"kind\":\"run\",\"status\":\"ok\"}\n".into(),
            if calls == 1 {
                b"first".to_vec()
            } else {
                b"second".to_vec()
            },
        ))
    })
    .unwrap();
    assert_eq!(calls, 2);
    assert_eq!(report.failures.len(), 1);
    assert!(report.failures[0].contains("deterministic replay differed"));
}

#[test]
fn property_and_main_failures_exit_one_without_becoming_entry_errors() {
    let input = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/specification/property_failure_main_error.lsr");
    for ghost in [false, true] {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_laser"));
        command.arg("run").arg(&input).arg("--json");
        if ghost {
            command.arg("--ghost");
        }
        let output = command.output().unwrap();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(stderr.contains("E_PROPERTY_FAILED"), ghost, "{stderr}");
        assert!(stderr.contains("main returned Err"), "{stderr}");
    }
}

#[test]
fn higher_order_property_runs_with_and_without_ghost() {
    let input = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/specification/callback_property.lsr");
    for mode in ["run", "test"] {
        for ghost in [false, true] {
            let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_laser"));
            command.arg(mode).arg(&input);
            if ghost {
                command.arg("--ghost");
            }
            let output = command.output().unwrap();
            assert!(output.status.success(), "{mode} ghost={ghost}: {output:?}");
            if mode == "run" {
                assert_eq!(output.stdout, b"ok");
            }
        }
    }
}
