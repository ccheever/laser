//! The interface completeness probe keeps source identities and spans intact.
use crate::{commands::Compilation, query_support as q};
use laser_core::{FileId, diag::Diagnostics};
use laser_syntax::ast::*;

// LANE-STUB: replace with sema's check_package_with_stubs when it lands.
// This adapter does real AST substitution; it does not check the original bodies
// and silently reuse their inferred facts, which would invalidate the probe.
pub(crate) fn check(c: &mut Compilation, keep: FileId) -> Result<(), String> {
    let mut files = c.files.clone();
    for file in &mut files {
        if file.file != keep {
            stub(&mut file.items);
        }
    }
    let mut diagnostics = Diagnostics::new();
    let tables = crate::backend::call("semantic checker", || {
        laser_sema::check_package_with_paths(&files, &c.module_paths, &mut diagnostics)
    })?;
    diagnostics.sort();
    c.check_diags = diagnostics;
    c.tables = Some(tables);
    Ok(())
}
fn stub(items: &mut [Item]) {
    for item in items {
        match &mut item.kind {
            ItemKind::Fn(f) => {
                if let FnBody::Block(body) = &f.body {
                    f.body = FnBody::Todo(body.span);
                }
            }
            ItemKind::Impl(i) => {
                for member in &mut i.items {
                    if let ImplItem::Fn(i) | ImplItem::Type(i) = member {
                        stub(std::slice::from_mut(i));
                    }
                }
            }
            ItemKind::Trait(t) => {
                for member in &mut t.items {
                    if let TraitItem::Fn(i) | TraitItem::Type(i) = member {
                        stub(std::slice::from_mut(i));
                    }
                }
            }
            ItemKind::Resource(r) => stub(&mut r.signatures),
            _ => (),
        }
    }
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
