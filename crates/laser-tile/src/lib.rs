//! Output-stationary tile IR, validation, and deterministic host reference.
//!
//! See `SEMANTICS.md` for the text grammar and numerical contract.

mod agreement;
pub mod attention;
mod attention_check;
mod attention_envelope;
mod attention_host;
pub mod attention_lower;
mod attention_msl;
pub mod check;
mod check_affine;
mod check_pattern;
pub mod collective;
mod collective_mpp;
mod envelope;
pub mod gemv;
mod gemv_check;
mod gemv_envelope;
pub mod gemv_ir;
#[cfg(test)]
mod gemv_tests;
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
pub mod tune;
mod tune_device;
mod tune_io;
mod tune_lock;
mod tune_process;
mod tune_replay;
#[cfg(test)]
mod tune_review_tests;
mod tune_reference;
#[cfg(test)]
mod tune_tests;

pub use agreement::{
    Comparison, Envelope, compare_outputs, fp32_product_envelope, synthetic_buffers,
};
pub use check::{CheckLimits, CheckReport, check, check_with_limits};
pub use envelope::comparison_envelopes;
pub use host::{
    DeviceBenchmark, DeviceRun, benchmark_device, build_driver, run_device,
    run_device_debug_unchecked, validate_device_bindings,
};
pub use interpret::{Buffer, Buffers, interpret};
pub use lower::lower;
pub use lowered::{LoweringOptions, ThreadgroupProgram};
pub use model::*;
pub use msl::{emit, print_msl, print_msl_debug_unchecked};
pub use numeric::{Q4Block, bf16_to_f32, f16_to_f32, f32_to_bf16, f32_to_f16};
pub use text::{parse, print};
pub use validate::{Instance, instantiate};
pub use wire::{buffer_bytes, buffer_from_bytes};

#[cfg(test)]
mod device_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod mpp_envelope_tests;

#[cfg(test)]
mod attention_tests;

#[cfg(test)]
mod attention_fixture;

pub mod layer;
pub mod layer_ir;
mod layer_check;
mod layer_msl;
mod layer_lower;
mod layer_plan;
mod layer_reference;
mod layer_envelope;
mod layer_host;
#[cfg(test)]
mod layer_tests;
#[cfg(test)]
mod layer_fixture;

pub mod prefill;
pub mod prefill_ir;
mod prefill_check;
mod prefill_msl;
mod prefill_lower;
mod prefill_plan;
mod prefill_reference;
mod prefill_envelope;
#[cfg(test)]
mod prefill_tests;

mod prefill_attention;
