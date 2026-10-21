//! Semantic analysis over the shared AST, independent of the parser.
//! @ref LLP 0007#architecture — checked facts consumed by Pilot and queries
pub mod builtins;
mod builtins_data;
mod check;
mod constants;
mod copyable;
pub use copyable::is_copyable;
mod adapters;
mod effects;
mod exhaustive;
mod infer;
mod items;
mod ownership;
mod patterns;
mod resolve;
mod schema;
mod shapes;
pub mod tables;
#[cfg(test)]
mod tests;
pub mod types;
use laser_core::{FileId, diag::Diagnostics};
use laser_syntax::ast::File;
pub use tables::{DefId, DefInfo, DefKind, ItemState, Res, Tables};
pub use types::Ty;

/// Files passed without paths belong to one module. Use the path-aware entry
/// point when the package contains multiple directory modules.
pub fn check_package(files: &[File], diags: &mut Diagnostics) -> Tables {
    check_package_with_paths(files, &[], diags)
}
/// Paths are package-relative source paths; module identity is their directory.
/// Missing paths place the corresponding file in the package root.
pub fn check_package_with_paths(
    files: &[File],
    paths: &[(FileId, String)],
    diags: &mut Diagnostics,
) -> Tables {
    check::Checker::new(diags).package(files, paths)
}

/// Check the same declarations with all function bodies outside `keep` replaced by
/// holes. Compare diagnostics in `keep`; item completeness intentionally changes.
/// This is the operational interface-summary probe, not a cache implementation.
// @ref LLP 0001.019#4-reusable-interfaces-seven-facets-hashed-with-authority-on-function-types — completeness is tested, not assumed
pub fn check_package_with_stubs(
    files: &[File],
    keep: FileId,
    paths: &[(FileId, String)],
    diags: &mut Diagnostics,
) -> Tables {
    use laser_syntax::ast::{FnBody, ImplItem, Item, ItemKind, ParamMode, TraitItem};
    use std::collections::HashSet;
    // Finalize inferred declaration access before removing its source body. This
    // prepass exports receiver modes only; caller body checking still uses holes.
    let mut declaration_diags = Diagnostics::new();
    let declarations = check::Checker::new(&mut declaration_diags).read_declarations(files, paths);
    let inferred = declarations
        .inferred_read_self
        .iter()
        .filter_map(|d| declarations.def(*d).node)
        .collect::<HashSet<_>>();
    fn stub(item: &mut Item, inferred: &HashSet<laser_core::NodeId>) {
        match &mut item.kind {
            ItemKind::Fn(f) => {
                if inferred.contains(&item.id) {
                    if let Some(receiver) = &mut f.self_param {
                        receiver.mode = ParamMode::Read;
                    }
                }
                if matches!(f.body, FnBody::Block(_)) {
                    f.body = FnBody::Todo(item.span);
                }
            }
            ItemKind::Impl(im) => {
                for m in &mut im.items {
                    if let ImplItem::Fn(i) = m {
                        stub(i, inferred);
                    }
                }
            }
            ItemKind::Trait(t) => {
                for m in &mut t.items {
                    if let TraitItem::Fn(i) = m {
                        stub(i, inferred);
                    }
                }
            }
            ItemKind::Resource(r) => {
                for i in &mut r.signatures {
                    stub(i, inferred);
                }
            }
            _ => {}
        }
    }
    let mut files = files.to_vec();
    for file in &mut files {
        if file.file != keep {
            for item in &mut file.items {
                stub(item, &inferred);
            }
        }
    }
    let mut tables = check_package_with_paths(&files, paths, diags);
    for (n, info) in tables.defs.iter().enumerate() {
        if info.node.is_some_and(|n| inferred.contains(&n)) {
            tables.inferred_read_self.insert(DefId(n as u32));
        }
    }
    tables
}
