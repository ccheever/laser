use laser_core::Json;
use std::{
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "laser-i2-cli-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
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
fn laser(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_laser"))
        .args(args)
        .output()
        .unwrap()
}
fn record(output: &Output) -> Json {
    std::str::from_utf8(&output.stdout)
        .unwrap()
        .lines()
        .map(|l| Json::parse(l).unwrap())
        .find(|j| text(j, "kind") == "query")
        .unwrap_or_else(|| panic!("{output:?}"))
}
fn text<'a>(j: &'a Json, key: &str) -> &'a str {
    j.get(key).and_then(Json::as_str).unwrap_or("")
}
fn array<'a>(j: &'a Json, key: &str) -> &'a [Json] {
    j.get(key).and_then(Json::as_array).unwrap()
}
fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn run_usage_and_compile_errors_leave_stdout_empty() {
    let dir = Temp::new();
    let source = dir.file("broken.lsr", "fn main() { missing() }\n");
    for args in [
        vec!["run"],
        vec!["run", source.to_str().unwrap(), "--bogus"],
        vec!["run", source.to_str().unwrap()],
    ] {
        let result = laser(&args);
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        assert!(!result.stderr.is_empty());
        assert!(
            !std::str::from_utf8(&result.stderr)
                .unwrap()
                .starts_with('{')
        );
    }
    let result = laser(&["run", source.to_str().unwrap(), "--human"]);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(
        String::from_utf8(result.stderr)
            .unwrap()
            .contains("error[E_UNRESOLVED_NAME]")
    );
    let source = dir.file("valid.lsr", "fn main() {}\n");
    let result = laser(&[
        "run",
        source.to_str().unwrap(),
        "--records",
        source.to_str().unwrap(),
    ]);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert_eq!(std::fs::read_to_string(&source).unwrap(), "fn main() {}\n");
    let result = laser(&["run", source.to_str().unwrap(), "--target", "native"]);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    let result = laser(&[
        "run",
        source.to_str().unwrap(),
        "--records",
        dir.0.to_str().unwrap(),
    ]);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
}

