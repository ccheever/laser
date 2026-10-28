//! Input-only local envelopes; no independent composed end-to-end budget.
use crate::layer_reference::{floats, halves, weights};
use crate::lowered::Instruction as S;
use crate::prefill::{H, M, Stage};
use crate::prefill_ir::PrefillInstruction as A;
use crate::*;
use std::collections::BTreeMap;
const U: f64 = 1.0 / 16777216.0;
pub(crate) fn gamma(n: usize) -> f64 {
    let a = n as f64 * U;
    a / (1.0 - a)
}
fn fail(message: impl Into<String>) -> Diagnostic {
    Diagnostic::new("E_ENVELOPE", message)
}
#[derive(Clone, Debug, Default)]
pub struct Agreement {
    pub checked_elements: usize,
    pub maximum_error: f64,
    pub maximum_budget: f64,
    pub stages: BTreeMap<String, (usize, f64, f64)>,
}
pub(crate) fn compare(reference: &[f32], actual: &[f32], budget: &[f64]) -> Result<Agreement> {
    if reference.len() != actual.len() || budget.len() != reference.len() {
        return Err(Diagnostic::new("E_AGREEMENT", "prefill length mismatch"));
    }
    let mut a = Agreement::default();
    for (i, ((&r, &v), &b)) in reference.iter().zip(actual).zip(budget).enumerate() {
        let e = (r as f64 - v as f64).abs();
        if !r.is_finite() || !v.is_finite() || !b.is_finite() || b < 0.0 || e > b {
            return Err(Diagnostic::new(
                "E_AGREEMENT",
                format!("prefill[{i}] reference={r} actual={v} error={e} budget={b}"),
            ));
        }
        a.checked_elements += 1;
        a.maximum_error = a.maximum_error.max(e);
        a.maximum_budget = a.maximum_budget.max(b);
    }
    Ok(a)
}
fn sum_squares(x: &[f32]) -> Result<f64> {
    if x.iter().any(|v| !v.is_finite()) {
        return Err(fail("finite operands required"));
    }
    Ok(x.iter().map(|&v| (v as f64).powi(2)).sum::<f64>()
        / (1.0 - 2.0 * x.len() as f64 * f64::EPSILON))
}
pub(crate) fn norm_budget(p: &ThreadgroupProgram, x: &[f32], g: &[f32]) -> Result<Vec<f64>> {
    if !p
        .body
        .iter()
        .any(|s| matches!(s, S::Prefill(a) if matches!(a.as_ref(), A::Norm { .. })))
    {
        return Ok(vec![0.0; x.len()]);
    }
    if x.len() != M * H || g.len() != H || g.iter().any(|v| !v.is_finite()) {
        return Err(fail("norm operand shape/domain"));
    }
    let mut out = vec![0.0; x.len()];
    for (t, row) in x.as_chunks::<H>().0.iter().enumerate() {
        let sq = sum_squares(row)?;
        if sq * (1.0 + gamma(H)) > f32::MAX as f64 {
            return Err(fail("norm may overflow"));
        }
        let ds = (gamma(H) + gamma(H / 32 + 31)) * sq / H as f64;
        let den = sq / H as f64 + 1e-5;
        if den <= ds {
            return Err(fail("norm denominator domain"));
        }
        let rel = (1.0 + ds / (den - ds)).sqrt() - 1.0 + 16.0 * U;
        let inv = 1.0 / (den - ds).sqrt();
        for j in 0..H {
            out[t * H + j] = (row[j] as f64 * g[j] as f64).abs() * inv * (rel + gamma(4))
                + 8.0 * H as f64 * f32::MIN_POSITIVE as f64 * (1.0 + (g[j] as f64).abs())
                    / 1e-5f64.sqrt();
        }
    }
    Ok(out)
}
pub(crate) fn projection_budget(
    p: &ThreadgroupProgram,
    w: &[Q4Block],
    x: &[f32],
    n: usize,
    k: usize,
    bk: usize,
) -> Result<Vec<f64>> {
    // Exactly the two emitted MPP instructions reassociate. A scalar path is exact.
    if !p.body.iter().any(|s| {
        matches!(s, S::CooperativeMatmul { .. })
            || matches!(s, S::Prefill(a) if matches!(a.as_ref(), A::Q4Matmul { .. }))
    }) {
        return Ok(vec![0.0; M * n]);
    }
    if w.len() != n * k / 32 || x.len() != M * k {
        return Err(fail("projection shape"));
    }
    let norm = |v: &[f32]| -> Result<(f64, f64, f64)> {
        let h: Vec<_> = v.iter().map(|&a| f16_to_f32(f32_to_f16(a))).collect();
        let a = sum_squares(v)?;
        let b = sum_squares(&h)?;
        let d = v
            .iter()
            .zip(&h)
            .map(|(&x, &y)| (x as f64 - y as f64).powi(2))
            .sum::<f64>()
            / (1.0 - 2.0 * v.len() as f64 * f64::EPSILON);
        Ok((a, b, d))
    };
    let xn: Vec<_> = x.chunks_exact(k).map(norm).collect::<Result<_>>()?;
    let mut wn = Vec::with_capacity(n);
    for row in w.chunks_exact(k / 32) {
        let v: Vec<_> = row.iter().copied().flat_map(Q4Block::dequantize).collect();
        wn.push(norm(&v)?);
    }
    let mut out = vec![0.0; M * n];
    let gd = gamma(2 * k + 2 * (k / bk) + 4);
    let gr = gamma(k);
    for (t, &(xx, xh, dx)) in xn.iter().enumerate() {
        for (r, &(ww, wh, dw)) in wn.iter().enumerate() {
            if (xh * wh).sqrt() * (1.0 + gd) > f32::MAX as f64
                || (xx * ww).sqrt() * (1.0 + gr) > f32::MAX as f64
            {
                return Err(fail("projection may overflow"));
            }
            out[t * n + r] = (dx * ww).sqrt()
                + (xh * dw).sqrt()
                + gr * (xx * ww).sqrt()
                + gd * (xh * wh).sqrt()
                + 1e-28;
        }
    }
    Ok(out)
}
/// The online scalar-dot and matrix schedules have separate, explicit budgets.
/// Flash adds the fp16 Q operand and probability rounding terms; neither term
/// is granted to the scalar-dot path. Both references retain full stable softmax.
pub fn attention_budget(q: &[f32], k: &[u16], v: &[u16], flash: bool) -> Result<Vec<f64>> {
    if q.len() != M * H || k.len() != 8 * M * 64 || v.len() != k.len() {
        return Err(fail("prefill attention shape"));
    }
    if q.iter().any(|x| !x.is_finite()) || k.iter().chain(v).any(|&x| !f16_to_f32(x).is_finite()) {
        return Err(fail("nonfinite attention input"));
    }
    let mut out = vec![0.0; M * H];
    for t in 0..M {
        for h in 0..32 {
            let mut products = 0f64;
            let mut rounded = 0f64;
            let mut conversion = 0f64;
            let mut vmax = 0f64;
            for j in 0..=t {
                let (mut p, mut hp, mut dq) = (0.0, 0.0, 0.0);
                for d in 0..64 {
                    let i = ((h / 4) * M + j) * 64 + d;
                    let a = q[t * H + h * 64 + d] as f64;
                    let ah = f16_to_f32(f32_to_f16(a as f32)) as f64;
                    let kv = f16_to_f32(k[i]) as f64;
                    if flash && !ah.is_finite() {
                        return Err(fail("flash query fp16 overflow"));
                    }
                    p += (a * kv).abs();
                    hp += (ah * kv).abs();
                    dq += ((a - ah) * kv).abs();
                    vmax = vmax.max((f16_to_f32(v[i]) as f64).abs());
                }
                products = products.max(p);
                rounded = rounded.max(hp);
                conversion = conversion.max(dq);
            }
            let inflate = 1.0 / (1.0 - 64.0 * f64::EPSILON);
            products *= inflate;
            rounded *= inflate;
            conversion *= inflate;
            let len = t + 1;
            let carry = if flash { len.div_ceil(32) } else { len };
            let delta = if flash {
                (gamma(64) * products + gamma(128) * rounded + conversion) * 0.125
            } else {
                (gamma(64) + gamma(33)) * products * 0.125
            };
            let score = products * 0.125 * (1.0 + gamma(64)) + delta;
            let arithmetic = if flash {
                gamma(4 * carry + 32 + 16)
            } else {
                gamma(4 * carry + 16)
            };
            let log = 2.0 * delta
                + 8.0 * U * score
                + 2.0 * (carry + 4) as f64 * 8.0 * U
                + 2.0 * arithmetic
                + 2.0 * gamma(len + 3);
            if !log.is_finite()
                || log > 0.0625
                || vmax * (len + 8) as f64 > f32::MAX as f64 / 8.0
                || products > f32::MAX as f64 / 8.0
            {
                return Err(fail("attention outside finite envelope domain"));
            }
            let quant = if flash {
                2f64.powi(-11) + len as f64 * 2f64.powi(-25)
            } else {
                0.0
            };
            let b = vmax
                * (log.exp_m1()
                    + (1.0 + log.exp_m1()) * quant
                    + 2.0 * gamma(2 * len + 2 * carry + 10))
                + 64.0 * (2 * len + 10) as f64 * f32::MIN_POSITIVE as f64 * (1.0 + vmax);
            out[t * H + h * 64..t * H + (h + 1) * 64].fill(b);
        }
    }
    Ok(out)
}
fn half_exact(name: &str, source: &[f32], actual: &Buffers, report: &mut Agreement) -> Result<()> {
    let got = halves(actual, name)?;
    if got.len() != source.len()
        || source
            .iter()
            .zip(got)
            .any(|(&x, &h)| !x.is_finite() || f32_to_f16(x) != h)
    {
        return Err(Diagnostic::new(
            "E_AGREEMENT",
            format!("{name}: fp16 conversion mismatch"),
        ));
    }
    report.checked_elements += got.len();
    report.stages.insert(name.into(), (got.len(), 0.0, 0.0));
    Ok(())
}
fn accept(name: &str, r: &Buffers, a: &Buffers, b: &[f64], report: &mut Agreement) -> Result<()> {
    let local = compare(floats(r, name)?, floats(a, name)?, b)
        .map_err(|e| Diagnostic::new(e.code, format!("{name}: {}", e.message)))?;
    report.checked_elements += local.checked_elements;
    report.maximum_error = report.maximum_error.max(local.maximum_error);
    report.maximum_budget = report.maximum_budget.max(local.maximum_budget);
    report.stages.insert(
        name.into(),
        (
            local.checked_elements,
            local.maximum_error,
            local.maximum_budget,
        ),
    );
    Ok(())
}
/// Validate every observable stage on its already checked predecessors. No
/// propagation budget or final agreement bound is inferred from these checks.
pub fn compare_layer(
    plan: &crate::layer::HostPlan,
    input: &Buffers,
    actual: &Buffers,
) -> Result<Agreement> {
    crate::layer::check_plan(plan)?;
    let schedule = plan
        .prefill_schedule
        .ok_or_else(|| fail("requires prefill plan"))?;
    for resident in &plan.residents {
        let source = if resident.input.is_empty() {
            actual
        } else {
            input
        };
        let element = plan
            .dispatches
            .iter()
            .flat_map(|d| &d.kernel.device_buffers)
            .find(|b| b.binding == resident.name)
            .unwrap()
            .element;
        let buffer = source
            .get(&resident.name)
            .ok_or_else(|| fail(format!("missing {}", resident.name)))?;
        if buffer.element() != element
            || buffer.len().checked_mul(crate::layer_plan::unit(element)) != Some(resident.bytes)
        {
            return Err(fail(format!("wrong exact type/length: {}", resident.name)));
        }
    }
    let mut checked = input.clone();
    let mut report = Agreement::default();
    for dispatch in &plan.dispatches {
        let crate::layer::Stage::Prefill(stage) = dispatch.stage else {
            return Err(fail("decode stage in prefill"));
        };
        let mut reference = checked.clone();
        crate::prefill_reference::reference_stage(stage, &mut reference)?;
        use Stage::*;
        match stage {
            Norm1 | Norm2 => {
                let (x, g, y, half) = if stage == Norm1 {
                    ("x", "g1", "norm1", "norm1h")
                } else {
                    ("resid", "g2", "norm2", "norm2h")
                };
                let b = norm_budget(&dispatch.kernel, floats(&checked, x)?, floats(&checked, g)?)?;
                accept(y, &reference, actual, &b, &mut report)?;
                half_exact(half, floats(actual, y)?, actual, &mut report)?;
            }
            Qkv | O | Gu | Down => {
                let (w, x, y, n, k) = match stage {
                    Qkv => ("qkv", "norm1", "qkv_raw", 3072, H),
                    O => ("o", "attn", "o_raw", H, H),
                    Gu => ("gu", "norm2", "gu_raw", 16384, H),
                    Down => ("down", "ff", "down_raw", H, 8192),
                    _ => unreachable!(),
                };
                let b = projection_budget(
                    &dispatch.kernel,
                    weights(&checked, w)?,
                    floats(&checked, x)?,
                    n,
                    k,
                    schedule.bk,
                )?;
                accept(y, &reference, actual, &b, &mut report)?;
            }
            RopeCache => {
                accept("q", &reference, actual, &vec![0.0; M * H], &mut report)?;
                for name in ["kc", "vc"] {
                    if reference.get(name) != actual.get(name) {
                        return Err(Diagnostic::new(
                            "E_AGREEMENT",
                            format!("{name}: exact cache mismatch"),
                        ));
                    }
                    let n = halves(actual, name)?.len();
                    report.checked_elements += n;
                    report.stages.insert(name.into(), (n, 0.0, 0.0));
                }
            }
            Attend => {
                let flash =
                    dispatch.kernel.body.iter().any(
                        |s| matches!(s, S::Prefill(a) if matches!(a.as_ref(), A::Flash { .. })),
                    );
                let b = attention_budget(
                    floats(&checked, "q")?,
                    halves(&checked, "kc")?,
                    halves(&checked, "vc")?,
                    flash,
                )?;
                accept("attn", &reference, actual, &b, &mut report)?;
            }
            CastAttention => half_exact("attnh", floats(&checked, "attn")?, actual, &mut report)?,
            Residual1 | Residual2 => {
                let y = if stage == Residual1 { "resid" } else { "out" };
                accept(y, &reference, actual, &vec![0.0; M * H], &mut report)?;
            }
            Silu => {
                if floats(&checked, "gu_raw")?.iter().any(|x| x.abs() > 80.0) {
                    return Err(fail("SiLU finite-exp domain exceeded"));
                }
                let b = floats(&reference, "ff")?
                    .iter()
                    .map(|&x| (x as f64).abs() * 32.0 * U + 1e-30)
                    .collect::<Vec<_>>();
                accept("ff", &reference, actual, &b, &mut report)?;
                half_exact("ffh", floats(actual, "ff")?, actual, &mut report)?;
            }
            DequantQkv | DequantO | DequantGu | DequantDown => {
                let (name, n, k) = match stage {
                    DequantQkv => ("qkv", 3072, H),
                    DequantO => ("o", H, H),
                    DequantGu => ("gu", 16384, H),
                    DequantDown => ("down", H, 8192),
                    _ => unreachable!(),
                };
                let dense = format!("{name}_dense");
                let actual = halves(actual, &dense)?;
                let w = weights(&checked, name)?;
                if actual.len() != n * k {
                    return Err(fail("dequant output shape"));
                }
                for row in 0..n {
                    for block in 0..k / 32 {
                        for (j, v) in w[row * (k / 32) + block]
                            .dequantize()
                            .into_iter()
                            .enumerate()
                        {
                            if f32_to_f16(v) != actual[(block * 32 + j) * n + row] {
                                return Err(Diagnostic::new(
                                    "E_AGREEMENT",
                                    "exact dequant operand mismatch",
                                ));
                            }
                        }
                    }
                }
                report.checked_elements += actual.len();
                report.stages.insert(dense, (actual.len(), 0.0, 0.0));
            }
        }
        for binding in &dispatch.bindings {
            if binding.access == Access::Write {
                checked.insert(
                    binding.resident.clone(),
                    actual
                        .get(&binding.resident)
                        .ok_or_else(|| fail("missing actual output"))?
                        .clone(),
                );
            }
        }
    }
    Ok(report)
}
