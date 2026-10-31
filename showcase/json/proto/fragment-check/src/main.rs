//! [inferred] Use the existing whole-closure checker without the lexer's CLI ABI.
//! No checker implementation or compiler source is copied or changed.
use laser_core::{SourceMap, diag::Diagnostics};
use laser_native::fragment;
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), String> {
    let package = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../stage2");
    let mut paths: Vec<_> = fs::read_dir(&package)
        .map_err(|e| e.to_string())?
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "lsr"))
        .collect();
    paths.sort();
    let mut sources = SourceMap::new();
    let mut files = vec![];
    let mut next = 0;
    let mut diagnostics = Diagnostics::new();
    for path in paths {
        let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let id = sources.add(path.display().to_string(), text.clone());
        let (file, end) = laser_syntax::parse_file(id, &text, next, &mut diagnostics);
        next = end;
        files.push(file);
    }
    let tables = laser_sema::check_package(&files, &mut diagnostics);
    if diagnostics.has_errors() {
        return Err(format!("{:?}", diagnostics.items));
    }
    let mut snapshots = vec![];
    for root in ["json_stage2", "json_string_scan", "json_index"] {
        let checked =
            fragment::check(&files, &tables, root).map_err(|d| format!("{root}: {d:?}"))?;
        let snapshot = checked
            .print(
                &sources,
                fragment::Provenance {
                    source: "unverified-json-prototype",
                    semantics: "repository-fragment-v1",
                    relation: "lexer-only-no-json-contract",
                },
            )
            .map_err(|d| format!("{root} printer: {d:?}"))?;
        println!(
            "PASS {root}: {} checked/printed functions; outside: {}",
            snapshot.functions,
            snapshot.outside.join(", ")
        );
        snapshots.push((root, snapshot));
    }
    // [inferred] Constructor terms are useful for inspecting the generic compiler.
    // Their Program.entry remains lexer-shaped: these are not a JSON contract/freeze.
    if let Some(destination) = env::args().nth(1) {
        let destination = PathBuf::from(destination);
        if destination.exists() {
            return Err("snapshot destination already exists".into());
        }
        for (root, snapshot) in snapshots {
            let dir = destination.join(root);
            fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            for (name, text) in snapshot.modules {
                fs::write(dir.join(name), text).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}
