//! Explicit batch-one decode graph and six-dispatch fusion plan.
// @ref LLP 0010#575-the-bar — compiler output, resident plan, and reference agreement.
pub use crate::layer_plan::{Binding, Dispatch, HostPlan, Resident, Span, check_plan};
pub use crate::layer_reference::{interpret_layer, read_fixture, reference_ops};
use crate::*;

pub const H: usize = 2048;
pub const F: usize = 8192;
pub const CAPACITY: usize = 1024;
pub const LEN: usize = 1023;

/// Named reference operations. Intermediate names define the graph explicitly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    Norm {
        input: String,
        gain: String,
        output: String,
    },
    Gemv {
        weights: String,
        input: String,
        output: String,
        rows: usize,
        k: usize,
    },
    RopeAppend {
        input: String,
        query: String,
        keys: String,
        values: String,
        trig: String,
        len: usize,
    },
    Attend {
        query: String,
        keys: String,
        values: String,
        output: String,
    },
    Residual {
        input: String,
        residual: String,
        output: String,
    },
    SiluMultiply {
        input: String,
        output: String,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Schedule {
    pub qkv_threads: usize,
    pub gate_threads: usize,
    pub residual_threads: usize,
    pub attention_threads: usize,
    pub splits: usize,
}
impl Default for Schedule {
    fn default() -> Self {
        Self {
            qkv_threads: 512,
            gate_threads: 512,
            residual_threads: 128,
            attention_threads: 256,
            splits: 8,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Prefill(crate::prefill::Stage),
    NormQkv,
    AttentionSplit,
    AttentionCombine,
    OutputResidual,
    NormGateUp,
    DownResidual,
}

pub fn lower(ops: &[Op], schedule: Schedule) -> Result<HostPlan> {
    if ops != reference_ops() {
        return Err(Diagnostic::new(
            "E_LAYER_GRAPH",
            "this fusion schedule requires the declared decode graph",
        ));
    }
    crate::layer_plan::build(schedule)
}
pub(crate) fn attention_instance(s: Schedule) -> Result<Instance> {
    instantiate(
        &parse(include_str!("../examples/attend_decode.tile"))?,
        &[
            ("L".into(), CAPACITY as i64),
            ("SPLITS".into(), s.splits as i64),
            ("D".into(), 64),
        ]
        .into(),
    )
}
pub(crate) fn attention_options(s: Schedule) -> LoweringOptions {
    LoweringOptions {
        threads_per_threadgroup: s.attention_threads,
        matmul: crate::lowered::MatmulLowering::Scalar,
    }
}

pub use crate::layer_envelope::{Agreement, compare_layer};
pub use crate::layer_host::{build_driver, export, run_device};
