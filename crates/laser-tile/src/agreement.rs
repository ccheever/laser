use crate::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Envelope {
    BitExact,
    /// |device - reference| <= absolute + relative * |reference|.
    Tolerance {
        absolute: f64,
        relative: f64,
    },
}

/// Bound for two fp32 evaluations of K products: each differs from the exact
/// dot product by at most gamma(2K) * (|initial| + sum |products|).
/// This assumes finite values, no overflow, and normal arithmetic. It includes
/// fused and reordered implementations; K must include masked padding terms.
pub fn fp32_product_envelope(
    terms: usize,
    max_abs_product: f64,
    max_abs_initial: f64,
) -> Result<Envelope> {
    let nu = 2.0 * terms as f64 * 2.0f64.powi(-24);
    if nu >= 1.0
        || !max_abs_product.is_finite()
        || max_abs_product < 0.0
        || !max_abs_initial.is_finite()
        || max_abs_initial < 0.0
    {
        return Err(Diagnostic::new(
            "E_ENVELOPE",
            "fp32 product bound requires finite magnitudes and 2*K*u < 1",
        ));
    }
    let absolute = 2.0 * nu / (1.0 - nu) * (max_abs_initial + terms as f64 * max_abs_product);
    if !absolute.is_finite() {
        return Err(Diagnostic::new(
            "E_ENVELOPE",
            "fp32 product error budget overflow",
        ));
    }
    Ok(Envelope::Tolerance {
        absolute,
        relative: 0.0,
    })
}

#[derive(Clone, Debug, Default)]
pub struct Comparison {
    pub elements: usize,
    pub maximum_absolute_error: f64,
}

pub fn compare_outputs(
    instance: &Instance,
    expected: &Buffers,
    actual: &Buffers,
    envelopes: &BTreeMap<String, Envelope>,
) -> Result<Comparison> {
    let mut result = Comparison::default();
    for b in instance
        .kernel()
        .buffers
        .iter()
        .filter(|b| b.access == Access::Write)
    {
        let a = expected.get(&b.name).ok_or_else(|| {
            Diagnostic::new("E_BINDING", format!("missing reference '{}'", b.name))
        })?;
        let c = actual
            .get(&b.name)
            .ok_or_else(|| Diagnostic::new("E_BINDING", format!("missing device '{}'", b.name)))?;
        let shape = instance.buffer_types()[&b.name].shape;
        if a.element() != b.element
            || c.element() != b.element
            || a.len() != shape[0] * shape[1]
            || c.len() != shape[0] * shape[1]
        {
            return Err(Diagnostic::new(
                "E_AGREEMENT",
                format!("output '{}' has different type/length", b.name),
            ));
        }
        let envelope = envelopes
            .get(&b.name)
            .copied()
            .unwrap_or(Envelope::BitExact);
        if let Envelope::Tolerance { absolute, relative } = envelope
            && (!absolute.is_finite() || !relative.is_finite() || absolute < 0.0 || relative < 0.0)
        {
            return Err(Diagnostic::new(
                "E_ENVELOPE",
                "tolerances must be finite and nonnegative",
            ));
        }
        let ab = buffer_bytes(a);
        let cb = buffer_bytes(c);
        let width = ab.len() / a.len();
        for i in 0..a.len() {
            result.elements += 1;
            let exact = ab[i * width..(i + 1) * width] == cb[i * width..(i + 1) * width];
            let floats = match (a, c) {
                (Buffer::F32(a), Buffer::F32(c)) => Some((a[i] as f64, c[i] as f64)),
                (Buffer::F16(a), Buffer::F16(c)) => {
                    Some((f16_to_f32(a[i]) as f64, f16_to_f32(c[i]) as f64))
                }
                (Buffer::BF16(a), Buffer::BF16(c)) => {
                    Some((bf16_to_f32(a[i]) as f64, bf16_to_f32(c[i]) as f64))
                }
                _ => None,
            };
            let mut accepted = exact;
            if let Some((x, y)) = floats {
                let error = (x - y).abs();
                if error.is_finite() {
                    result.maximum_absolute_error = result.maximum_absolute_error.max(error);
                }
                if let Envelope::Tolerance { absolute, relative } = envelope {
                    accepted |= x == y
                        || (x.is_nan() && y.is_nan())
                        || (x.is_finite()
                            && y.is_finite()
                            && error <= absolute + relative * x.abs());
                }
            }
            if !accepted {
                return Err(Diagnostic::new(
                    "E_AGREEMENT",
                    format!(
                        "output '{}' element {i}: reference {:02x?}, device {:02x?}, envelope {envelope:?}",
                        b.name,
                        &ab[i * width..(i + 1) * width],
                        &cb[i * width..(i + 1) * width]
                    ),
                ));
            }
        }
    }
    Ok(result)
}

/// Deterministic, nonzero smoke inputs for the CLI. Real inputs can be supplied
/// as files; synthetic input generation is never part of device timings.
pub fn synthetic_buffers(instance: &Instance) -> Buffers {
    let mut state = 0x6a09e667u32;
    let mut word = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    };
    instance
        .kernel()
        .buffers
        .iter()
        .map(|b| {
            let ty = instance.buffer_types()[&b.name];
            let len = ty.shape[0] * ty.shape[1];
            let buffer = if b.access == Access::Write {
                Buffer::zeros(ty.element, len)
            } else {
                match b.element {
                    ElementType::F32 => Buffer::F32(
                        (0..len)
                            .map(|_| (word() as i32 as f32) / 2147483648.0)
                            .collect(),
                    ),
                    ElementType::F16 => Buffer::F16(
                        (0..len)
                            .map(|_| f32_to_f16((word() as i32 as f32) / 2147483648.0))
                            .collect(),
                    ),
                    ElementType::BF16 => Buffer::BF16(
                        (0..len)
                            .map(|_| f32_to_bf16((word() as i32 as f32) / 2147483648.0))
                            .collect(),
                    ),
                    ElementType::I32 => {
                        Buffer::I32((0..len).map(|_| (word() % 127) as i32 - 63).collect())
                    }
                    ElementType::U8 => Buffer::U8((0..len).map(|_| word() as u8).collect()),
                    ElementType::Q4B32 => Buffer::Q4B32(
                        (0..len)
                            .map(|_| Q4Block {
                                scale: f32_to_f16((word() % 128 + 1) as f32 / 128.0),
                                qs: std::array::from_fn(|_| word() as u8),
                            })
                            .collect(),
                    ),
                }
            };
            (b.name.clone(), buffer)
        })
        .collect()
}