#[test]
fn formatter_materializes_forms_and_a_package_without_changing_existing_identities() {
    for (profile, form) in [("", "object"), ("#[profile(systems)]\n", "value")] {
        let dir = Temp::new();
        let path = dir.file("script.lsr", &format!("{profile}#[id(\"record-kept\")]\ntype Pair = {{ n: i53 }}\n#[id(\"main-kept\")]\nfn main() {{}}\n"));
        let original = std::fs::read_to_string(&path).unwrap();
        let result = laser(&["fmt", "--check", path.to_str().unwrap()]);
        assert_eq!(result.status.code(), Some(1));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
        let result = laser(&["fmt", "--package", path.to_str().unwrap()]);
        assert!(result.status.success(), "{result:?}");
        assert!(!path.exists());
        let package = dir.0.join("script");
        let manifest =
            Json::parse(&std::fs::read_to_string(package.join("package.json")).unwrap()).unwrap();
        assert_eq!(text(&manifest, "name"), "script");
        assert_eq!(text(manifest.get("laser").unwrap(), "edition"), "2026");
        assert_eq!(
            text(manifest.get("laser").unwrap(), "profile"),
            if profile.is_empty() {
                "portable"
            } else {
                "systems"
            }
        );
        let destination = package.join("script.lsr");
        let source = std::fs::read_to_string(&destination).unwrap();
        assert!(source.contains(&format!("{form} type Pair")), "{source}");
        for id in ["record-kept", "main-kept"] {
            assert!(source.contains(id), "{source}");
        }
        assert!(
            laser(&["fmt", "--check", destination.to_str().unwrap()])
                .status
                .success()
        );
        let source = source.replace(&format!("{form} type Pair"), "type Pair");
        std::fs::write(&destination, source).unwrap();
        assert_eq!(
            laser(&["fmt", "--check", destination.to_str().unwrap()])
                .status
                .code(),
            Some(1)
        );
    }
    let dir = Temp::new();
    let path = dir.file("occupied.lsr", "fn main() {}\n");
    std::fs::create_dir(dir.0.join("occupied")).unwrap();
    assert_eq!(
        laser(&["fmt", "--package", path.to_str().unwrap()])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(std::fs::read_to_string(path).unwrap(), "fn main() {}\n");
}

#[test]
fn subscription_storage_access_and_context_use_resolved_facts() {
    let file = repo().join("examples/subscription/client.lsr");
    let subject = format!("{}:observe", file.display());
    let storage = laser(&["query", "storage", &subject]);
    assert!(storage.status.success(), "{storage:?}");
    let storage = record(&storage);
    let function = &array(&storage, "items")[0];
    assert_eq!(text(function, "name"), "observe");
    let facts = function.get("facts").unwrap();
    assert_eq!(text(facts.get("effects").unwrap(), "origin"), "declared");
    assert!(!array(facts, "regions").is_empty());
    assert!(!array(facts, "promotions").is_empty());
    assert!(!array(facts, "managed_boxes").is_empty());
    assert!(
        array(facts, "allocations")
            .iter()
            .any(|a| text(a, "origin") == "inferred")
    );
    let access = laser(&["query", "access", &subject]);
    assert!(access.status.success(), "{access:?}");
    let access = record(&access);
    let facts = array(&access, "items")[0].get("facts").unwrap();
    assert!(!array(facts, "resources").is_empty());
    assert!(!array(facts, "closures").is_empty());
    assert_eq!(
        facts.get("result_resource").and_then(Json::as_bool),
        Some(true)
    );
    let context = laser(&["query", "context", &subject]);
    assert!(context.status.success(), "{context:?}");
    assert_eq!(
        context.stdout,
        laser(&["query", "context", &subject]).stdout
    );
    let task = record(&context);
    assert_eq!(text(&task, "state"), "complete");
    assert!(text(&task, "signature").contains("own query: string"));
    assert!(
        array(&task, "interfaces")
            .iter()
            .any(|i| text(i, "name") == "Subscription")
    );
    assert!(!array(&task, "tests").is_empty());
    assert!(!array(&task, "examples").is_empty());
    assert!(
        array(&task, "tests")
            .iter()
            .all(|t| text(t, "evidence") == "not_run")
    );
    let limited = laser(&["query", "context", &subject, "--budget", "700"]);
    let task = record(&limited);
    assert!(!array(&task, "omitted").is_empty());
    assert!(limited.stdout.len().saturating_sub(1).div_ceil(4) <= 700);
    let minimal = laser(&["query", "context", &subject, "--budget", "0"]);
    let task = record(&minimal);
    assert_eq!(
        task.get("minimum_required_tokens").and_then(Json::as_i64),
        Some(minimal.stdout.len().div_ceil(4) as i64)
    );
}

#[test]
fn context_finds_a_hole_by_identity_and_keeps_diagnostics_on_an_invalid_neighbor() {
    let dir = Temp::new();
    let path = dir.file(
        "task.lsr",
        r#"
#[id("hole-task")]
fn hole(xs: List<i53>, inout changed: List<i53>, own callback: fn(i53) -> i53) -> i53 ! {alloc} todo
fn example(xs: List<i53>) -> i53 ! {alloc} { xs.first().unwrap_or(0) }
fn broken() -> i53 { missing }
test "calls hole" { assert hole([1], [2], |x| x) == 1 }
"#,
    );
    let output = Command::new(env!("CARGO_BIN_EXE_laser"))
        .current_dir(&dir.0)
        .args(["query", "context", "hole-task"])
        .output()
        .unwrap();
    let task = record(&output);
    assert_eq!(text(&task, "id"), "hole-task");
    assert_eq!(text(&task, "state"), "incomplete");
    assert_eq!(text(task.get("effects").unwrap(), "origin"), "declared");
    assert!(
        array(&task, "diagnostics")
            .iter()
            .all(|d| text(d, "code") == "N_INCOMPLETE")
    );
    let params = array(task.get("obligations").unwrap(), "parameters");
    assert!(
        params
            .iter()
            .any(|p| text(p, "name") == "xs" && text(p, "access") == "view")
    );
    assert!(
        params
            .iter()
            .any(|p| text(p, "name") == "changed" && text(p, "access") == "reservation")
    );
    assert!(params.iter().any(|p| text(p, "callback") == "own"));
    let subject = format!("{}:broken", path.display());
    let output = laser(&["query", "context", &subject]);
    let task = record(&output);
    assert_eq!(text(&task, "state"), "invalid");
    assert!(
        array(&task, "diagnostics")
            .iter()
            .any(|d| text(d, "code") == "E_UNRESOLVED_NAME")
    );
}

#[test]
fn access_reports_borrowed_callbacks_lent_places_and_capture_modes() {
    let dir = Temp::new();
    let path = dir.file(
        "access.lsr",
        r#"
fn use_rows(xs: List<i53>, inout out: List<i53>, callback: fn(i53) -> i53 ! {trap}) {
  out.push(callback(xs[0]))
}
fn caller() {
  let xs = [1]
  let mut out = [2]
  let bias = 3
  use_rows(xs, out, |x| x + bias)
}
"#,
    );
    let subject = format!("{}:use_rows", path.display());
    let result = laser(&["query", "access", &subject]);
    assert!(result.status.success(), "{result:?}");
    let record_ = record(&result);
    let facts = array(&record_, "items")[0].get("facts").unwrap();
    assert!(
        array(facts, "parameters")
            .iter()
            .any(|p| text(p, "callback") == "borrowed")
    );
    let subject = format!("{}:caller", path.display());
    let result = laser(&["query", "access", &subject]);
    assert!(result.status.success(), "{result:?}");
    let record_ = record(&result);
    let facts = array(&record_, "items")[0].get("facts").unwrap();
    assert!(
        array(facts, "loans")
            .iter()
            .any(|p| text(p, "kind") == "reservation" && text(p, "place") == "out")
    );
    assert!(array(facts, "closures").iter().any(|c| {
        array(c, "captures")
            .iter()
            .any(|c| text(c, "name") == "bias" && text(c, "mode") == "copy")
    }));
}

#[test]
fn resource_method_queries_join_the_declaration_with_its_checked_body() {
    let file = repo().join("examples/subscription/client.lsr");
    let subject = format!("{}:Subscription.close", file.display());
    let result = laser(&["query", "access", &subject]);
    assert!(result.status.success(), "{result:?}");
    let query = record(&result);
    assert_eq!(array(&query, "items").len(), 1);
    let facts = array(&query, "items")[0].get("facts").unwrap();
    assert_eq!(text(facts, "self_mode"), "own");
    assert!(
        array(facts, "parameters")
            .iter()
            .any(|p| text(p, "name") == "self" && text(p, "mode") == "own")
    );
    let result = laser(&["query", "context", &subject]);
    assert!(result.status.success(), "{result:?}");
    let task = record(&result);
    assert_eq!(text(&task, "name"), "Subscription.close");
    assert!(!array(&task, "interfaces").is_empty());
}

#[test]
fn fixture_headers_survive_formatting_and_package_materialization() {
    let dir = Temp::new();
    let header =
        "//! mode: run\n//! expect: ok\n//! stdout: \"ok\\n\"\n//! note: preserve the oracle\n";
    let path = dir.file("fixture.lsr", &format!("{header}\ntype Cell = {{ n: i53 }}\nfn main(caps: Caps) {{ caps.console.print(\"ok\\n\") }}\n"));
    assert!(laser(&["fmt", path.to_str().unwrap()]).status.success());
    let first = std::fs::read_to_string(&path).unwrap();
    assert!(first.starts_with(header));
    assert!(first.contains("object type Cell"));
    assert!(
        laser(&["fmt", "--check", path.to_str().unwrap()])
            .status
            .success()
    );
    assert!(
        laser(&["fmt", "--package", path.to_str().unwrap()])
            .status
            .success()
    );
    let packaged = std::fs::read_to_string(dir.0.join("fixture/fixture.lsr")).unwrap();
    assert_eq!(first, packaged);
    laser_cli::conformance::parse_fixture(path, &dir.0, &packaged).unwrap();
}

#[test]
fn rust_spelling_fixtures_name_the_versioned_divergence_ledger() {
    let result = laser(&["query", "divergences"]);
    assert!(result.status.success());
    assert_eq!(result.stdout, laser(&["query", "divergences"]).stdout);
    let ledger = record(&result);
    let entries = array(&ledger, "items");
    // D030 remains the Rust update spelling; composition entries occupy D031–D034.
    assert_eq!(entries.len(), 34);
    for (name, id, replacement) in [
        ("vec", "D020", "List<T>"),
        ("string", "D021", "string"),
        ("usize", "D022", "size"),
    ] {
        let path = repo().join(format!("tests/conformance/divergences/{name}.lsr"));
        let result = laser(&["check", path.to_str().unwrap()]);
        assert_eq!(result.status.code(), Some(1));
        let diagnostic = std::str::from_utf8(&result.stdout)
            .unwrap()
            .lines()
            .map(|line| Json::parse(line).unwrap())
            .find(|j| text(j, "kind") == "diagnostic")
            .unwrap();
        assert_eq!(text(&diagnostic, "divergence"), id);
        let entry = entries
            .iter()
            .find(|entry| text(entry, "id") == id)
            .unwrap();
        assert!(entry.to_string_compact().contains(replacement), "{entry:?}");
        let human = laser(&["check", path.to_str().unwrap(), "--human"]);
        let rendered = String::from_utf8(human.stdout).unwrap();
        assert!(
            rendered.contains(id) && rendered.contains(replacement),
            "{rendered}"
        );
    }
}

#[test]
fn pending_write_queries_expose_the_callers_unknown_outcome_obligation() {
    let file = repo().join("examples/subscription/client.lsr");
    let subject = format!("{}:perform_write", file.display());
    let result = laser(&["query", "access", &subject]);
    assert!(result.status.success(), "{result:?}");
    let query = record(&result);
    let facts = array(&query, "items")[0].get("facts").unwrap();
    assert_eq!(text(facts, "result_owner"), "caller");
    assert_eq!(
        text(facts, "result_obligation"),
        "resolve, transfer, or explicitly accept"
    );
    assert!(array(facts, "operations").iter().any(|operation| {
        text(operation, "accountable_owner") == "outcome"
            && text(operation, "type").contains("OpError<NetError>")
            && text(operation, "status") == "potential"
    }));
    let result = laser(&["query", "storage", &subject]);
    assert!(result.status.success(), "{result:?}");
    let query = record(&result);
    assert!(
        !array(
            array(&query, "items")[0].get("facts").unwrap(),
            "allocations"
        )
        .is_empty()
    );
    let subject = format!("{}:write", file.display());
    let result = laser(&["query", "context", &subject]);
    assert!(result.status.success(), "{result:?}");
    let query = record(&result);
    assert!(text(&query, "signature").contains("own body: bytes"));
    assert_eq!(array(&query, "tests").len(), 5);
    assert_eq!(
        text(query.get("obligations").unwrap(), "result_owner"),
        "caller"
    );
}

#[test]
fn records_hard_links_preserve_every_source_in_the_package() {
    for package in [false, true] {
        let dir = Temp::new();
        let source = dir.file("main.lsr", "fn main() {}\n");
        let sibling = dir.file("other.lsr", "fn other() {}\n");
        let victim = if package { &sibling } else { &source };
        let records = dir.0.join("records.jsonl");
        std::fs::hard_link(victim, &records).unwrap();
        let original = std::fs::read(victim).unwrap();
        let input = if package { &dir.0 } else { &source };
        let result = laser(&[
            "run",
            input.to_str().unwrap(),
            "--records",
            records.to_str().unwrap(),
        ]);
        assert_eq!(std::fs::read(victim).unwrap(), original, "{result:?}");
        assert_eq!(result.status.code(), Some(2));
    }
}

#[test]
fn run_stderr_records_are_complete_json_and_json_diagnostics_are_explicit() {
    let dir = Temp::new();
    for source in [
        "fn main() { assert false }",
        "enum Failure { Bad }\nfn main() -> Result<(), Failure> { Err(Failure.Bad) }",
    ] {
        let path = dir.file("main.lsr", source);
        let output = laser(&["run", path.to_str().unwrap(), "--records", "/dev/stderr"]);
        let records = String::from_utf8(output.stderr)
            .unwrap()
            .lines()
            .map(|s| Json::parse(s).unwrap())
            .collect::<Vec<_>>();
        assert!(
            records
                .iter()
                .any(|r| matches!(text(r, "kind"), "diagnostic" | "error"))
        );
    }
    let path = dir.file("main.lsr", "fn main() { missing() }");
    let output = laser(&["run", path.to_str().unwrap(), "--json"]);
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .lines()
            .map(|s| Json::parse(s).unwrap())
            .any(|r| text(&r, "code") == "E_UNRESOLVED_NAME")
    );
}

