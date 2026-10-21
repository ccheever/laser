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
    assert_eq!(entries.len(), 30);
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
