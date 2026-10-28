//! Fixed decode collectives. Footprints and printer live beside this contract.
use crate::lowered::{Expression as X, ThreadgroupProgram};
use crate::{Diagnostic, Result};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayerInstruction {
    /// Each lane accumulates ascending tid + round*threads, then a SIMD sum.
    /// Lane zero publishes one partial per group. Requires a following barrier.
    NormSquares {
        input: String,
        partial: String,
        zero: X,
        width: usize,
        groups: usize,
    },
    /// Each group reduces the partials; lanes cooperatively write normalized x.
    /// Requires a preceding barrier and a barrier before consumers of output.
    NormScale {
        input: String,
        gain: String,
        partial: String,
        output: String,
        zero: X,
        width: usize,
        groups: usize,
    },
    /// One row per SIMD group. The same q4b32 vector/FMA/SIMD map as GEMV.
    Dot {
        weights: String,
        input: String,
        weight_offset: X,
        input_offset: X,
        k: usize,
        staged: bool,
        result: String,
    },
}

/// Pure epilogue register operation; all operand memory is visible to TC3.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayerNumeric {
    Silu(X),
}
impl LayerNumeric {
    pub(crate) fn operands(&self) -> Vec<X> {
        match self {
            Self::Silu(x) => vec![x.clone()],
        }
    }
    pub(crate) fn print(&self, e: fn(&X) -> String) -> String {
        match self {
            Self::Silu(x) => {
                let x = e(x);
                format!("(({x}) / (1.0f + exp(-({x}))))")
            }
        }
    }
}

pub(crate) fn declarations(a: &LayerInstruction, p: &ThreadgroupProgram) -> Result<Vec<String>> {
    use LayerInstruction::*;
    let bad = |s| Diagnostic::new("E_CHECK_COLLECTIVE", s);
    match a {
        NormSquares {
            width,
            groups,
            zero,
            ..
        }
        | NormScale {
            width,
            groups,
            zero,
            ..
        } => {
            if *width != 2048
                || ![1, 2, 4, 8, 16, 32].contains(groups)
                || groups * 32 != p.options.threads_per_threadgroup
                || *zero != X::Int(0)
            {
                return Err(bad(
                    "norm requires H=2048, a complete threadgroup, and offset zero",
                ));
            }
        }
        Dot {
            k,
            staged,
            input,
            weights,
            ..
        } => {
            if ![2048, 8192].contains(k) {
                return Err(bad("decode dot requires K=2048 or 8192"));
            }
            let device = |name: &str, element| {
                p.device_buffers.iter().any(|b| {
                    b.name == name && b.element == element && b.access == crate::Access::Read
                })
            };
            if !device(weights, crate::ElementType::Q4B32) {
                return Err(bad("decode dot requires q4b32 device weights"));
            }
            let valid = if *staged {
                p.threadgroup_buffers
                    .iter()
                    .any(|b| b.name == *input && b.element == crate::lowered::ScalarType::F32)
            } else {
                device(input, crate::ElementType::F32)
            };
            if !valid {
                return Err(bad("decode dot input address space/type mismatch"));
            }
        }
    }
    let tg = |name: &str| {
        p.threadgroup_buffers
            .iter()
            .any(|b| b.name == name && b.element == crate::lowered::ScalarType::F32)
    };
    let input = |name: &str| {
        p.device_buffers.iter().any(|b| {
            b.name == name
                && b.element == crate::ElementType::F32
                && b.access == crate::Access::Read
        })
    };
    match a {
        NormSquares {
            input: x, partial, ..
        } if !input(x) || !tg(partial) => {
            return Err(bad(
                "norm square requires device input and threadgroup partials",
            ));
        }
        NormScale {
            input: x,
            gain,
            partial,
            output,
            ..
        } if !input(x) || !input(gain) || !tg(partial) || !tg(output) || partial == output => {
            return Err(bad(
                "norm scale requires device inputs and distinct threadgroup partial/output storage",
            ));
        }
        _ => (),
    }
    Ok(match a {
        Dot { result, .. } => vec![result.clone()],
        _ => vec![],
    })
}
