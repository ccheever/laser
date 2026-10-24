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
fn session_responds_to_every_request_and_preserves_ids() {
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
    assert_eq!(result.status.code(), Some(0));
    let records = lines(&result.stdout);
    assert_eq!(records.len(), 3);
    assert_eq!(records[0].get("id").and_then(Json::as_i64), Some(1));
    assert_eq!(records[2].get("id").and_then(Json::as_i64), Some(2));
    assert_eq!(
        records[2].get("code").and_then(Json::as_str),
        Some("E_UNEXPECTED_TOKEN")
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

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "laser-cli-review-{}-{}",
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
    fn file(&self, name: &str, text: &str) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, text).unwrap();
        path
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn field<'a>(record: &'a Json, key: &str) -> &'a str {
    record.get(key).and_then(Json::as_str).unwrap_or("")
}

#[test]
fn native_build_lowers_only_mains_transitive_closure() {
    let dir = Temp::new();
    dir.file("package.json", r#"{"laser":{}}"#);
    dir.file(
        "main.lsr",
        r#"
value type Leaf = { n: i53 }
value type Wrapper = { leaf: Leaf }
enum Message { Data(Wrapper), Empty }
trait Score { fn score(self) -> i53 ! {trap} }
impl Score for Wrapper {
  fn score(self) -> i53 ! {trap} { count(self.leaf.n) }
}
impl Wrapper {
  fn new() -> Wrapper { Wrapper { leaf: Leaf { n: 3 } } }
  fn test_only(self) -> List<i53> { [self.leaf.n].slice(0, 1) }
}
fn count(n: i53) -> i53 { if n == 0 { 0 } else { 1 + count(n - 1) } }
fn positive(n: i53) -> bool { n > 0 }
fn answer(m: Message) -> i53 requires positive(1) {
  match m { Message.Data(w) => w.score(), Message.Empty => 0 }
}
fn main(caps: Caps) { caps.console.print(answer(Message.Data(Wrapper.new())).to_string()) }
"#,
    );
    let tests = dir.file(
        "tests.lsr",
        r#"
enum TestOnly<T> { Item(T) }
fn sliced() -> List<i53> { [1, 2].slice(0, 1) }
fn test_helper() { assert sliced() == [1] }
test "unsupported helper" { test_helper() }
test "unsupported block" { assert [1, 2].slice(0, 1) == [1] }
"#,
    );
    for emitter in ["c", "rust"] {
        let result = laser(&[
            "build",
            dir.0.to_str().unwrap(),
            "--target",
            "native",
            "--emitter",
            emitter,
        ]);
        assert!(result.status.success(), "{result:?}");
        let records = lines(&result.stdout);
        assert!(!records.iter().any(|r| field(r, "code") == "E_UNSUPPORTED"));
        let built = records
            .iter()
            .find(|r| field(r, "kind") == "build")
            .unwrap();
        assert_eq!(field(built, "mode"), "main");
        let program = Command::new(field(built, "binary")).output().unwrap();
        assert!(program.status.success(), "{program:?}");
        assert_eq!(program.stdout, b"3");
        let source = std::fs::read_to_string(field(built, "source")).unwrap();
        assert!(!source.contains("test_helper"));
        assert!(!source.contains("test_only"));
        let result = laser(&[
            "test",
            dir.0.to_str().unwrap(),
            "--target",
            "native",
            "--emitter",
            emitter,
        ]);
        assert!(!result.status.success(), "{result:?}");
        assert!(
            lines(&result.stdout)
                .iter()
                .any(|r| field(r, "code") == "E_UNSUPPORTED")
        );
    }
    // Unreachable tests still pass through the checker on a build.
    std::fs::write(tests, "test \"bad\" { missing() }").unwrap();
    let result = laser(&["build", dir.0.to_str().unwrap(), "--target", "native"]);
    assert!(!result.status.success());
    assert!(
        lines(&result.stdout)
            .iter()
            .any(|r| field(r, "code") == "E_UNRESOLVED_NAME")
    );
}

#[test]
fn native_build_of_a_file_inside_a_package_defaults_to_the_package_root() {
    let dir = Temp::new();
    dir.file("package.json", r#"{"laser":{}}"#);
    std::fs::create_dir_all(dir.0.join("src")).unwrap();
    dir.file("src/main.lsr", "fn main(caps: Caps) {}\n");
    let result = laser(&[
        "build",
        dir.0.join("src/main.lsr").to_str().unwrap(),
        "--target",
        "native",
        "--emitter",
        "c",
    ]);
    assert!(result.status.success(), "{result:?}");
    assert!(dir.0.join("target/native/main-c").is_file());
    assert!(!dir.0.join("src/target").exists());
    // A package subdirectory given as the argument resolves the same way.
    let result = laser(&[
        "build",
        dir.0.join("src").to_str().unwrap(),
        "--target",
        "native",
        "--emitter",
        "c",
    ]);
    assert!(result.status.success(), "{result:?}");
    assert!(!dir.0.join("src/target").exists());
    // A nested package.json without a `laser` key is not a package root.
    std::fs::create_dir_all(dir.0.join("vendor/laser-runtime/examples")).unwrap();
    dir.file("vendor/laser-runtime/package.json", r#"{"name":"laser"}"#);
    dir.file(
        "vendor/laser-runtime/examples/main.lsr",
        "fn main(caps: Caps) {}\n",
    );
    let result = laser(&[
        "build",
        dir.0
            .join("vendor/laser-runtime/examples/main.lsr")
            .to_str()
            .unwrap(),
        "--target",
        "native",
        "--emitter",
        "c",
    ]);
    assert!(result.status.success(), "{result:?}");
    assert!(!dir.0.join("vendor/laser-runtime/target").exists());
}

#[test]
fn native_build_reports_package_default_and_explicit_output_in_final_line() {
    let dir = Temp::new();
    dir.file("package.json", r#"{"laser":{}}"#);
    dir.file("main.lsr", "fn main(caps: Caps) {}\n");
    for emitter in ["c", "rust"] {
        for human in [false, true] {
            for explicit in [false, true] {
                let output = dir
                    .0
                    .join(if explicit { "custom" } else { "target/native" });
                let binary = output.join(format!("main-{emitter}"));
                let mut args = vec![
                    "build",
                    dir.0.to_str().unwrap(),
                    "--target",
                    "native",
                    "--emitter",
                    emitter,
                ];
                if human {
                    args.push("--human");
                }
                if explicit {
                    args.extend(["--out", output.to_str().unwrap()]);
                }
                let result = laser(&args);
                assert!(result.status.success(), "{result:?}");
                assert!(binary.is_file(), "{}", binary.display());
                assert!(
                    output
                        .join(if emitter == "c" { "main.c" } else { "main.rs" })
                        .is_file()
                );
                if human {
                    let text = std::str::from_utf8(&result.stdout).unwrap();
                    assert_eq!(
                        text.lines().last(),
                        Some(format!("build: {}", binary.display()).as_str())
                    );
                } else {
                    let records = lines(&result.stdout);
                    assert_eq!(
                        field(records.last().unwrap(), "binary"),
                        binary.to_str().unwrap()
                    );
                    let built = records
                        .iter()
                        .find(|r| field(r, "kind") == "build")
                        .unwrap();
                    assert_eq!(field(built, "binary"), binary.to_str().unwrap());
                }
            }
        }
    }
}

#[test]
fn native_build_requires_main_and_diagnoses_reached_unsupported_code() {
    let dir = Temp::new();
    dir.file("package.json", r#"{"laser":{}}"#);
    let path = dir.file("main.lsr", "test \"pass\" { assert true }\n");
    let result = laser(&["build", dir.0.to_str().unwrap(), "--target", "native"]);
    assert!(!result.status.success());
    assert!(
        lines(&result.stdout)
            .iter()
            .any(|r| field(r, "message").contains("no fn main"))
    );
    assert!(!dir.0.join("target/native/tests-c").exists());
    std::fs::write(
        path,
        // A closure value: the checker accepts it and the native target does not lower it yet.
        "fn helper() -> i53 {\n  let f = |x: i53| x + 1\n  f(1)\n}\nfn main(caps: Caps) {\n  let _ = helper()\n}\n",
    )
    .unwrap();
    let result = laser(&["build", dir.0.to_str().unwrap(), "--target", "native"]);
    assert!(!result.status.success());
    assert!(
        lines(&result.stdout)
            .iter()
            .any(|r| field(r, "code") == "E_UNSUPPORTED"
                && field(r, "message").contains("does not yet lower"))
    );
}

#[test]
fn test_runs_every_test_with_filter_trace_span_and_summary() {
    let dir = Temp::new();
    let path = dir.file(
        "tests.lsr",
        r#"
fn hole() todo
test "pass" { assert true }
test "assertion" { assert false }
test "trap" { let n = 1 / 0 }
test "hole" { hole() }
"#,
    );
    let result = laser(&["test", path.to_str().unwrap()]);
    assert_eq!(result.status.code(), Some(1));
    let records = lines(&result.stdout);
    let tests = records
        .iter()
        .filter(|r| field(r, "kind") == "test")
        .collect::<Vec<_>>();
    assert_eq!(
        tests
            .iter()
            .map(|r| (field(r, "name"), field(r, "status")))
            .collect::<Vec<_>>(),
        [
            ("pass", "passed"),
            ("assertion", "failed"),
            ("trap", "trap"),
            ("hole", "incomplete")
        ]
    );
    for record in &tests {
        assert!(record.get("revision").is_some());
        assert!(record.get("message").is_some());
        assert!(record.get("span").is_some());
    }
    assert_eq!(
        tests[1]
            .get("span")
            .unwrap()
            .get("file")
            .and_then(Json::as_str),
        path.to_str()
    );
    for (index, record) in records.iter().enumerate() {
        if field(record, "kind") == "test" && field(record, "status") != "incomplete" {
            assert!(
                records[index - 1].get("seq").is_some(),
                "trace must precede its result"
            );
        }
    }
    let summary = records.last().unwrap();
    assert_eq!(field(summary, "kind"), "summary");
    assert_eq!(summary.get("passed").and_then(Json::as_i64), Some(1));
    assert_eq!(summary.get("failed").and_then(Json::as_i64), Some(3));
    let result = laser(&["test", path.to_str().unwrap(), "pass"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
    assert_eq!(
        lines(&result.stdout)
            .iter()
            .filter(|r| field(r, "kind") == "test")
            .count(),
        1
    );
    let empty = laser(&["test", path.to_str().unwrap(), "absent"]);
    assert!(empty.status.success());
    assert!(
        !lines(&empty.stdout)
            .iter()
            .any(|r| field(r, "kind") == "test")
    );
}

#[test]
fn run_preserves_trap_incomplete_and_err_with_runtime_diagnostics() {
    let dir = Temp::new();
    for (source, status, diagnostic, exit) in [
        (
            "fn main(caps: Caps) { assert false }",
            "trap",
            Some("E_ASSERT_FAILED"),
            101,
        ),
        (
            "fn missing() todo\nfn main(caps: Caps) { missing() }",
            "incomplete",
            Some("E_HOLE_REACHED"),
            102,
        ),
        (
            "enum Failure { Bad }\nfn main(caps: Caps) -> Result<(), Failure> { Err(Failure.Bad) }",
            "error",
            None,
            1,
        ),
        ("fn other() {}", "error", Some("E_UNRESOLVED_NAME"), 2),
    ] {
        let path = dir.file("main.lsr", source);
        let records_path = dir.0.join("run.jsonl");
        let result = laser(&[
            "run",
            path.to_str().unwrap(),
            "--records",
            records_path.to_str().unwrap(),
        ]);
        assert_eq!(result.status.code(), Some(exit));
        assert!(result.stdout.is_empty());
        let records = lines(&std::fs::read(&records_path).unwrap());
        assert_eq!(field(records.last().unwrap(), "status"), status);
        if let Some(code) = diagnostic {
            assert!(records.iter().any(|d| field(d, "kind") == "diagnostic"
                && field(d, "code") == code
                && d.get("span").unwrap().get("file").and_then(Json::as_str) == path.to_str()));
        } else {
            assert!(records.iter().any(|r| field(r, "kind") == "error"
                && field(r, "message").contains("main returned Err")));
        }
        assert!(
            String::from_utf8(result.stderr)
                .unwrap()
                .contains(if diagnostic.is_some() {
                    "error["
                } else {
                    "main returned Err"
                })
        );
    }
}

#[test]
fn run_stdout_is_byte_exact_and_records_require_a_separate_stream() {
    let dir = Temp::new();
    let path = dir.file(
        "main.lsr",
        "fn main(caps: Caps) { caps.console.print(\"héllo\") }",
    );
    for human in [false, true] {
        let mut args = vec!["run", path.to_str().unwrap()];
        if human {
            args.push("--human");
        }
        let result = laser(&args);
        assert!(result.status.success());
        assert_eq!(result.stdout, "héllo".as_bytes());
        assert!(result.stderr.is_empty());
        let records_path = dir.0.join("records.jsonl");
        args.extend(["--records", records_path.to_str().unwrap()]);
        let result = laser(&args);
        assert!(result.status.success());
        assert_eq!(result.stdout, "héllo".as_bytes());
        assert!(result.stderr.is_empty());
        let records_bytes = std::fs::read(records_path).unwrap();
        if human {
            let prose = String::from_utf8(records_bytes).unwrap();
            assert!(prose.contains("effect task"));
            assert!(prose.contains("run: ok"));
            continue;
        }
        let records = lines(&records_bytes);
        assert!(
            records
                .iter()
                .any(|r| field(r, "kind") == "effect" && field(r, "operation") == "print")
        );
        assert_eq!(field(records.last().unwrap(), "status"), "ok");
    }
    let result = laser(&["run", path.to_str().unwrap(), "--records", "/dev/stderr"]);
    assert!(result.status.success());
    assert_eq!(result.stdout, "héllo".as_bytes());
    assert_eq!(field(lines(&result.stderr).last().unwrap(), "status"), "ok");
}

#[test]
fn run_and_test_render_each_trace_record_as_prose() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (mode, fixture) in [
        ("run", "tests/conformance/items/first_program.lsr"),
        ("test", "tests/conformance/async/scripted_net.lsr"),
    ] {
        let path = root.join(fixture);
        let mut args = vec![mode, path.to_str().unwrap()];
        if mode == "run" {
            args.extend(["--records", "/dev/stderr"]);
        }
        let json = laser(&args);
        args.push("--human");
        let human = laser(&args);
        assert!(json.status.success() && human.status.success());
        let records = lines(if mode == "run" {
            &json.stderr
        } else {
            &json.stdout
        });
        let text = String::from_utf8(if mode == "run" {
            human.stderr
        } else {
            human.stdout
        })
        .unwrap();
        let prose = text.lines().collect::<Vec<_>>();
        assert_eq!(prose.len(), records.len());
        for (record, line) in records.iter().zip(prose) {
            assert!(!line.starts_with('{'), "{line}");
            if let Some(seq) = record.get("seq").and_then(Json::as_i64) {
                let task = record.get("task").and_then(Json::as_i64).unwrap();
                assert!(line.starts_with(&format!(
                    "{} task {task} (seq {seq}): ",
                    field(record, "kind")
                )));
                for (key, _) in record.as_object().unwrap() {
                    if !matches!(key.as_str(), "kind" | "task" | "seq" | "revision") {
                        assert!(line.contains(&format!("{key}=")), "{line}");
                    }
                }
            }
        }
    }
}

#[test]
fn oracle_suites_pass_and_subscription_pins_pending_and_drained_retention() {
    let dir = Temp::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    for name in ["client.lsr", "tests.lsr", "package.json"] {
        std::fs::copy(root.join("subscription").join(name), dir.0.join(name)).unwrap();
    }
    for (path, count) in [(&dir.0, 15), (&root.join("key_encoder"), 4)] {
        let result = laser(&["test", path.to_str().unwrap()]);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stdout)
        );
        let records = lines(&result.stdout);
        let summary = records.last().unwrap();
        assert_eq!(summary.get("passed").and_then(Json::as_i64), Some(count));
        assert_eq!(summary.get("failed").and_then(Json::as_i64), Some(0));
        assert_eq!(summary.get("errors").and_then(Json::as_i64), Some(0));
        if count != 15 {
            continue;
        }
        let start = records
            .iter()
            .position(|r| field(r, "label") == "baseline")
            .unwrap();
        let censuses = records[start..]
            .iter()
            .take_while(|r| field(r, "kind") != "test")
            .filter(|r| field(r, "kind") == "retention")
            .collect::<Vec<_>>();
        assert_eq!(censuses.len(), 4);
        for (record, label, reachable, pending) in [
            (censuses[0], "baseline", 2, 0),
            (censuses[1], "pending", 10, 1),
            (censuses[2], "after-drain", 2, 0),
            (censuses[3], "after-drain", 0, 0),
        ] {
            assert_eq!(field(record, "label"), label);
            assert_eq!(
                record.get("reachable").and_then(Json::as_i64),
                Some(reachable)
            );
            assert_eq!(
                record.get("unreachable_cycles").and_then(Json::as_i64),
                Some(0)
            );
            assert_eq!(
                record
                    .get("unreachable_cycle_objects")
                    .unwrap()
                    .as_array()
                    .unwrap()
                    .len(),
                0
            );
            assert_eq!(
                record.get("pending_ops").and_then(Json::as_i64),
                Some(pending)
            );
            let retained = record.get("pending_retained").unwrap().as_array().unwrap();
            let roots = record
                .get("root_sets")
                .unwrap()
                .get("fake_net_pending")
                .unwrap()
                .as_array()
                .unwrap();
            if pending == 1 {
                assert_eq!(retained, &[Json::from("buffer"), Json::from("token")]);
                assert_eq!(roots.len(), 2);
            } else {
                assert!(retained.is_empty() && roots.is_empty());
            }
        }
        let pending = &records[start..];
        let child_end = pending
            .iter()
            .position(|r| {
                field(r, "kind") == "task"
                    && field(r, "action") == "end"
                    && r.get("id").and_then(Json::as_i64) == Some(1)
            })
            .unwrap();
        let census = pending
            .iter()
            .position(|r| field(r, "label") == "pending")
            .unwrap();
        let retire = pending
            .iter()
            .position(|r| {
                field(r, "kind") == "retire" && field(r, "outcome") == "completed-after-close"
            })
            .unwrap();
        assert!(child_end < census && census < retire);
    }
}

#[test]
fn unreachable_cycle_census_is_informational_in_run_and_test() {
    let dir = Temp::new();
    let path = dir.file(
        "orphan.lsr",
        r#"
object type Node = { callback: Option<fn()> }
fn orphan() {
  let node = Node { callback: None }
  node.callback = Some(|| { let retained = node })
}
fn main(caps: Caps) { orphan() }
test "unreachable cycle is garbage" { orphan() }
"#,
    );
    for mode in ["run", "test"] {
        let records_path = dir.0.join("orphan.jsonl");
        let result = if mode == "run" {
            laser(&[
                mode,
                path.to_str().unwrap(),
                "--records",
                records_path.to_str().unwrap(),
            ])
        } else {
            laser(&[mode, path.to_str().unwrap()])
        };
        assert_eq!(result.status.code(), Some(0));
        let records = if mode == "run" {
            lines(&std::fs::read(records_path).unwrap())
        } else {
            lines(&result.stdout)
        };
        assert!(!records.iter().any(|r| field(r, "kind") == "trap"));
        assert!(records.iter().any(|r| field(r, "kind") == mode
            && field(r, "status") == if mode == "run" { "ok" } else { "passed" }));
        let census = records
            .iter()
            .find(|r| field(r, "label") == "after-drain")
            .unwrap();
        assert_eq!(census.get("reachable").and_then(Json::as_i64), Some(0));
        assert_eq!(
            census.get("unreachable_cycles").and_then(Json::as_i64),
            Some(1)
        );
        assert_eq!(
            census
                .get("unreachable_cycle_objects")
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            3
        );
        assert!(
            !records
                .iter()
                .any(|r| field(r, "kind") == "retention" && field(r, "status") == "failed")
        );
    }
}

#[test]
fn formatter_uses_syntax_ids_avoids_renamed_collisions_and_refuses_duplicates() {
    let dir = Temp::new();
    let path = dir.file("ids.lsr", "fn old() {}\n");
    assert!(laser(&["fmt", path.to_str().unwrap()]).status.success());
    let original = std::fs::read_to_string(&path).unwrap();
    let extended = format!(
        "{}\nfn old() {{}}\n",
        original.replace("fn old", "fn renamed")
    );
    std::fs::write(&path, extended).unwrap();
    assert!(laser(&["fmt", path.to_str().unwrap()]).status.success());
    let text = std::fs::read_to_string(&path).unwrap();
    let mut d = laser_core::diag::Diagnostics::new();
    let file = laser_syntax::parse_file(laser_core::FileId(0), &text, 0, &mut d).0;
    assert!(laser_syntax::duplicate_ids(&file).is_empty());
    assert!(
        laser(&["fmt", path.to_str().unwrap(), "--check"])
            .status
            .success()
    );
    let duplicate = "#[id(\"same\")] fn a() {}\nimpl A { #[id(\"same\")] fn b(self) {} }\n";
    std::fs::write(&path, duplicate).unwrap();
    for args in [
        vec!["fmt", path.to_str().unwrap()],
        vec!["fmt", path.to_str().unwrap(), "--check"],
    ] {
        let result = laser(&args);
        assert_eq!(result.status.code(), Some(1));
        assert!(
            lines(&result.stdout)
                .iter()
                .any(|r| field(r, "code") == "E_IDENTITY_DUPLICATE")
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), duplicate);
    }
}

#[test]
fn duplicate_path_aliases_are_usage_errors() {
    let dir = Temp::new();
    let path = dir.file("a.lsr", "fn main(caps: Caps) {}\n");
    std::fs::create_dir(dir.0.join("nested")).unwrap();
    for alias in [
        dir.0.join("./a.lsr"),
        dir.0.join("nested/../a.lsr"),
        path.clone(),
    ] {
        let result = laser(&["check", path.to_str().unwrap(), alias.to_str().unwrap()]);
        assert_eq!(result.status.code(), Some(2));
        assert_eq!(field(&lines(&result.stdout)[0], "kind"), "error");
        assert!(field(&lines(&result.stdout)[0], "message").contains("same source file"));
    }
}

#[cfg(unix)]
#[test]
fn backslash_filename_roundtrips_through_format_and_check() {
    let dir = Temp::new();
    let path = dir.file("a\\b.lsr", "fn main(caps: Caps) {}\n");
    assert!(laser(&["fmt", path.to_str().unwrap()]).status.success());
    assert!(std::fs::read_to_string(&path).unwrap().contains("#[id("));
    assert!(laser(&["check", path.to_str().unwrap()]).status.success());
    assert!(!dir.0.join("a/b.lsr").exists());
}

#[test]
fn type_query_loads_neighbors_and_chooses_checked_node() {
    let dir = Temp::new();
    dir.file("package.json", "{\"laser\":{}}");
    dir.file("a.lsr", "fn other() -> i53 { 42 }\n");
    let source = "fn main(caps: Caps) { let answer = other() }\nobject type Cell = { n: i53 }\nimpl Cell { fn read(self) -> i53 { self.n } }\nfn identity() { let f = |x: i53| x }\n";
    let path = dir.file("b.lsr", source);
    for (needle, advance, expected) in [
        ("other()", 0, "fn() -> i53 ! {} uses {}"),
        ("self)", 0, "Cell"),
        ("x: i53", 0, "i53"),
    ] {
        let offset = source.find(needle).unwrap() + advance;
        let prefix = &source[..offset];
        let line = prefix.bytes().filter(|b| *b == b'\n').count() + 1;
        let col = prefix.rsplit('\n').next().unwrap().chars().count() + 1;
        let subject = format!("{}:{line}:{col}", path.display());
        let result = laser(&["query", "type", &subject]);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stdout)
        );
        let records = lines(&result.stdout);
        assert_eq!(
            field(records.last().unwrap(), "type"),
            expected,
            "{subject}: {records:?}"
        );
    }
}

#[test]
fn subscription_regressions_keep_registrations_independent_and_recheck_delivery() {
    let dir = Temp::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/subscription");
    for name in ["client.lsr", "tests.lsr", "package.json"] {
        std::fs::copy(root.join(name), dir.0.join(name)).unwrap();
    }
    for filter in [
        "same listener has independent registrations",
        "delivery rechecks generation",
        "listener A closes B",
    ] {
        let result = laser(&["test", dir.0.to_str().unwrap(), filter]);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stdout)
        );
        let records = lines(&result.stdout);
        assert_eq!(
            records
                .iter()
                .filter(|r| field(r, "kind") == "test" && field(r, "status") == "passed")
                .count(),
            1
        );
    }
}

