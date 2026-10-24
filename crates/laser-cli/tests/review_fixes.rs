use laser_core::Json;
use std::{
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "laser-cli-review-{}-{}",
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
    fn laser(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn records(output: &Output) -> Vec<Json> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| Json::parse(line).unwrap())
        .collect()
}
fn query(output: &Output) -> Json {
    records(output)
        .into_iter()
        .find(|r| text(r, "kind") == "query")
        .unwrap_or_else(|| panic!("{output:?}"))
}
fn text<'a>(r: &'a Json, key: &str) -> &'a str {
    r.get(key).and_then(Json::as_str).unwrap_or("")
}

#[test]
fn formatter_preserves_repro_comments_and_is_idempotent() {
    let dir = Temp::new();
    let source = include_str!("../../../tests/conformance/lexical/repro_fmt.lsr");
    let path = dir.file("repro_fmt.lsr", source);
    let output = dir.laser(&["fmt", "repro_fmt.lsr"]);
    assert!(output.status.success(), "{output:?}");
    let first = std::fs::read_to_string(&path).unwrap();
    assert!(
        // The comment precedes the item's attribute lines, generated id included.
        first.contains("// A leading comment about the module.\n#[id(\"") && first.contains("\nfn decode"),
        "{first}"
    );
    assert!(
        first.contains(
            "  // Restore the sign: the first byte had its high bit flipped.\n  let high = n ^ 128"
        ),
        "{first}"
    );
    assert!(first.contains("  high // trailing comment\n"), "{first}");
    for line in source
        .lines()
        .filter(|line| line.trim_start().starts_with("//"))
    {
        assert_eq!(first.matches(line.trim()).count(), 1, "{first}");
    }
    let check = dir.laser(&["fmt", "--check", "repro_fmt.lsr"]);
    assert!(check.status.success(), "{check:?}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), first);
    let output = dir.laser(&["fmt", "repro_fmt.lsr"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), first);
    let output = dir.laser(&["fmt", "--package", "repro_fmt.lsr"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        std::fs::read_to_string(dir.0.join("repro_fmt/repro_fmt.lsr")).unwrap(),
        first
    );
}

#[test]
#[cfg(unix)]
fn pilot_cli_preserves_non_utf8_program_arguments_without_panicking() {
    use std::os::unix::ffi::OsStringExt;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (fixture, status, stdout) in [("arguments", 101, ""), ("arguments_unused", 0, "ok")] {
        for bytes in [vec![255], vec![0xc3]] {
            let output = Command::new(env!("CARGO_BIN_EXE_laser"))
                .arg("run")
                .arg(root.join(format!("tests/native/{fixture}.lsr")))
                .arg("--")
                .arg(std::ffi::OsString::from_vec(bytes))
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(status));
            assert_eq!(output.stdout, stdout.as_bytes());
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(!stderr.contains("panicked"), "{stderr}");
            if status == 101 {
                assert!(stderr.contains("E_CONVERSION_FAILED"), "{stderr}");
            }
        }
    }
}

#[test]
fn formatter_preserves_comments_when_removing_redundant_read() {
    let dir = Temp::new();
    let path = dir.file(
        "mode.lsr",
        "fn f(read // mode explanation\n x: i53) -> i53 { x }\n",
    );
    let output = dir.laser(&["fmt", "mode.lsr"]);
    assert!(output.status.success(), "{output:?}");
    let first = std::fs::read_to_string(&path).unwrap();
    assert_eq!(first.matches("// mode explanation").count(), 1, "{first}");
    assert!(!first.contains("read "), "{first}");
    let output = dir.laser(&["fmt", "--check", "mode.lsr"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), first);
}

#[test]
fn function_type_queries_preserve_modes_and_optional_authority() {
    let dir = Temp::new();
    for bound in ["", " uses {}", " uses clock, net"] {
        dir.file(
            "api.lsr",
            &format!("object type Cell = {{ n: i53 }}\nfn inspect(own callback: fn(read Cell, inout Cell, own bytes, Cell) -> i53 ! {{}}{bound}) {{}}\n"),
        );
        let output = dir.laser(&["query", "type", "api.lsr:2:26"]);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            text(&query(&output), "type"),
            format!("fn(read Cell, inout Cell, own bytes, Cell) -> i53 ! {{}}{bound}")
        );
    }
}

