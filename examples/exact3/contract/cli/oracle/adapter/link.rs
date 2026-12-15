// Compile generated bindings in their own crate. The Contract library
// continues to forbid unsafe code.
#[path = "abi/excerpt.rs"]
mod excerpt;
#[path = "abi/cap.rs"]
mod cap;
#[path = "abi/diff.rs"]
mod diff;
pub use cap::cli_cap_diagnostics;
pub use diff::cli_unified;
pub use excerpt::{cli_excerpt, cli_quoted};