#[test]
fn partial_mutation_fixtures_use_local_state_and_trap() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for name in [
        "tests/conformance/traps/partial_mutation.lsr",
        "examples/subscription/negative/trap_after_mutation.lsr",
    ] {
        let path = root.join(name);
        let text = std::fs::read_to_string(&path).unwrap();
        let mut d = laser_core::diag::Diagnostics::new();
        let file = laser_syntax::parse_file(laser_core::FileId(0), &text, 0, &mut d).0;
        assert!(
            !file
                .items
                .iter()
                .any(|i| matches!(i.kind, laser_syntax::ast::ItemKind::Const(_)))
        );
        let result = laser(&["run", path.to_str().unwrap(), "--records", "/dev/stderr"]);
        let records = lines(&result.stderr);
        assert_eq!(result.status.code(), Some(101));
        assert_eq!(field(records.last().unwrap(), "status"), "trap");
        assert!(records.iter().any(|r| field(r, "kind") == "trap"
            && field(r, "code") == "E_ASSERT_FAILED"
            && field(r, "domain") == "program"));
    }
}

#[test]
fn failed_test_compilation_reports_errors_and_summary() {
    let dir = Temp::new();
    let path = dir.file("bad.lsr", "test \"invalid\" { missing() }\n");
    let result = laser(&["test", path.to_str().unwrap()]);
    assert_eq!(result.status.code(), Some(1));
    let records = lines(&result.stdout);
    assert!(
        records
            .iter()
            .any(|r| field(r, "code") == "E_UNRESOLVED_NAME")
    );
    // A failed test closure stays visible beside its compilation diagnostics.
    assert!(
        records
            .iter()
            .any(|r| field(r, "kind") == "test" && field(r, "status") == "incomplete")
    );
    let summary = records.last().unwrap();
    assert_eq!(field(summary, "kind"), "summary");
    assert_eq!(summary.get("errors").and_then(Json::as_i64), Some(1));
}

