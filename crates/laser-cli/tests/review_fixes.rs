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
