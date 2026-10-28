//! Conservative absolute roundoff propagation for the optional SIMD path.
//! This is an error budget, not a proof about Apple's matrix implementation.
use crate::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Default)]
struct Bound {
    magnitude: f64,
    difference: f64,
}

fn error(message: impl std::fmt::Display) -> Diagnostic {
    Diagnostic::new("E_ENVELOPE", message.to_string())
}
fn gamma(ops: usize) -> Result<f64> {
    let nu = ops as f64 * 2.0f64.powi(-24);
    if nu >= 1.0 {
        return Err(error("roundoff propagation needs n*u < 1"));
    }
    Ok(nu / (1.0 - nu))
}
fn finite(bound: Bound) -> Result<Bound> {
    if !bound.magnitude.is_finite()
        || !bound.difference.is_finite()
        || bound.magnitude > f32::MAX as f64
    {
        Err(error(
            "automatic matrix envelope requires finite inputs and a finite fp32 magnitude bound",
        ))
    } else {
        Ok(bound)
    }
}
fn magnitude(buffer: &Buffer) -> Result<Bound> {
    let values = match buffer {
        Buffer::F32(v) => v.clone(),
        Buffer::F16(v) => v.iter().map(|b| f16_to_f32(*b)).collect(),
        Buffer::BF16(v) => v.iter().map(|b| bf16_to_f32(*b)).collect(),
        Buffer::I32(v) => v.iter().map(|b| *b as f32).collect(),
        Buffer::U8(v) => v.iter().map(|b| *b as f32).collect(),
        Buffer::Q4B32(v) => v.iter().flat_map(|b| b.dequantize()).collect(),
    };
    let mut maximum = 0.0f64;
    for n in values {
        if !n.is_finite() {
            return Err(error(
                "automatic matrix envelope requires finite input values",
            ));
        }
        maximum = maximum.max((n as f64).abs());
    }
    Ok(Bound {
        magnitude: maximum,
        difference: 0.0,
    })
}

/// Scalar paths use exact bits, since lowering retains their operation order.
/// Matrix paths use forward absolute error propagation with gamma(2K) bounds
/// for both reference and device. Magnitudes are bounded over whole input
/// buffers, so cancellation does not make the envelope artificially small.
/// Rejection means the caller must supply a justified explicit envelope.
pub fn comparison_envelopes(
    instance: &Instance,
    program: &ThreadgroupProgram,
    inputs: &Buffers,
) -> Result<BTreeMap<String, Envelope>> {
    crate::attention_envelope::reject_automatic(instance)?;
    if let Some(envelopes) = crate::gemv_envelope::comparison(instance, program, inputs)? {
        return Ok(envelopes);
    }
    if program.matrix_operations() == 0 {
        return Ok(instance
            .kernel()
            .buffers
            .iter()
            .filter(|b| b.access == Access::Write)
            .map(|b| (b.name.clone(), Envelope::BitExact))
            .collect());
    }
    let mut buffers = BTreeMap::new();
    for b in &instance.kernel().buffers {
        if b.access == Access::Read {
            buffers.insert(
                b.name.clone(),
                magnitude(
                    inputs
                        .get(&b.name)
                        .ok_or_else(|| error("missing input for envelope"))?,
                )?,
            );
        }
    }
    let mut analysis = Analysis {
        instance,
        options: program.options,
        buffers,
        outputs: BTreeMap::new(),
    };
    analysis.block(&instance.kernel().body, &mut BTreeMap::new())?;
    Ok(analysis.outputs)
}

