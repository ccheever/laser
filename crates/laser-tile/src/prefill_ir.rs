//! Bounded named collectives. Every pointer is an explicit checked footprint.
use crate::lowered::{Expression as X, TensorRegion};
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PrefillInstruction {
    Flash {
        query: String,
        keys: String,
        values: String,
        output: String,
        query_offset: X,
        cache_offset: X,
        output_offset: X,
        token_start: X,
        scratch: [String; 6],
        zero: X,
    },
    RopeCache {
        raw: String,
        trig: String,
        query: String,
        keys: String,
        values: String,
        raw_offset: X,
        trig_offset: X,
        query_offset: X,
        cache_offset: X,
    },
    Norm {
        input: String,
        gain: String,
        output: String,
        half: String,
        offset: X,
        zero: X,
    },
    Q4Matmul {
        input: Box<TensorRegion>,
        weights: String,
        weight_offset: X,
        result: Box<TensorRegion>,
        scratch_a: String,
        scratch_b: String,
        zero: X,
        bk: usize,
    },
    /// Exact fp32 q4 decode followed by a declared fp16 operand conversion.
    Dequant {
        weights: String,
        offset: X,
        rows: usize,
        k: usize,
        block: usize,
        destination: Box<TensorRegion>,
    },
    /// One SIMD group owns one query/head. Ordered tiles of 32 causal tokens.
    Attend {
        query: String,
        keys: String,
        values: String,
        output: String,
        query_offset: X,
        cache_offset: X,
        output_offset: X,
        token: X,
        tokens: usize,
    },
}

impl PrefillInstruction {
    pub(crate) fn instruction(self) -> crate::lowered::Instruction {
        crate::lowered::Instruction::Prefill(Box::new(self))
    }
}