#[test]
fn review2_batch_tests_run_clean_closures_and_attach_revisions_to_all_events() {
    let dir = Temp::new();
    let path = dir.file("tests.lsr", "fn broken() -> i53 { missing }\nfn hole() todo\ntest \"clean\" { assert true }\ntest \"invalid\" { broken() }\ntest \"hole\" { hole() }\n");
    let result = laser(&["test", path.to_str().unwrap()]);
    assert_eq!(result.status.code(), Some(1));
    let records = lines(&result.stdout);
    let summary = records.last().unwrap();
    assert_eq!(summary.get("passed").and_then(Json::as_i64), Some(1));
    assert_eq!(summary.get("failed").and_then(Json::as_i64), Some(2));
    assert_eq!(summary.get("errors").and_then(Json::as_i64), Some(1));
    assert!(records.iter().filter(|r| r.get("seq").is_some()).count() > 0);
    assert!(
        records
            .iter()
            .all(|r| r.get("revision") == summary.get("revision"))
    );
    let statuses = records
        .iter()
        .filter(|r| field(r, "kind") == "test")
        .map(|r| field(r, "status"))
        .collect::<Vec<_>>();
    assert_eq!(statuses, ["passed", "incomplete", "incomplete"]);
}

#[test]
fn review2_subscription_directory_keeps_all_positive_tests() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/subscription");
    let result = laser(&["test", root.to_str().unwrap()]);
    // Negative fixtures are independent programs, not members of this package.
    assert!(result.status.success(), "{result:?}");
    let records = lines(&result.stdout);
    let summary = records.last().unwrap();
    let text = std::fs::read_to_string(root.join("tests.lsr")).unwrap();
    let mut diags = laser_core::diag::Diagnostics::new();
    let file = laser_syntax::parse_file(laser_core::FileId(0), &text, 0, &mut diags).0;
    let positive = file
        .items
        .iter()
        .filter_map(|item| match &item.kind {
            laser_syntax::ast::ItemKind::Test(t) => Some(t.name.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(positive.len(), 15);
    for name in positive {
        assert!(
            records.iter().any(|r| field(r, "kind") == "test"
                && field(r, "name") == name
                && field(r, "status") == "passed"),
            "positive test {name} did not pass"
        );
    }
    assert_eq!(summary.get("errors").and_then(Json::as_i64), Some(0));
    assert_eq!(summary.get("passed").and_then(Json::as_i64), Some(15));
    assert_eq!(summary.get("failed").and_then(Json::as_i64), Some(0));
    let negative = laser(&[
        "check",
        root.join("negative/resource_unclosed.lsr")
            .to_str()
            .unwrap(),
    ]);
    assert_eq!(negative.status.code(), Some(1));
    assert!(
        lines(&negative.stdout)
            .iter()
            .any(|r| r.get("code").and_then(Json::as_str) == Some("E_RESOURCE_UNCLOSED"))
    );
}

#[test]
fn review2_query_symbols_checks_bodies_and_type_query_ignores_subdirectories() {
    let dir = Temp::new();
    let path = dir.file("main.lsr", "fn hole() -> i53 todo\nfn bad() { missing }\nfn good() -> i53 { 42 }\nobject type Cell = { n: i53 }\nfn make() -> Cell { Cell { n: 1 } }\n");
    let result = laser(&["query", "symbols", path.to_str().unwrap()]);
    assert_eq!(result.status.code(), Some(1));
    let records = lines(&result.stdout);
    let items = records
        .last()
        .unwrap()
        .get("items")
        .unwrap()
        .as_array()
        .unwrap();
    assert_eq!(field(&items[0], "state"), "incomplete");
    assert!(field(&items[0], "signature").ends_with("todo"));
    assert_eq!(field(&items[1], "state"), "invalid");
    assert_eq!(field(&items[2], "state"), "complete");
    // Keep the queried module clean while a nested module is deliberately broken.
    std::fs::write(
        &path,
        "object type Cell = { n: i53 }\nfn make() -> Cell { Cell { n: 1 } }\n",
    )
    .unwrap();
    std::fs::create_dir(dir.0.join("negative")).unwrap();
    dir.file("negative/bad.lsr", "fn bad() { missing }\n");
    for (position, ty, storage, sharing) in [
        ("2:21", "Cell", "managed", "object"),
        ("2:31", "i53", "owned", "value"),
    ] {
        let subject = format!("{}:{position}", path.display());
        let result = laser(&["query", "type", &subject]);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stdout)
        );
        let records = lines(&result.stdout);
        let r = records.last().unwrap();
        assert_eq!(field(r, "type"), ty, "{r:?}");
        assert_eq!(field(r, "storage"), storage);
        assert_eq!(field(r, "sharing"), sharing);
        assert!(!records.iter().any(|r| field(r, "kind") == "diagnostic"));
    }
}

