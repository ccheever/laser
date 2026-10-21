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
    use laser_syntax::ast::{FnBody, ImplItem, Item, ItemKind, TraitItem};
    fn stub(item: &mut Item) {
        match &mut item.kind {
            ItemKind::Fn(f) => {
                if matches!(f.body, FnBody::Block(_)) {
                    f.body = FnBody::Todo(item.span);
                }
            }
            ItemKind::Impl(im) => {
                for m in &mut im.items {
                    if let ImplItem::Fn(i) = m {
                        stub(i);
                    }
                }
            }
            ItemKind::Trait(t) => {
                for m in &mut t.items {
                    if let TraitItem::Fn(i) = m {
                        stub(i);
                    }
                }
            }
            ItemKind::Resource(r) => {
                for i in &mut r.signatures {
                    stub(i);
                }
            }
            _ => {}
        }
    }
    let mut files = files.to_vec();
    for file in &mut files {
        if file.file != keep {
            for item in &mut file.items {
                stub(item);
            }
        }
    }
    check_package_with_paths(&files, paths, diags)
}
