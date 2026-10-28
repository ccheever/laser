//! Output-stationary tile IR, validation, and deterministic host reference.
//!
//! See `SEMANTICS.md` for the text grammar and numerical contract.

mod interpret;
mod model;
mod numeric;
mod text;
mod validate;

pub use interpret::{Buffer, Buffers, interpret};
pub use model::*;
pub use numeric::{Q4Block, bf16_to_f32, f16_to_f32, f32_to_bf16, f32_to_f16};
pub use text::{parse, print};
pub use validate::{Instance, instantiate};

#[cfg(test)]
mod tests;