#[test]
fn every_command_help_uses_its_own_usage_lines() {
    for command in [
        "check", "run", "test", "build", "fmt", "why", "query", "pilot",
    ] {
        let result = laser(&[command, "--help"]);
        assert!(result.status.success(), "{command}: {result:?}");
        let records = lines(&result.stdout);
        assert_eq!(records.len(), 1);
        assert_eq!(field(&records[0], "kind"), "help");
        let prefix = format!("laser {command} ");
        assert!(
            field(&records[0], "text")
                .lines()
                .all(|line| line.starts_with(&prefix))
        );
        let result = laser(&[command, "--help", "--human"]);
        assert!(
            String::from_utf8(result.stdout)
                .unwrap()
                .starts_with(&prefix)
        );
    }
}

#[test]
fn json_reports_finish_with_a_human_summary_on_stderr() {
    let dir = Temp::new();
    let path = dir.file("main.lsr", "fn main(caps: Caps) {}\ntest \"works\" {}\n");
    for (command, summary) in [
        ("check", "check: 0 error(s), 0 warning(s)"),
        ("test", "test: 1 passed, 0 failed, 0 error(s)"),
        ("run", "run: ok"),
    ] {
        let result = laser(&[command, path.to_str().unwrap(), "--json"]);
        assert!(result.status.success(), "{result:?}");
        assert_eq!(
            String::from_utf8(result.stderr).unwrap().lines().last(),
            Some(summary)
        );
        if command != "run" {
            assert_eq!(
                field(lines(&result.stdout).last().unwrap(), "kind"),
                "summary"
            );
        }
    }
    let path = dir.file("bad.lsr", "fn bad() { missing }\n");
    let result = laser(&["check", path.to_str().unwrap()]);
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(result.stderr).unwrap(),
        "check: 1 error(s), 0 warning(s)\n"
    );
}