#[test]
fn standalone_queries_ignore_siblings_and_non_laser_manifests() {
    let dir = Temp::new();
    let path = dir.file("one.lsr", "fn answer() -> i53 { 42 }\n");
    dir.file("bad.lsr", "fn broken() { missing }\n");
    dir.file("package.json", "{\"name\":\"ordinary-node-package\"}");
    for relative in [false, true] {
        for (kind, suffix) in [
            ("type", ":1:22"),
            ("context", ":answer"),
            ("interface", ":answer"),
            ("access", ":answer"),
            ("storage", ":answer"),
            ("effects", ""),
        ] {
            let subject = format!(
                "{}{suffix}",
                if relative {
                    "one.lsr".into()
                } else {
                    path.display().to_string()
                }
            );
            let result = Command::new(env!("CARGO_BIN_EXE_laser"))
                .current_dir(&dir.0)
                .args(["query", kind, &subject])
                .output()
                .unwrap();
            assert!(result.status.success(), "{result:?}");
            assert!(
                !String::from_utf8_lossy(&result.stdout).contains("E_UNRESOLVED_NAME"),
                "{result:?}"
            );
        }
    }
}

#[test]
fn newtypes_preserve_inner_resource_obligations_in_access_and_context() {
    let dir = Temp::new();
    let path = dir.file("wrapped.lsr", "type Wrapped = Resolver as newtype\nfn wrap(own r: Resolver) -> Wrapped { Wrapped.new(r) }\nfn consume(own value: Wrapped) { let inner = value.inner()\ninner.close() }\n");
    for kind in ["access", "context"] {
        for name in ["wrap", "consume"] {
            let result = laser(&["query", kind, &format!("{}:{name}", path.display())]);
            assert!(result.status.success(), "{result:?}");
            let query = record(&result);
            let facts = if kind == "context" {
                query.get("obligations").unwrap()
            } else {
                array(&query, "items")[0].get("facts").unwrap()
            };
            if name == "wrap" {
                assert_eq!(facts.get("result_resource"), Some(&true.into()));
            } else {
                assert!(array(facts, "parameters").iter().any(
                    |p| text(p, "resource_obligation") == "close or transfer before scope exit"
                ));
            }
        }
    }
}

