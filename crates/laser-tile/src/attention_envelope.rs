//! Attention-specific error argument, deliberately separate from matmul.
//! See SEMANTICS.md for derivation, domain restrictions, and trusted assumptions.
use crate::attention::{dimensions, operation, output_name};
use crate::*;

const U: f64 = 1.0 / 16_777_216.0;
/// Assumption for each precise fp32 exp, not a measured maximum or vendor proof.
const EXP_RELATIVE: f64 = 8.0 * U;

#[derive(Clone, Debug)]
pub struct AttentionEnvelope {
    pub absolute: [f64; 32],
    pub logit_error: [f64; 32],
    pub max_value: [f64; 32],
    pub tokens_per_carry: usize,
}

fn gamma(n: usize) -> f64 {
    let nu = n as f64 * U;
    nu / (1.0 - nu)
}
fn fail(message: &str) -> Diagnostic {
    Diagnostic::new("E_ENVELOPE", message)
}

pub(crate) fn reject_automatic(instance: &Instance) -> Result<()> {
    if operation(instance).is_ok() {
        return Err(fail(
            "attend_decode requires attention::envelope; the matmul envelope does not apply",
        ));
    }
    Ok(())
}

pub(crate) fn groups(options: LoweringOptions) -> Result<usize> {
    match options.threads_per_threadgroup {
        32 | 64 | 128 | 256 => Ok(options.threads_per_threadgroup / 32),
        _ => Err(Diagnostic::new(
            "E_SCHEDULE",
            "attention threads must be 32, 64, 128, or 256",
        )),
    }
}

pub fn envelope(
    instance: &Instance,
    options: LoweringOptions,
    input: &Buffers,
) -> Result<AttentionEnvelope> {
    let a = operation(instance)?;
    let (len, splits) = dimensions(a, instance.parameters())?;
    let groups = groups(options)?;
    let carry = len.div_ceil(splits).div_ceil(groups);
    let (Some(Buffer::F32(q)), Some(Buffer::F16(keys)), Some(Buffer::F16(vals))) = (
        input.get(&a.query),
        input.get(&a.kcache),
        input.get(&a.vcache),
    ) else {
        return Err(fail("attention envelope requires fp32 Q and fp16 K/V"));
    };
    if q.len() != 2048 || keys.len() != 8 * len * 64 || vals.len() != keys.len() {
        return Err(fail("wrong attention input lengths"));
    }
    if q.iter().any(|v| !v.is_finite())
        || keys.iter().chain(vals).any(|v| !f16_to_f32(*v).is_finite())
    {
        return Err(fail("attention envelope requires finite inputs"));
    }
    let mut bound = AttentionEnvelope {
        absolute: [0.0; 32],
        logit_error: [0.0; 32],
        max_value: [0.0; 32],
        tokens_per_carry: carry,
    };
    for head in 0..32 {
        let mut max_products = 0.0f64;
        let mut vmax = 0.0f64;
        for token in 0..len {
            let base = ((head / 4) * len + token) * 64;
            let mut products = 0.0;
            for dim in 0..64 {
                products +=
                    (f64::from(q[head * 64 + dim]) * f64::from(f16_to_f32(keys[base + dim]))).abs();
                vmax = vmax.max(f64::from(f16_to_f32(vals[base + dim])).abs());
            }
            max_products = max_products.max(products);
        }
        // Reference: 64 FMAs. Device: one rounded product, one FMA and
        // at most 31 SIMD additions on any path. Scaling by 1/8 is exact except FTZ.
        let score_bound = max_products * 0.125 * (1.0 + gamma(64));
        let delta = (gamma(64) + gamma(33)) * max_products * 0.125;
        // Along an online weight's path the maxima are monotone, so the sum
        // of rescaling distances is bounded by the score range, not T*range.
        let arithmetic = gamma(4 * carry + 4 * groups + 4 * splits + 8);
        let log_budget = 2.0 * delta
            + 8.0 * U * score_bound
            + 2.0 * (carry + 4) as f64 * EXP_RELATIVE
            + 2.0 * arithmetic
            + 2.0 * gamma(len + 3);
        if !log_budget.is_finite()
            || log_budget > 0.0625
            || max_products > f32::MAX as f64 / 8.0
            || vmax * (len + splits + groups) as f64 > f32::MAX as f64 / 8.0
        {
            return Err(fail(
                "attention input exceeds the finite, nonoverflowing error-budget domain",
            ));
        }
        let accumulation = 2.0 * gamma(len + carry + groups + splits + 8);
        let flush = 64.0
            * (len + carry + groups + splits + 8) as f64
            * f64::from(f32::MIN_POSITIVE)
            * (1.0 + vmax);
        bound.absolute[head] = vmax * (log_budget.exp_m1() + accumulation) + flush;
        bound.logit_error[head] = delta;
        bound.max_value[head] = vmax;
    }
    Ok(bound)
}

/// Reject all nonfinite values, including matching NaNs/infinities. The
/// attention contract is finite; general comparator NaN equality is unsuitable.
pub fn compare(
    instance: &Instance,
    expected: &Buffers,
    actual: &Buffers,
    envelope: &AttentionEnvelope,
) -> Result<Comparison> {
    operation(instance)?;
    if envelope.absolute.iter().any(|v| !v.is_finite() || *v < 0.0) {
        return Err(fail("invalid attention envelope"));
    }
    let output = output_name(instance);
    let (Some(Buffer::F32(reference)), Some(Buffer::F32(device))) =
        (expected.get(output), actual.get(output))
    else {
        return Err(Diagnostic::new(
            "E_AGREEMENT",
            "missing or mistyped attention output",
        ));
    };
    if reference.len() != 2048 || device.len() != 2048 {
        return Err(Diagnostic::new(
            "E_AGREEMENT",
            "wrong attention output length",
        ));
    }
    let mut comparison = Comparison::default();
    for (i, (&reference, &device)) in reference.iter().zip(device).enumerate() {
        let error = (f64::from(reference) - f64::from(device)).abs();
        let limit = envelope.absolute[i / 64];
        if !reference.is_finite() || !device.is_finite() || error > limit {
            return Err(Diagnostic::new(
                "E_AGREEMENT",
                format!(
                    "attention {output}[{i}]: reference {reference}, device {device}, absolute error {error}, bound {limit}"
                ),
            ));
        }
        comparison.elements += 1;
        comparison.maximum_absolute_error = comparison.maximum_absolute_error.max(error);
    }
    Ok(comparison)
}
