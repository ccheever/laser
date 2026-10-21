//! Shared vocabulary for every Laser crate: source positions, diagnostics,
//! a JSON value with a writer and parser, SHA-256 for revision hashes, and
//! the identities that name items and nodes.
//!
//! This crate also holds the language's diagnostic divergence vocabulary.
//! Keep behavior small: every other crate imports it, so changes rebuild the world.
//! @ref LLP 0007#architecture — crate layout

pub mod diag;
pub mod divergence;
pub mod json;
pub mod sha256;
pub mod source;
pub mod span;

pub use diag::{Diagnostic, Related, Rewrite, RewriteEdit, Severity};
pub use json::Json;
pub use source::{SourceFile, SourceMap};
pub use span::{FileId, NodeId, Pos, Span};

/// Content hash of the inputs a result describes, rendered as `sha256:<hex>`.
/// Every command output names one so an agent can detect stale results.
/// @ref LLP 0001.003#1-the-laser-command — source revision on every result
pub fn revision_of(parts: &[&[u8]]) -> String {
    let mut h = sha256::Sha256::new();
    for p in parts {
        h.update(&(p.len() as u64).to_le_bytes());
        h.update(p);
    }
    format!("sha256:{}", h.finish_hex())
}