#[test]
fn record_update_queries_visit_children_and_report_clones_and_object_identity() {
    let dir = Temp::new();
    let source = "object type P = { n: i53, label: string }\nfn fetch() -> P { P { n: 0, label: \"base\" } }\nfn replacement(xs: List<i53>) -> i53 { xs[0] }\nfn update(xs: List<i53>) -> P { { ..fetch(), n: replacement(xs) } }\nfn literal(p: P) -> P { { ..p, n: 7 } }\n";
    let path = dir.file("update.lsr", source);
    let result = laser(&["query", "type", &format!("{}:5:33", path.display())]);
    assert_eq!(text(&record(&result), "type"), "i53", "{result:?}");
    let result = laser(&["query", "storage", &format!("{}:update", path.display())]);
    let query = record(&result);
    let facts = array(&query, "items")[0].get("facts").unwrap();
    assert!(array(facts, "allocations").iter().any(|s| {
        text(s, "kind") == "record_update"
            && s.get("cloned_fields")
                .unwrap()
                .to_string_compact()
                .contains("label")
    }));
    assert!(!array(facts, "managed_boxes").is_empty());
    let result = laser(&["query", "access", &format!("{}:update", path.display())]);
    assert!(
        String::from_utf8(result.stdout)
            .unwrap()
            .contains("replacement")
    );
    let result = laser(&["query", "context", &format!("{}:update", path.display())]);
    let query = record(&result);
    for name in ["fetch", "replacement"] {
        assert!(
            array(&query, "interfaces")
                .iter()
                .any(|i| text(i, "name") == name)
        );
    }
}

#[test]
fn context_interfaces_keep_checked_effects_beside_source_signatures() {
    let dir = Temp::new();
    let path = dir.file("effects.lsr", "fn decode(s: string) -> List<i53> { [s.scalar_len() as i53] }\nfn target(s: string) -> List<i53> { decode(s) }\n");
    let result = laser(&["query", "context", &format!("{}:target", path.display())]);
    assert!(result.status.success(), "{result:?}");
    let query = record(&result);
    let interface = array(&query, "interfaces")
        .iter()
        .find(|i| text(i, "name") == "decode")
        .unwrap();
    assert!(
        text(interface, "signature").contains("alloc"),
        "{interface:?}"
    );
    assert!(!text(interface, "source_signature").contains("alloc"));
}

#[test]
fn formatter_preserves_trailing_binary_operator_continuations() {
    let dir = Temp::new();
    let path = dir.file(
        "continuation.lsr",
        "fn answer() -> i53 {\nlet total = 1 +\n2\ntotal\n}\n",
    );
    assert!(laser(&["fmt", path.to_str().unwrap()]).status.success());
    let source = std::fs::read_to_string(&path).unwrap();
    assert!(source.contains("1 +\n"), "{source}");
    assert!(
        laser(&["fmt", "--check", path.to_str().unwrap()])
            .status
            .success()
    );
    assert!(laser(&["check", path.to_str().unwrap()]).status.success());
}

