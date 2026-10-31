// [inferred] Read-only use of the generic closure checker; no lexer ABI claim.
use laser_core::{SourceMap, diag::Diagnostics};
use laser_native::fragment;
use std::{fs, path::PathBuf};
fn main() -> Result<(), String> {
    let package = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../arm-c");
    let mut paths: Vec<_> = fs::read_dir(package)
        .map_err(|e| e.to_string())?
        .map(|p| p.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "lsr"))
        .collect();
    paths.sort();
    let (mut sources, mut diagnostics, mut files, mut next) =
        (SourceMap::new(), Diagnostics::new(), vec![], 0);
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
    let checked = fragment::check(&files, &tables, "decomp").map_err(|e| format!("{e:?}"))?;
    let snapshot = checked
        .print(
            &sources,
            fragment::Provenance {
                source: "unverified-decomp-s0",
                semantics: "repository-fragment-v1",
                relation: "lexer-only-no-decomp-entry-contract",
            },
        )
        .map_err(|e| format!("{e:?}"))?;
    println!(
        "PASS decomp: {} checked/printed functions; outside: {}; Program.entry remains lexer-shaped, no decompressor lowering/proof",
        snapshot.functions,
        snapshot.outside.join(", ")
    );
    Ok(())
}
