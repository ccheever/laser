//! Semantic analysis over the shared AST, independent of the parser.
//! @ref LLP 0007#architecture — checked facts consumed by Pilot and queries
pub mod builtins;
mod builtins_data;
mod check;
mod constants;
mod copyable;
pub use copyable::is_copyable;
mod effects;
mod exhaustive;
mod infer;
mod items;
mod ownership;
mod patterns;
mod resolve;
mod schema;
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