#[test]
fn context_ranks_return_types_and_accounts_for_every_example() {
    let dir = Temp::new();
    let path = dir.file("examples.lsr", "fn target(s: string) -> string todo\nfn a(s: string) -> i53 { 1 }\nfn b(s: string) -> i53 { 2 }\nfn c(s: string) -> i53 { 3 }\nfn y(s: string) -> string { s }\nfn z(s: string) -> string { s }\n");
    let subject = format!("{}:target", path.display());
    let result = laser(&["query", "context", &subject, "--budget", "100000"]);
    let query = record(&result);
    let examples = array(&query, "examples");
    assert_eq!(examples.len(), 5);
    assert_eq!(text(&examples[0], "name"), "y");
    assert_eq!(text(&examples[1], "name"), "z");
    let result = laser(&["query", "context", &subject, "--budget", "500"]);
    let query = record(&result);
    let omitted = array(&query, "omitted")
        .iter()
        .filter_map(Json::as_str)
        .filter(|s| s.starts_with("examples["))
        .count();
    assert_eq!(array(&query, "examples").len() + omitted, 5);
}

#[test]
fn receiver_resource_obligations_are_emitted_only_for_resource_owners() {
    let dir = Temp::new();
    let path = dir.file("receivers.lsr", "value type Pair = { n: i53 }\nimpl Pair { fn consume(own self) -> i53 { self.n }\nfn len(self) -> i53 { self.n } }\nresource R { fn close(own self) }\nimpl R { fn close(own self) {}\nfn inspect(self) {} }\n");
    for (name, expected) in [
        ("Pair.consume", None),
        ("Pair.len", None),
        ("R.close", Some("close or transfer before scope exit")),
        ("R.inspect", Some("caller retains close obligation")),
    ] {
        let result = laser(&["query", "access", &format!("{}:{name}", path.display())]);
        assert!(result.status.success(), "{result:?}");
        let query = record(&result);
        let facts = array(&query, "items")[0].get("facts").unwrap();
        assert_eq!(
            facts.get("self_resource_obligation").and_then(Json::as_str),
            expected,
            "{facts:?}"
        );
    }
}

#[test]
fn refinement_why_programs_trap_then_succeed() {
    let output = laser(&["why", "E_REFINEMENT"]);
    let page = String::from_utf8(output.stdout).unwrap();
    let page = Json::parse(page.trim()).unwrap();
    let programs = text(&page, "text")
        .split("```laser\n")
        .skip(1)
        .map(|p| p.split("```").next().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(programs.len(), 2);
    let dir = Temp::new();
    for (program, exit) in programs.into_iter().zip([101, 0]) {
        let path = dir.file("why.lsr", program);
        let output = laser(&["run", path.to_str().unwrap()]);
        assert_eq!(output.status.code(), Some(exit), "{program}: {output:?}");
        if exit == 101 {
            assert!(
                String::from_utf8(output.stderr)
                    .unwrap()
                    .contains("E_REFINEMENT")
            );
        }
    }
}

#[test]
fn composition_interface_is_one_record_with_seven_facets_and_a_canonical_hash() {
    let dir = Temp::new();
    let path = dir.file(
        "api.lsr",
        r#"
#[id("answer-id")]
pub fn answer(read n: i53, own callback: fn(i53) -> i53 ! {} uses clock) -> i53 ! {} { n }
"#,
    );
    let subject = format!("{}:answer", path.display());
    let output = laser(&["query", "interface", &subject]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        output.stdout,
        laser(&["query", "interface", &subject]).stdout
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout).lines().count(), 1);
    let response = record(&output);
    let facets = response.get("facets").unwrap();
    let keys = facets
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, _)| k.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        keys,
        [
            "types_and_bounds",
            "effects",
            "requirements",
            "ownership_and_access",
            "callback_retention",
            "authority",
            "obligations"
        ]
    );
    let mut hash = laser_core::sha256::Sha256::new();
    // Hash the checker's length-delimited canonical facet order, independent of
    // the JSON renderer and source bodies.
    for (name, value) in facets.as_object().unwrap() {
        let value = value.as_str().unwrap();
        hash.update(format!("{name}:{}:{value}\n", value.len()).as_bytes());
    }
    assert_eq!(
        text(&response, "summary_hash"),
        format!("sha256:{}", hash.finish_hex())
    );
    assert_eq!(text(&response, "summary_status"), "complete");
    assert_eq!(text(&response, "hash_use"), "presentation");
    assert!(text(facets, "authority").contains("clock"));
    assert!(text(facets, "authority").contains("unknown: false"));
    assert!(text(facets, "types_and_bounds").contains("uses {clock}"));
    // The checker normalizes read on handle-free i53 to Default.
    assert!(text(facets, "ownership_and_access").contains("Default, Own"));
    assert_eq!(text(facets, "callback_retention"), "callback=retained");
    let context = record(&laser(&["query", "context", &subject]));
    assert_eq!(context.get("summary_hash"), response.get("summary_hash"));
    assert_eq!(context.get("pure"), Some(&Json::Bool(false)));
    assert_eq!(text(&context, "purity_origin"), "checker");
    let by_id = Command::new(env!("CARGO_BIN_EXE_laser"))
        .current_dir(&dir.0)
        .args(["query", "interface", "answer-id"])
        .output()
        .unwrap();
    assert!(by_id.status.success(), "{by_id:?}");
    assert_eq!(
        record(&by_id).get("summary_hash"),
        response.get("summary_hash")
    );
    let original = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, original.replace("{ n }", "{ 42 }")).unwrap();
    let body_edit = record(&laser(&["query", "interface", &subject]));
    assert_ne!(body_edit.get("revision"), response.get("revision"));
    assert_eq!(body_edit.get("summary_hash"), response.get("summary_hash"));
    std::fs::write(&path, original.replace("uses clock", "uses net")).unwrap();
    let bound_edit = record(&laser(&["query", "interface", &subject]));
    assert_ne!(bound_edit.get("summary_hash"), response.get("summary_hash"));
}

