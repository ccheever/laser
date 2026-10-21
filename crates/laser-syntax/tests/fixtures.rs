//! Fixture discovery stays live as other implementation lanes add their corpus.

use laser_core::{FileId, diag::Diagnostics};
use laser_syntax::{parse_file, print_file};
use std::path::{Path, PathBuf};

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
        let mut d = Diagnostics::new();
        let (ast, _) = parse_file(FileId(0), &source, 0, &mut d);
        if d.has_errors() {
            failures.push(format!("{}: {:?}", path.display(), d.items));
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