struct Analysis<'a> {
    instance: &'a Instance,
    options: LoweringOptions,
    buffers: BTreeMap<String, Bound>,
    outputs: BTreeMap<String, Envelope>,
}
impl Analysis<'_> {
    fn op(&self, name: &str, op: &Op, env: &BTreeMap<String, Bound>) -> Result<Bound> {
        let get = |v: &String| env[v];
        let float_round = |mag: f64, err: f64, ops: usize| -> Result<Bound> {
            finite(Bound {
                magnitude: mag * (1.0 + gamma(ops)?),
                difference: if err == 0.0 {
                    0.0
                } else {
                    err + 2.0 * gamma(ops)? * mag + 2.0 * ops as f64 * f32::MIN_POSITIVE as f64
                },
            })
        };
        let ty = self.instance.value_types()[name];
        let mut out = match op {
            Op::AttendDecode(_) => {
                return Err(Diagnostic::new(
                    "E_ENVELOPE",
                    "attend_decode requires attention::envelope; the matmul envelope does not apply",
                ));
            }
            Op::Splat { literal, .. } => {
                let x = literal.parse::<f32>().map_err(error)?;
                Bound {
                    magnitude: (x as f64).abs(),
                    difference: 0.0,
                }
            }
            Op::Load {
                buffer, padding, ..
            } => {
                let mut a = self.buffers[buffer];
                if let Some(pad) = padding {
                    a.magnitude = a
                        .magnitude
                        .max((pad.parse::<f32>().map_err(error)? as f64).abs());
                }
                a
            }
            Op::Convert { value, to } => {
                let a = get(value);
                if !to.is_float() && a.difference != 0.0 {
                    return Err(error(
                        "automatic envelope does not bound integer conversions after matrix arithmetic",
                    ));
                }
                a
            }
            Op::Binary { op, lhs, rhs } => {
                let a = get(lhs);
                let b = get(rhs);
                match op {
                    Binary::Add | Binary::Sub => {
                        float_round(a.magnitude + b.magnitude, a.difference + b.difference, 1)?
                    }
                    Binary::Mul => float_round(
                        a.magnitude * b.magnitude,
                        a.difference * b.magnitude + b.difference * a.magnitude,
                        1,
                    )?,
                    Binary::Max => Bound {
                        magnitude: a.magnitude.max(b.magnitude),
                        difference: a.difference.max(b.difference),
                    },
                    Binary::Div => {
                        return Err(error(
                            "division requires an explicit envelope with a lower bound on denominator magnitude",
                        ));
                    }
                }
            }
            Op::Reduce { op, value, axis } => {
                let a = get(value);
                let count = self.instance.value_types()[value].shape[*axis];
                match op {
                    Reduction::Sum => float_round(
                        count as f64 * a.magnitude,
                        count as f64 * a.difference,
                        count,
                    )?,
                    Reduction::Max => a,
                }
            }
            Op::DequantQ4B32 { value } => get(value),
            Op::Matmul { lhs, rhs, init, .. } => {
                let a = get(lhs);
                let b = get(rhs);
                let c = get(init);
                let types = self.instance.value_types();
                let k = types[lhs].shape[1];
                let mag = c.magnitude + k as f64 * a.magnitude * b.magnitude;
                let propagated = c.difference
                    + k as f64 * (a.difference * b.magnitude + b.difference * a.magnitude);
                if !self.options.matmul_uses_matrices(types[lhs], types[rhs]) {
                    // The ordered scalar path matches the reference bit for bit
                    // on equal inputs, including integer (wrapping) matmuls.
                    float_round(mag, propagated, 2 * k)?
                } else {
                    let rounding = 2.0 * gamma(2 * k)? * mag;
                    // Matrix instructions may flush fp32 inputs or intermediates.
                    // Include their absolute contribution as well as roundoff.
                    let flush = 2.0
                        * k as f64
                        * f32::MIN_POSITIVE as f64
                        * (1.0 + a.magnitude + b.magnitude);
                    Bound {
                        magnitude: mag * (1.0 + gamma(2 * k)?),
                        difference: propagated + rounding + flush,
                    }
                }
            }
        };
        if matches!(ty.element, ElementType::I32 | ElementType::U8) {
            if out.difference != 0.0 {
                return Err(error(
                    "automatic envelope does not bound integer results of inexact inputs",
                ));
            }
            // Wrapping keeps every value inside the type's range, so the range
            // caps the propagated bound; it must not replace a smaller one.
            let range = if ty.element == ElementType::I32 {
                2147483648.0
            } else {
                255.0
            };
            out.magnitude = out.magnitude.min(range);
        }
        if matches!(ty.element, ElementType::F16 | ElementType::BF16) {
            let u = if ty.element == ElementType::F16 {
                2.0f64.powi(-11)
            } else {
                2.0f64.powi(-8)
            };
            if out.difference != 0.0 {
                out.difference += 2.0 * u * out.magnitude + 2.0f64.powi(-23);
            }
            out.magnitude *= 1.0 + u;
            out.magnitude += 2.0f64.powi(-24);
            if ty.element == ElementType::F16 && out.magnitude > 65504.0 {
                return Err(error("automatic envelope cannot exclude fp16 overflow"));
            }
        }
        finite(out)
    }
    fn block(&mut self, body: &[Statement], env: &mut BTreeMap<String, Bound>) -> Result<()> {
        for s in body {
            match s {
                Statement::Let { name, op } => {
                    env.insert(name.clone(), self.op(name, op, env)?);
                }
                Statement::Store { buffer, value, .. } => {
                    let bound = env[value];
                    self.outputs.insert(
                        buffer.clone(),
                        if bound.difference == 0.0 {
                            Envelope::BitExact
                        } else {
                            Envelope::Tolerance {
                                absolute: bound.difference,
                                relative: 0.0,
                            }
                        },
                    );
                }
                Statement::For {
                    start,
                    end,
                    carries,
                    body,
                    yields,
                    ..
                } => {
                    let mut states = carries.iter().map(|c| env[&c.initial]).collect::<Vec<_>>();
                    for _ in self.instance.eval(start)?..self.instance.eval(end)? {
                        let mut inner = env.clone();
                        for (c, state) in carries.iter().zip(&states) {
                            inner.insert(c.argument.clone(), *state);
                        }
                        self.block(body, &mut inner)?;
                        states = yields.iter().map(|y| inner[y]).collect();
                    }
                    for (c, state) in carries.iter().zip(states) {
                        env.insert(c.result.clone(), state);
                    }
                }
            }
        }
        Ok(())
    }
}