#[test]
fn composition_queries_keep_unknown_nested_function_authority_and_invalid_neighbors() {
    let dir = Temp::new();
    let path = dir.file(
        "api.lsr",
        r#"
pub value type Callbacks = { callback: fn(i53) -> i53 ! {} }
pub value type Nested = { callbacks: List<Callbacks> }
pub fn answer(n: i53) -> i53 ! {} { n }
fn broken() -> i53 { missing }
"#,
    );
    let capabilities = record(&laser(&["query", "capabilities", path.to_str().unwrap()]));
    for name in ["Callbacks", "Nested"] {
        assert!(
            array(&capabilities, "footprints")
                .iter()
                .any(|p| text(p, "name") == name && text(p, "footprint") == "unknown")
        );
    }
    let subject = format!("{}:Callbacks", path.display());
    let output = laser(&["query", "interface", &subject]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(&output.stdout).lines().count(), 1);
    let response = record(&output);
    assert_eq!(text(&response, "state"), "complete");
    assert!(text(response.get("facets").unwrap(), "authority").contains("unknown: true"));
    let answer = record(&laser(&[
        "query",
        "context",
        &format!("{}:answer", path.display()),
    ]));
    assert_eq!(answer.get("pure"), Some(&Json::Bool(true)));
    assert_eq!(text(&answer, "purity_origin"), "checker");
    assert!(array(&response, "diagnostics").is_empty());
}

