//! Fixture discovery stays live as other implementation lanes add their corpus.

use laser_core::{FileId, diag::Diagnostics};
use laser_syntax::{parse_file, print_file};
use std::path::{Path, PathBuf};

/// Codes the parser itself emits; fixtures expecting one of these are
/// negative syntax fixtures rather than round-trip cases.
const SYNTAX_CODES: &[&str] = &[
    "E_UNEXPECTED_CHARACTER",
    "E_UNTERMINATED_STRING",
    "E_BAD_ESCAPE",
    "E_LONE_SURROGATE",
    "E_BAD_LITERAL",
    "E_UNEXPECTED_TOKEN",
    "E_UNEXPECTED_EOF",
    "E_PROFILE_NOT_FIRST",
];

fn collect(dir: &Path, files: &mut Vec<PathBuf>) {
    if !dir.exists() {
        return;
    }
    let mut entries = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>();
    entries.sort();
    for entry in entries {
        if entry.is_dir() {
            collect(&entry, files);
        } else if entry.extension().is_some_and(|ext| ext == "lsr") {
            files.push(entry);
        }
    }
}

#[test]
fn conformance_and_examples_roundtrip() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    collect(&root.join("tests/conformance"), &mut files);
    collect(&root.join("examples"), &mut files);
    let mut failures = Vec::new();
    for path in files {
        let source = std::fs::read_to_string(&path).unwrap();
        // A fixture whose header expects a lexical or syntax error must
        // produce exactly that code; every other fixture must parse cleanly.
        // @ref LLP 0007#acceptance-list — item 3, every negative fixture emits its code
        let expected_syntax_errors: Vec<&str> = source
            .lines()
            .take_while(|l| l.starts_with("//!"))
            .filter_map(|l| l.strip_prefix("//! expect:"))
            .flat_map(|l| l.split(" error ").skip(1))
            .map(|code| code.split(['@', ' ']).next().unwrap_or(""))
            .filter(|code| SYNTAX_CODES.contains(code))
            .collect();
        let mut d = Diagnostics::new();
        let (ast, _) = parse_file(FileId(0), &source, 0, &mut d);
        let got: Vec<&str> = d
            .items
            .iter()
            .filter(|x| x.is_error())
            .map(|x| x.code)
            .collect();
        if expected_syntax_errors.is_empty() {
            if d.has_errors() {
                failures.push(format!("{}: {:?}", path.display(), d.items));
            }
        } else if got != expected_syntax_errors {
            failures.push(format!(
                "{}: expected syntax errors {:?}, got {:?}",
                path.display(),
                expected_syntax_errors,
                got
            ));
            continue;
        } else {
            continue;
        }
        let printed = print_file(&ast);
        let mut again_d = Diagnostics::new();
        let (again, _) = parse_file(FileId(0), &printed, 0, &mut again_d);
        if again_d.has_errors() || print_file(&again) != printed {
            failures.push(format!(
                "{}: round-trip mismatch: {:?}",
                path.display(),
                again_d.items
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
