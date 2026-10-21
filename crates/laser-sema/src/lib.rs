//! Semantic analysis: name resolution, types, traits, effects, capabilities,
//! and ownership. Output is [`Tables`] keyed by `NodeId`, plus diagnostics.
//!
//! Every pass reports all of its independent failures and continues; an
//! error in one item never prevents checking the next. Constructs outside
//! the v0 subset are rejected with `E_UNSUPPORTED` naming the construct.
//! @ref LLP 0007#architecture — sema as a pipeline stage

pub mod builtins;
pub mod tables;
pub mod types;

pub use tables::{DefId, DefInfo, DefKind, ItemState, Res, Tables};
pub use types::Ty;

use laser_core::diag::Diagnostics;
use laser_syntax::ast::File;

/// Check one package's files. Lane 2 implements this; the signature is the
/// contract with the CLI and Pilot.
pub fn check_package(files: &[File], diags: &mut Diagnostics) -> Tables {
    let _ = (files, diags);
    todo!("lane 2: sema")
}