#[test]
fn check_cli_completeness_matches_every_file_in_all_three_example_packages() {
    let mut failures = Vec::new();
    for package in ["subscription", "key_encoder", "data_module"] {
        let root = repo().join("examples").join(package);
        let mut sources = std::fs::read_dir(&root)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "lsr"))
            .collect::<Vec<_>>();
        sources.sort();
        let full = Command::new(env!("CARGO_BIN_EXE_laser"))
            .arg("check")
            .args(&sources)
            .output()
            .unwrap();
        let records = |output: &Output| {
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .map(|line| {
                    let mut value = Json::parse(line).unwrap();
                    if value.get("elapsed_ms").is_some() {
                        value.set("elapsed_ms", 0i64);
                    }
                    value
                })
                .collect::<Vec<_>>()
        };
        for file in &sources {
            let stubbed = laser(&["check", "--stub-bodies", file.to_str().unwrap()]);
            if !full.status.success()
                || full.status.code() != stubbed.status.code()
                || records(&full) != records(&stubbed)
            {
                failures.push(format!(
                    "{}: missing interface facet\nfull: {full:?}\nstubbed: {stubbed:?}",
                    file.display()
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn check_stub_bodies_removes_external_body_errors_and_keeps_local_errors() {
    let dir = Temp::new();
    // External bodies belong to this test only when it declares a Laser package.
    dir.file("package.json", r#"{"laser":{}}"#);
    let api = dir.file("api.lsr", "pub fn external() -> i53 ! {} { missing }\n");
    let caller = dir.file(
        "caller.lsr",
        "fn local() -> i53 { external() }\nfn bad() { other_missing() }\n",
    );
    let full = laser(&["check", api.to_str().unwrap(), caller.to_str().unwrap()]);
    let stubbed = laser(&["check", "--stub-bodies", caller.to_str().unwrap()]);
    let codes = |output: &Output| {
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(|line| Json::parse(line).unwrap())
            .filter(|r| text(r, "kind") == "diagnostic")
            .map(|r| text(&r, "message").to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(codes(&full).len(), 2, "{full:?}");
    assert_eq!(codes(&stubbed).len(), 1, "{stubbed:?}");
    assert!(codes(&stubbed)[0].contains("other_missing"));
    for args in [
        vec!["check", "--stub-bodies"],
        vec!["check", "--stub-bodies", dir.0.to_str().unwrap()],
        vec![
            "check",
            "--stub-bodies",
            api.to_str().unwrap(),
            caller.to_str().unwrap(),
        ],
    ] {
        assert_eq!(laser(&args).status.code(), Some(2));
    }
}

#[test]
fn composition_formatter_roundtrips_modes_origins_bounds_and_generated_declarations() {
    let dir = Temp::new();
    let path = dir.file(
        "syntax.lsr",
        r#"
#[id("cell")] object type Cell = { n: i53 }
#[id("packet")] pub value type Packet = { data: bytes, count: size, cell: Cell }
#[id("card")] pub value type Card = Packet.{ count, payload: data }
#[id("patch")] pub value type Edit = Packet.patch { count }
#[id("origin")] fn origin(packet: Packet) -> []u8 @packet ! {} { packet.data.view() }
#[id("inspect")] fn inspect(read packet: Packet) -> size ! {} { packet.count }
#[id("callback")] fn accept(own callback: fn(read Packet) -> size ! {io} uses clock, net) {}
"#,
    );
    assert_eq!(
        laser(&["fmt", "--check", path.to_str().unwrap()])
            .status
            .code(),
        Some(1)
    );
    let formatted = laser(&["fmt", path.to_str().unwrap()]);
    assert!(formatted.status.success(), "{formatted:?}");
    let source = std::fs::read_to_string(&path).unwrap();
    for spelling in [
        "Packet.{ count, payload: data }",
        "Packet.patch { count }",
        "read packet: Packet",
        "-> []u8 @packet",
        "uses clock, net",
    ] {
        assert!(source.contains(spelling), "{spelling}: {source}");
    }
    assert!(
        laser(&["fmt", "--check", path.to_str().unwrap()])
            .status
            .success()
    );
    let subject = format!("{}:Card", path.display());
    let expanded = laser(&["query", "expand", &subject]);
    assert!(expanded.status.success(), "{expanded:?}");
    let response = record(&expanded);
    assert_eq!(text(&response, "status"), "complete");
    let sources = array(&response, "items")
        .iter()
        .map(|i| text(i, "source"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(sources.contains("type Card"), "{sources}");
    assert!(sources.contains("fn from"), "{sources}");
    assert!(sources.contains("payload: x.data"), "{sources}");
}

// @ref LLP 0001.019#2-read-only-access-a-read-mode-enforced-by-what-the-scope-touched — check the real warning producer as well as the formatter consumer
#[test]
fn composition_redundant_read_formats_to_the_checked_corpus_source() {
    let dir = Temp::new();
    let canonical =
        std::fs::read_to_string(repo().join("tests/conformance/read/redundant.lsr")).unwrap();
    assert!(canonical.contains("identity(n: i53)"));
    let path = dir.file(
        "read.lsr",
        &canonical.replace("identity(n: i53)", "identity(read n: i53)"),
    );
    let checked = laser(&["check", path.to_str().unwrap()]);
    assert!(checked.status.success(), "{checked:?}");
    let diagnostic = String::from_utf8(checked.stdout)
        .unwrap()
        .lines()
        .map(|l| Json::parse(l).unwrap())
        .find(|r| text(r, "code") == "W_READ_REDUNDANT")
        .unwrap();
    assert_eq!(text(&diagnostic, "severity"), "warning");
    assert_ne!(diagnostic.get("rewrite"), Some(&Json::Null));
    assert!(laser(&["fmt", path.to_str().unwrap()]).status.success());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), canonical);
    assert!(
        laser(&["fmt", "--check", path.to_str().unwrap()])
            .status
            .success()
    );
    let checked = laser(&["check", path.to_str().unwrap()]);
    assert!(checked.status.success());
    assert!(!String::from_utf8_lossy(&checked.stdout).contains("W_READ_REDUNDANT"));
}

#[test]
fn composition_corpus_queries_show_generated_shapes_and_receiver_authority() {
    let mut failures = Vec::new();
    for (file, item, expected) in [
        (
            "shapes/projection.lsr",
            "ArticleCard",
            vec![
                "impl From<Article>",
                "author: AuthorCard.from(x.author)",
                "count: x.hits",
            ],
        ),
        (
            "shapes/projection.lsr",
            "AuthorCard",
            vec!["impl From<Author>", "name: x.name"],
        ),
        (
            "shapes/projection.lsr",
            "Title",
            vec!["impl From<ArticleCard>", "title: x.title"],
        ),
        (
            "shapes/patch.lsr",
            "ArticleEdit",
            vec![
                "subtitle: Patch<Option<string>>",
                "fn apply(self, inout target: Article)",
                "null on Option = Set(None)",
            ],
        ),
        (
            "shapes/derived_from.lsr",
            "DataError",
            vec![
                "impl From<NetError>",
                "DataError.Net(x)",
                "impl From<JsonError>",
            ],
        ),
        (
            "interfaces/trait_adapter.lsr",
            "Probe.of",
            vec!["Probe.Fns", "uses clock", "sample: || x.sample()"],
        ),
    ] {
        let subject = format!(
            "{}:{item}",
            repo().join("tests/conformance").join(file).display()
        );
        let output = laser(&["query", "expand", &subject]);
        let expanded = record(&output);
        let sources = array(&expanded, "items")
            .iter()
            .map(|r| text(r, "source"))
            .collect::<Vec<_>>()
            .join("\n");
        if !output.status.success() || expected.iter().any(|e| !sources.contains(e)) {
            failures.push(format!(
                "{subject}: expected {expected:?}, got {sources}; {output:?}"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn composition_read_queries_report_purity_and_unknown_callback_footprints() {
    let path = repo().join("tests/conformance/read/inferred_receiver.lsr");
    for name in ["identity", "inspect", "State.get"] {
        let context = record(&laser(&[
            "query",
            "context",
            &format!("{}:{name}", path.display()),
        ]));
        assert_eq!(
            context.get("pure"),
            Some(&Json::Bool(true)),
            "{name}: {context:?}"
        );
        assert_eq!(text(&context, "purity_origin"), "checker");
    }
    let subject = format!("{}:inspect", path.display());
    let first = laser(&["query", "interface", &subject]);
    assert!(first.status.success());
    assert_eq!(
        first.stdout,
        laser(&["query", "interface", &subject]).stdout
    );
    assert!(
        text(
            record(&first).get("facets").unwrap(),
            "ownership_and_access"
        )
        .contains("Read")
    );
    let path = repo().join("tests/conformance/interfaces/unknown_callback.lsr");
    let capabilities = record(&laser(&["query", "capabilities", path.to_str().unwrap()]));
    for name in ["Callbacks", "Nested"] {
        assert!(
            array(&capabilities, "footprints")
                .iter()
                .any(|r| text(r, "name") == name && text(r, "footprint") == "unknown")
        );
    }
}

#[test]
fn composition_examples_execute_all_their_tests_and_preserve_the_old_client() {
    let mut failures = Vec::new();
    for (name, count) in [("data_module", 7), ("field_evolution", 4), ("worker", 4)] {
        let path = repo().join("examples").join(name);
        let output = laser(&["test", path.to_str().unwrap()]);
        let records = String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(|l| Json::parse(l).unwrap())
            .collect::<Vec<_>>();
        let summary = records
            .iter()
            .find(|r| text(r, "kind") == "summary")
            .unwrap();
        if !output.status.success() || summary.get("passed").and_then(Json::as_i64) != Some(count) {
            failures.push(format!("{name}: {output:?}"));
        }
    }
    // Reverse exactly the five declarations affected by adding bio. Persistence,
    // submit, UI shape, and the old client test are identical in both packages.
    let root = repo().join("examples/field_evolution");
    let source = std::fs::read_to_string(root.join("profile.lsr")).unwrap();
    let mut before = source.clone();
    for (from, to) in [
        ("  bio: Option<string>,\n", ""),
        (
            "PublicProfile = Profile.{ id, name, bio }",
            "PublicProfile = Profile.{ id, name }",
        ),
        (
            "ProfileEdit = Profile.patch { name, bio }",
            "ProfileEdit = Profile.patch { name }",
        ),
        (", bio: None", ""),
        (
            "  match profile.bio {\n    Some(bio) => {\n      if bio.scalar_len() > 80 as size {\n        return Some(\"bio exceeds 80 scalars\")\n      }\n    },\n    None => (),\n  }\n",
            "",
        ),
    ] {
        assert_eq!(
            before.matches(from).count(),
            1,
            "field-evolution baseline changed: {from}"
        );
        before = before.replace(from, to);
    }
    assert!(!before.contains("bio"));
    let legacy = std::fs::read_to_string(root.join("legacy.lsr")).unwrap();
    for source in [before, source] {
        let dir = Temp::new();
        dir.file("package.json", "{\"laser\":{}}");
        dir.file("profile.lsr", &source);
        dir.file("legacy.lsr", &legacy);
        let output = laser(&["test", dir.0.to_str().unwrap()]);
        if !output.status.success() {
            failures.push(format!("unchanged legacy client: {output:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn composition_child_falsifier_pins_parent_roots_and_reports_the_pending_io_gap() {
    let root = repo().join("tests/conformance/instances");
    let output = laser(&["test", root.join("fault_restart.lsr").to_str().unwrap()]);
    assert!(output.status.success(), "{output:?}");
    let records = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|l| Json::parse(l).unwrap())
        .collect::<Vec<_>>();
    let census = |label| records.iter().find(|r| text(r, "label") == label).unwrap();
    let before = census("parent-before-fault");
    let after = census("parent-after-fault");
    // Temporary result cells change collectable counts, but no live parent root,
    // pending operation, or obligation may change across the fault.
    for key in [
        "live",
        "reachable",
        "unreachable_cycles",
        "unreachable_cycle_objects",
        "pending_ops",
        "pending_retained",
        "root_sets",
    ] {
        assert_eq!(before.get(key), after.get(key), "{key}");
    }
    assert_eq!(after.get("reachable").and_then(Json::as_i64), Some(6));
    let actions = records
        .iter()
        .filter(|r| text(r, "kind") == "instance")
        .map(|r| text(r, "action"))
        .collect::<Vec<_>>();
    assert_eq!(
        actions,
        [
            "spawn", "call", "call", "fault", "call", "restart", "call", "close"
        ]
    );
    // This is an explicitly unverified acceptance input, never a passing
    // pending-I/O golden. If the handler contract changes, the owner should
    // promote it to runtime mode and verify broker retirement via instance_trace.
    let pending = root.join("pending_fault.lsr");
    assert!(
        std::fs::read_to_string(&pending)
            .unwrap()
            .contains("//! status: unverified")
    );
    let output = laser(&["check", pending.to_str().unwrap()]);
    let diagnostics = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|l| Json::parse(l).unwrap())
        .filter(|r| text(r, "kind") == "diagnostic")
        .collect::<Vec<_>>();
    assert_eq!(diagnostics.len(), 1, "{output:?}");
    assert_eq!(text(&diagnostics[0], "code"), "E_TYPE_MISMATCH");
    assert!(text(&diagnostics[0], "message").contains("found async fn"));
}

#[test]
fn composition_slice_subshares_the_original_backing_without_a_payload_copy() {
    use laser_core::{FileId, diag::Diagnostics};
    use laser_pilot::{
        session::{Session, checked_program},
        value::Value,
    };
    use laser_syntax::ast::{FnBody, ItemKind};
    use std::sync::Arc;
    let source = r#"
fn backing() -> (bytes, Slice, Slice) {
 let bytes = b"abcdef"
 let slice = Slice.new(bytes, 1, 4).unwrap()
 let sub = slice.sub(1, 2).unwrap()
 (bytes, slice, sub)
}
"#;
    let mut diagnostics = Diagnostics::new();
    let (file, _) = laser_syntax::parse_file(FileId(0), source, 0, &mut diagnostics);
    let tables = laser_sema::check_package(std::slice::from_ref(&file), &mut diagnostics);
    assert!(!diagnostics.has_errors(), "{:?}", diagnostics.items);
    let ItemKind::Fn(function) = &file.items[0].kind else {
        panic!("expected function")
    };
    let FnBody::Block(block) = &function.body else {
        panic!("expected body")
    };
    let mut session = Session::new();
    session
        .evaluate(
            checked_program(std::slice::from_ref(&file), &tables),
            block.clone(),
            &[],
            Some("slices".into()),
        )
        .unwrap();
    let Value::Tuple(values) = &session.world().roots["slices"] else {
        panic!("expected tuple")
    };
    let Value::Bytes(original) = &values[0] else {
        panic!("expected bytes")
    };
    for (value, range) in [(&values[1], (1, 4)), (&values[2], (2, 2))] {
        let Value::Slice {
            backing,
            start,
            len,
        } = value
        else {
            panic!("expected slice")
        };
        assert!(
            Arc::ptr_eq(original, backing),
            "sub-slicing copied the immutable backing"
        );
        assert_eq!((*start, *len), range);
        assert_eq!(backing.len(), 6, "a small slice retains the full backing");
    }
}
