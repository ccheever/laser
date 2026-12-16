// Compile a second cdylib using the same macro invocation. Its Session,
// encoder, decoder and export guards are the vendored K implementation.
#[path="adapter/lib.rs"]
mod adapter;
use adapter::Letters;
exact_logic_abi::export!(Letters, Letters);