#[test]
fn fmt_reports_would_format_formatted_and_unchanged() {
    let dir = Temp::new();
    let original = "fn main() {}\n";
    let path = dir.file("main.lsr", original);
    let result = laser(&["fmt", path.to_str().unwrap(), "--check", "--human"]);
    assert_eq!(result.status.code(), Some(1));
    assert!(
        String::from_utf8(result.stdout)
            .unwrap()
            .contains(": would format (1 identities assigned)")
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    let result = laser(&["fmt", path.to_str().unwrap(), "--human"]);
    assert!(result.status.success());
    assert!(
        String::from_utf8(result.stdout)
            .unwrap()
            .contains(": formatted (1 identities assigned)")
    );
    let formatted = std::fs::read_to_string(&path).unwrap();
    assert_ne!(formatted, original);
    let result = laser(&["fmt", path.to_str().unwrap(), "--human"]);
    assert!(result.status.success());
    assert!(
        String::from_utf8(result.stdout)
            .unwrap()
            .contains(": unchanged")
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), formatted);
}

#[test]
fn parse_errors_suppress_only_same_file_resolution_and_inference_cascades() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance");
    let fixture = root.join("diagnostics/parse_cascade.lsr");
    let dir = Temp::new();
    let other = dir.file("other.lsr", "fn other() { independent_missing }\n");
    let result = laser(&["check", fixture.to_str().unwrap(), other.to_str().unwrap()]);
    assert_eq!(result.status.code(), Some(1));
    let records = lines(&result.stdout);
    let diagnostics = records
        .iter()
        .filter(|r| field(r, "kind") == "diagnostic")
        .collect::<Vec<_>>();
    assert_eq!(diagnostics.len(), 3, "{records:?}");
    assert!(
        diagnostics
            .iter()
            .any(|r| field(r, "code") == "E_UNSUPPORTED")
    );
    let parse = diagnostics
        .iter()
        .find(|r| field(r, "code") == "E_UNEXPECTED_TOKEN")
        .unwrap();
    let related = parse.get("related").and_then(Json::as_array).unwrap();
    assert_eq!(related.len(), 1);
    assert_eq!(
        field(&related[0], "note"),
        "3 further diagnostics suppressed after the parse error"
    );
    let unresolved = diagnostics
        .iter()
        .find(|r| field(r, "code") == "E_UNRESOLVED_NAME")
        .unwrap();
    assert_eq!(
        field(unresolved.get("span").unwrap(), "file"),
        other.to_str().unwrap()
    );
    let result = laser(&["check", fixture.to_str().unwrap(), "--human"]);
    let human = String::from_utf8(result.stdout).unwrap();
    assert!(human.contains("3 further diagnostics suppressed after the parse error"));
    assert!(!human.contains("E_UNRESOLVED_NAME") && !human.contains("E_CANNOT_INFER"));
}

