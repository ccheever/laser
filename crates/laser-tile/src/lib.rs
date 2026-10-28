//! Output-stationary tile IR, validation, and deterministic host reference.
//!
//! See `SEMANTICS.md` for the text grammar and numerical contract.

mod agreement;
mod envelope;
mod host;
mod interpret;
mod lower;
pub mod lowered;
mod model;
mod mpp;
mod msl;
mod numeric;
mod text;
mod validate;
mod wire;

pub use agreement::{
    Comparison, Envelope, compare_outputs, fp32_product_envelope, synthetic_buffers,
};
pub use envelope::comparison_envelopes;
pub use host::{
    DeviceBenchmark, DeviceRun, benchmark_device, build_driver, run_device,
    validate_device_bindings,
};
pub use interpret::{Buffer, Buffers, interpret};
pub use lower::lower;
pub use lowered::{LoweringOptions, ThreadgroupProgram};
pub use model::*;
pub use msl::print_msl;
pub use numeric::{Q4Block, bf16_to_f32, f16_to_f32, f32_to_bf16, f32_to_f16};
pub use text::{parse, print};
pub use validate::{Instance, instantiate};
pub use wire::{buffer_bytes, buffer_from_bytes};

#[cfg(test)]
mod device_tests;
#[cfg(test)]
mod tests;
