//! The builtin library: types and function signatures declared on the Rust
//! side so the checker does not depend on parsing a prelude first. The
//! intended end state is `std/prelude.lsr` with `#[builtin]`/`#[intrinsic]`
//! items and a test that the two agree. Lane 2 fills this.
//! @ref LLP 0007#summary — library decision

use crate::tables::Tables;

/// Register every builtin type and function into fresh tables and return
/// the root module's def.
pub fn register(tables: &mut Tables) -> crate::tables::DefId {
    let _ = tables;
    todo!("lane 2: builtin table")
}