#[test]
fn callback_effect_row_diagnostic_matches_golden() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/effects/callback_row_mismatch.lsr");
    let result = laser(&["check", fixture.to_str().unwrap()]);
    assert_eq!(result.status.code(), Some(1));
    let records = lines(&result.stdout);
    let diagnostics = records
        .iter()
        .filter(|r| field(r, "kind") == "diagnostic")
        .collect::<Vec<_>>();
    let expected =
        include_str!("../../../tests/conformance/effects/callback_row_mismatch.expected.txt")
            .lines()
            .collect::<Vec<_>>();
    assert_eq!(diagnostics.len(), expected.len(), "{diagnostics:?}");
    for (diagnostic, message) in diagnostics.iter().zip(expected) {
        assert_eq!(field(diagnostic, "code"), "E_TYPE_MISMATCH");
        assert_eq!(field(diagnostic, "message"), message);
    }
}

#[test]
fn ghost_only_native_reachability_and_same_named_test_evidence() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = Temp::new();
    for emitter in ["c", "rust"] {
        let result = laser(&[
            "build",
            root.join("tests/conformance/specification/ghost_reachability.lsr")
                .to_str()
                .unwrap(),
            "--target",
            "native",
            "--emitter",
            emitter,
            "--out",
            dir.0.to_str().unwrap(),
        ]);
        assert!(result.status.success(), "{result:?}");
        let records = lines(&result.stdout);
        let built = records
            .iter()
            .find(|r| field(r, "kind") == "build")
            .unwrap();
        let output = Command::new(field(built, "binary")).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        let result = laser(&[
            "test",
            root.join("tests/conformance/specification/same_name_off.lsr")
                .to_str()
                .unwrap(),
            "--target",
            "native",
            "--emitter",
            emitter,
        ]);
        assert!(result.status.success(), "{result:?}");
        let records = lines(&result.stdout);
        let test = records.iter().find(|r| field(r, "kind") == "test").unwrap();
        assert_eq!(field(test, "name"), "same");
        assert!(test.get("claims").is_none());
        assert!(test.get("property").is_none());

        let result = laser(&[
            "test",
            root.join("tests/conformance/specification/ghost_claims_off.lsr")
                .to_str()
                .unwrap(),
            "--target",
            "native",
            "--emitter",
            emitter,
        ]);
        assert!(result.status.success(), "{result:?}");
        let records = lines(&result.stdout);
        let test = records.iter().find(|r| field(r, "kind") == "test").unwrap();
        assert_eq!(field(test, "name"), "t");
        assert!(test.get("claims").is_none(), "{test:?}");
    }
}
