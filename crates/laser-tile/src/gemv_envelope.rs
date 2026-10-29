//! Error budget for precisely the fused path selected by gemv::plan.
use crate::gemv;
use crate::lowered::Instruction;
use crate::*;
use std::collections::BTreeMap;

pub(crate) fn has_sum(body: &[Instruction]) -> bool {
    body.iter().any(|s| match s {
        Instruction::SimdSum { .. } => true,
        Instruction::For { body, .. } => has_sum(body),
        Instruction::If {
            then_body,
            else_body,
            ..
        } => has_sum(then_body) || has_sum(else_body),
        _ => false,
    })
}
fn error(message: &str) -> Diagnostic {
    Diagnostic::new("E_ENVELOPE", message)
}
fn gamma(n: usize) -> Result<f64> {
    let nu = n as f64 * 2.0f64.powi(-24);
    if nu >= 1.0 {
        return Err(error("GEMV gamma requires n*u < 1"));
    }
    Ok(nu / (1.0 - nu))
}

pub(crate) fn comparison(
    instance: &Instance,
    program: &ThreadgroupProgram,
    inputs: &Buffers,
) -> Result<Option<BTreeMap<String, Envelope>>> {
    let Some(p) = gemv::plan(instance, program.options) else {
        return Ok(None);
    };
    if !has_sum(&program.body) {
        return Ok(None);
    }
    let Some(Buffer::Q4B32(w)) = inputs.get(&p.weights) else {
        return Err(error("missing q4 input"));
    };
    let Some(Buffer::F32(x)) = inputs.get(&p.input) else {
        return Err(error("missing fp32 input"));
    };
    if w.len() != p.rows * p.blocks || x.len() != p.k {
        return Err(error("wrong GEMV input lengths"));
    }
    if x.iter().any(|v| !v.is_finite()) || w.iter().any(|b| !f16_to_f32(b.scale).is_finite()) {
        return Err(error("GEMV automatic envelope requires finite inputs"));
    }
    let mut max_sum = 0.0f64;
    let mut max_weight = 0.0f64;
    for row in 0..p.rows {
        let mut sum = 0.0f64;
        for block in 0..p.blocks {
            for (j, weight) in w[row * p.blocks + block]
                .dequantize()
                .into_iter()
                .enumerate()
            {
                max_weight = max_weight.max((weight as f64).abs());
                if let Some(x) = x.get(block * 32 + j) {
                    sum += (weight as f64 * *x as f64).abs();
                }
            }
        }
        max_sum = max_sum.max(sum);
    }
    // Source uses separate mul/add in ascending padded K. Device has at most
    // two FMAs per block assigned to a lane, two horizontal adds on each path,
    // and at most 31 SIMD adds on a path (any binary vendor tree of 32
    // lanes). The schedule reference uses a balanced five-level butterfly.
    // This covers all declared unroll/row schedules without assuming Apple
    // implements the reference tree bit for bit.
    let reference_ops = p
        .padded_k
        .checked_mul(2)
        .ok_or_else(|| error("GEMV bound overflow"))?;
    let device_ops = 2 * p.blocks.div_ceil(8) + 2 + 31;
    let source_gamma = gamma(reference_ops)?;
    let device_gamma = gamma(device_ops)?;
    // The f64 positive summation used to compute S can itself round downward.
    let f64_nu = p.padded_k as f64 * 2.0f64.powi(-53);
    max_sum /= 1.0 - f64_nu;
    if max_sum * (1.0 + source_gamma.max(device_gamma)) > f32::MAX as f64 {
        return Err(error(
            "GEMV automatic envelope cannot exclude fp32 overflow",
        ));
    }
    let flush = (reference_ops + device_ops) as f64 * f32::MIN_POSITIVE as f64 * (1.0 + max_weight);
    let absolute = (source_gamma + device_gamma) * max_sum + flush;
    if !absolute.is_finite() {
        return Err(error("nonfinite GEMV budget"));
    }
    Ok(Some(BTreeMap::from([(
        p.output,
        Envelope::Tolerance {
            absolute,
            relative: 0.0,
        },
    )])))
}
