//! The interface completeness probe keeps source identities and spans intact.
use crate::{commands::Compilation, query_support as q};
use laser_core::{FileId, diag::Diagnostics};

pub(crate) fn check(c: &mut Compilation, keep: FileId) -> Result<(), String> {
    let mut diagnostics = Diagnostics::new();
    let tables =
        laser_sema::check_package_with_stubs(&c.files, keep, &c.module_paths, &mut diagnostics);
    diagnostics.sort();
    crate::commands::suppress_parse_cascades(&mut c.parse_diags, &mut diagnostics);
    c.check_diags = diagnostics;
    c.tables = Some(tables);
    Ok(())
}
pub(crate) fn load(file: &str) -> Result<Compilation, String> {
    if !std::path::Path::new(file).is_file() || !file.ends_with(".lsr") {
        return Err("check --stub-bodies requires one .lsr file".into());
    }
    let mut c = q::load_file_package(file)?;
    let canonical = std::fs::canonicalize(file).map_err(|e| e.to_string())?;
    let index = c
        .inputs
        .canonical_paths
        .iter()
        .position(|p| p == &canonical)
        .ok_or("stub-bodies file is outside its source package")?;
    let keep = c.inputs.sources.files()[index].id;
    check(&mut c, keep)?;
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completeness_probe_reports_every_package_file_difference() {
        // @ref LLP 0001.019#4-reusable-interfaces-seven-facets-hashed-with-authority-on-function-types — compare callers after removing every non-local body
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut failures = Vec::new();
        for package in ["subscription", "key_encoder", "data_module"] {
            let paths = q::source_paths(&root.join("examples").join(package), true).unwrap();
            let baseline = Compilation::load(&paths, true).unwrap();
            for source in baseline.inputs.sources.files() {
                let mut c = Compilation::load(&paths, false).unwrap();
                check(&mut c, source.id).unwrap();
                let diagnostics = |c: &Compilation| {
                    c.parse_diags
                        .items
                        .iter()
                        .chain(&c.check_diags.items)
                        .filter(|d| d.span.file == source.id)
                        .map(|d| d.to_json(&c.inputs.sources, &c.inputs.revision))
                        .collect::<Vec<_>>()
                };
                let original = diagnostics(&baseline);
                let stubbed = diagnostics(&c);
                if original != stubbed {
                    failures.push(format!(
                        "{}: missing interface facet\nfull: {original:?}\nstubbed: {stubbed:?}",
                        source.path
                    ));
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