#[test]
fn expansion_subjects_prefer_exact_ids_before_synthetic_of_suffixes() {
    let dir = Temp::new();
    dir.file(
        "api.lsr",
        r#"
value type Article = { title: string }
#[id("card-id")] value type Card = Article.{ title }
#[id("card.of")] value type Literal = Article.{ title }
#[id("shadow")] value type Base = Article.{ title }
#[id("shadow.of")] value type Exact = Article.{ title }
"#,
    );
    let mut failures = Vec::new();
    for (subject, expected) in [
        ("card-id.of", "Card"),
        ("card.of", "Literal"),
        ("shadow.of", "Exact"),
        ("api.lsr:Card.of", "Card"),
        ("card-id", "Card"),
    ] {
        let output = dir.laser(&["query", "expand", subject]);
        if !output.status.success() {
            failures.push(format!("{subject}: {output:?}"));
            continue;
        }
        let response = query(&output);
        let sources = response
            .get("items")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|r| text(r, "source"))
            .collect::<Vec<_>>()
            .join("\n");
        if text(&response, "name") != expected || !sources.contains(&format!("type {expected}")) {
            failures.push(format!("{subject}: {response:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    dir.file(
        "duplicate.lsr",
        "#[id(\"shadow.of\")] value type Duplicate = { n: i53 }",
    );
    let ambiguous = dir.laser(&["query", "expand", "shadow.of"]);
    assert_eq!(ambiguous.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&ambiguous.stdout).contains("matched 2 files"));
}

#[test]
fn explicitly_selected_negative_fixtures_are_standalone_compilations() {
    let dir = Temp::new();
    dir.file("package.json", r#"{"laser":{}}"#);
    dir.file("positive.lsr", "fn neighbor() { missing_neighbor() }\n");
    std::fs::create_dir(dir.0.join("negative")).unwrap();
    dir.file(
        "negative/unclosed.lsr",
        "fn unclosed() ! {alloc} { let scope = Scope.new() }\n",
    );
    dir.file(
        "negative/independent.lsr",
        "fn unrelated() { missing_fixture() }\n",
    );
    let output = dir.laser(&["check", "--stub-bodies", "negative/unclosed.lsr"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let diagnostics = records(&output)
        .into_iter()
        .filter(|r| text(r, "kind") == "diagnostic")
        .collect::<Vec<_>>();
    assert_eq!(diagnostics.len(), 1, "{output:?}");
    assert_eq!(text(&diagnostics[0], "code"), "E_RESOURCE_UNCLOSED");
    let queried = dir.laser(&["query", "type", "negative/unclosed.lsr:1:42"]);
    assert_eq!(queried.status.code(), Some(1), "{queried:?}");
    assert!(!String::from_utf8_lossy(&queried.stdout).contains("not in the package"));
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/subscription/negative/resource_unclosed.lsr");
    let real = dir.laser(&["check", "--stub-bodies", path.to_str().unwrap()]);
    assert_eq!(real.status.code(), Some(1), "{real:?}");
    assert!(
        records(&real)
            .iter()
            .any(|r| text(r, "code") == "E_RESOURCE_UNCLOSED"),
        "{real:?}"
    );
}

#[test]
fn composition_ledger_forms_are_checked_and_keep_the_adapter_impl_prerequisite() {
    let dir = Temp::new();
    let adapter = "trait Probe { fn sample(self) -> i53 ! {} }\nvalue type Service = { n: i53 }\nimpl Probe for Service { fn sample(self) -> i53 ! {} { self.n } }\nfn inspect() -> i53 { let probe = Probe.of(Service { n: 7 })\nprobe.sample() }\n";
    let mut failures = Vec::new();
    for (id, source) in [
        ("D011", adapter),
        (
            "D012",
            "value type Message = { n: i53 }\nfn at(r: Region) -> Message @r ! {alloc} { r.new(Message { n: 1 }) }",
        ),
        ("D013", adapter),
        (
            "D014",
            "#[derive(From)] enum Failure { Net(NetError), Decode(JsonError) }\nfn f() -> Result<(), NetError> { Err(NetError.Refused) }\nfn g() -> Result<(), Failure> { Ok(f()?) }",
        ),
        (
            "D031",
            "value type A = { field: i53, source: string }\nvalue type B = A.{ field, renamed: source }\nfn project(own a: A) -> B { B.from(a) }",
        ),
        ("D032", "fn header(p: bytes) -> []u8 @p { p.view() }"),
        ("D033", adapter),
        (
            "D034",
            "object type Graph = { n: i53 }\npub fn inspect(read x: Graph) -> i53 ! {} { x.n }",
        ),
    ] {
        let path = dir.file(&format!("{id}.lsr"), source);
        let output = dir.laser(&["check", path.to_str().unwrap()]);
        if !output.status.success() {
            failures.push(format!("{id}: {output:?}"));
        }
    }
    let ledger = query(&dir.laser(&["query", "divergences"]));
    let implementation = ledger
        .get("items")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .find(|r| text(r, "id") == "D013")
        .unwrap();
    if !text(implementation, "laser").contains("impl Trait for Type") {
        failures.push(format!(
            "D013 must retain the adapter's impl prerequisite: {implementation:?}"
        ));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn formatting_one_package_file_preserves_read_from_external_types() {
    for package in [false, true] {
        let dir = Temp::new();
        dir.file("package.json", r#"{"laser":{}}"#);
        let cell_source = "object type Cell = { n: i53 }\n";
        let cell = dir.file("cell.lsr", cell_source);
        let api = dir.file("api.lsr", "fn inspect(read cell: Cell) -> i53 ! {} { cell.n }\nfn identity(read n: i53) -> i53 { n }\n");
        let args = if package {
            vec!["fmt", "--package", "api.lsr"]
        } else {
            vec!["fmt", "api.lsr"]
        };
        let output = dir.laser(&args);
        assert!(output.status.success(), "{output:?}");
        let destination = if package {
            dir.0.join("api/api.lsr")
        } else {
            api
        };
        let formatted = std::fs::read_to_string(destination).unwrap();
        assert!(formatted.contains("read cell: Cell"), "{formatted}");
        assert!(!formatted.contains("read n: i53"), "{formatted}");
        assert_eq!(std::fs::read_to_string(cell).unwrap(), cell_source);
    }
}

#[test]
fn unresolved_read_parameters_never_offer_or_apply_redundant_read_edits() {
    for package in [false, true] {
        let dir = Temp::new();
        let source = "fn inspect(read cell: Missing) {}\nfn identity(read n: i53) -> i53 { n }\n";
        let api = dir.file("api.lsr", source);
        let checked = dir.laser(&["check", "api.lsr"]);
        assert!(
            !records(&checked)
                .iter()
                .any(|r| text(r, "code") == "W_READ_REDUNDANT"
                    && text(r, "message").contains("cell"))
        );
        let warnings = records(&checked)
            .iter()
            .filter(|r| text(r, "code") == "W_READ_REDUNDANT")
            .count();
        assert_eq!(warnings, 1, "{checked:?}");
        let args = if package {
            vec!["fmt", "--package", "api.lsr"]
        } else {
            vec!["fmt", "api.lsr"]
        };
        let output = dir.laser(&args);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(
            records(&output)
                .iter()
                .any(|r| text(r, "code") == "E_UNRESOLVED_NAME"),
            "{output:?}"
        );
        assert_eq!(std::fs::read_to_string(api).unwrap(), source);
        assert!(!dir.0.join("api").exists());
    }
}

#[cfg(unix)]
#[test]
fn package_tests_reject_linked_sources_and_directories_like_check() {
    for kind in ["source", "directory", "dangling"] {
        let dir = Temp::new();
        std::fs::create_dir(dir.0.join("pkg")).unwrap();
        std::fs::create_dir(dir.0.join("outside")).unwrap();
        dir.file("pkg/package.json", r#"{"laser":{}}"#);
        dir.file("pkg/good.lsr", "test \"good\" { assert true }\n");
        let source = dir.file("outside/bad.lsr", "test \"bad\" { assert false }\n");
        let (target, name) = match kind {
            "source" => (source, "linked.lsr"),
            "directory" => (dir.0.join("outside"), "linked_dir"),
            _ => (dir.0.join("missing.lsr"), "dangling.lsr"),
        };
        std::os::unix::fs::symlink(target, dir.0.join("pkg").join(name)).unwrap();
        for command in ["check", "test"] {
            let output = dir.laser(&[command, "pkg"]);
            assert_eq!(
                output.status.code(),
                Some(2),
                "{command}, {kind}: {output:?}"
            );
            assert!(
                String::from_utf8_lossy(&output.stdout)
                    .contains("symbolic links are not supported in source packages"),
                "{output:?}"
            );
        }
    }
}
