//! Fixture discovery stays live as other implementation lanes add their corpus.

use laser_core::{FileId, SourceMap, diag::Diagnostics};
use laser_syntax as syntax;
use laser_syntax::{parse_file, print_file, print_file_with_source};
#[path = "support/formatter.rs"]
mod formatter;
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
    collect(&root.join("std"), &mut files);
    collect(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"),
        &mut files,
    );
    let mut failures = Vec::new();
    for path in files {
        let source = std::fs::read_to_string(&path).unwrap();
        let mut d = Diagnostics::new();
        let (ast, _) = parse_file(FileId(0), &source, 0, &mut d);
        let expected = expected_syntax_errors(&source);
        if !expected.is_empty() {
            if let Some(mismatch) = syntax_mismatch(&source, &expected, &d) {
                failures.push(format!("{}: {mismatch}", path.display()));
            }
            continue;
        }
        if d.has_errors() {
            failures.push(format!("{}: {:?}", path.display(), d.items));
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
        let commented = print_file_with_source(&ast, &source);
        if source.contains("//") {
            formatter::assert_preserved(&source, &commented);
            let mut generated = ast.clone();
            laser_syntax::assign_ids(&mut generated, "fixture.lsr");
            laser_syntax::assign_forms(&mut generated);
            formatter::assert_preserved(&source, &print_file_with_source(&generated, &source));
        }
        let mut commented_d = Diagnostics::new();
        let (again, _) = parse_file(FileId(0), &commented, 0, &mut commented_d);
        if commented_d.has_errors() || print_file_with_source(&again, &commented) != commented {
            failures.push(format!(
                "{}: source-trivia round-trip mismatch: {:?}",
                path.display(),
                commented_d.items
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn expected_syntax_errors(source: &str) -> Vec<&str> {
    source
        .lines()
        .take_while(|line| line.starts_with("//!"))
        .filter_map(|line| line.strip_prefix("//! expect:"))
        .flat_map(|line| line.split(" error ").skip(1))
        .map(|error| error.split(' ').next().unwrap_or(""))
        .filter(|error| SYNTAX_CODES.contains(&error.split('@').next().unwrap()))
        .collect()
}

fn syntax_mismatch(source: &str, expected: &[&str], diagnostics: &Diagnostics) -> Option<String> {
    // @ref LLP 0001.003#21-the-diagnostic-record — fixture locations are one-based scalar positions.
    let mut sources = SourceMap::new();
    let file = sources.add("fixture.lsr", source);
    let got = diagnostics
        .items
        .iter()
        .filter(|d| d.is_error())
        .collect::<Vec<_>>();
    let locations = got
        .iter()
        .map(|d| {
            let pos = sources.pos(file, d.span.start);
            format!("{}@{}:{}", d.code, pos.line, pos.col)
        })
        .collect::<Vec<_>>();
    let matches = expected.len() == got.len()
        && expected
            .iter()
            .zip(&got)
            .zip(&locations)
            .all(|((expected, d), located)| {
                if expected.contains('@') {
                    *expected == located
                } else {
                    *expected == d.code
                }
            });
    (!matches).then(|| format!("expected syntax errors {expected:?}, got {locations:?}"))
}

#[test]
fn negative_fixture_positions_are_checked() {
    let source = "//! expect: error E_UNEXPECTED_TOKEN@2:8\nfn bad(123) {}";
    let mut diagnostics = Diagnostics::new();
    parse_file(FileId(0), source, 0, &mut diagnostics);
    assert!(syntax_mismatch(source, &expected_syntax_errors(source), &diagnostics).is_none());
    assert!(syntax_mismatch(source, &["E_UNEXPECTED_TOKEN"], &diagnostics).is_none());
    for wrong in ["E_UNEXPECTED_TOKEN@1:8", "E_UNEXPECTED_TOKEN@2:9"] {
        assert!(
            syntax_mismatch(source, &[wrong], &diagnostics).is_some(),
            "accepted {wrong}"
        );
    }
}

#[test]
fn negative_fixture_positions_count_unicode_scalars() {
    let source = "//! expect: error E_UNEXPECTED_TOKEN@2:17 error E_UNEXPECTED_TOKEN@3:8\nconst X = \"λ\" + )\nfn bad(123) {}";
    let mut diagnostics = Diagnostics::new();
    parse_file(FileId(0), source, 0, &mut diagnostics);
    assert!(syntax_mismatch(source, &expected_syntax_errors(source), &diagnostics).is_none());
    assert!(
        syntax_mismatch(
            source,
            &["E_UNEXPECTED_TOKEN@2:18", "E_UNEXPECTED_TOKEN@3:8"],
            &diagnostics
        )
        .is_some()
    );
}
