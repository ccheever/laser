//! Local replay certificates and an independent input-derived graph bound.
#[path = "layer_bound.rs"]
mod bound;
#[cfg(test)]
#[path = "layer_bound_tests.rs"]
mod bound_tests;
use crate::layer::{CAPACITY, F, H, HostPlan, LEN, Stage, reference_ops};
use crate::layer_ir::LayerInstruction as A;
use crate::layer_reference::{floats, gemv, halves, norm, weights};
use crate::lowered::Instruction as S;
use crate::*;
use std::collections::BTreeMap;
const U: f64 = 1.0 / 16_777_216.0;
fn gamma(n: usize) -> f64 {
    let x = n as f64 * U;
    x / (1.0 - x)
}
fn err(s: impl Into<String>) -> Diagnostic {
    Diagnostic::new("E_ENVELOPE", s)
}
fn uses_norm(p: &ThreadgroupProgram) -> bool {
    p.body
        .iter()
        .any(|s| matches!(s, S::Layer(A::NormSquares { .. })))
}
fn uses_dot(p: &ThreadgroupProgram) -> bool {
    p.body.iter().any(|s| matches!(s, S::Layer(A::Dot { .. })))
}
/// Budget only the cooperative sum path actually present in the final program.
/// Reference norm is ascending FMA; the device has per-lane FMA + two SIMD trees.
pub(crate) fn norm_budget(p: &ThreadgroupProgram, x: &[f32], gain: &[f32]) -> Result<Vec<f64>> {
    if !uses_norm(p) {
        return Ok(vec![0.0; x.len()]);
    }
    if x.len() != H || gain.len() != H || x.iter().chain(gain).any(|x| !x.is_finite()) {
        return Err(err("norm envelope requires finite H=2048 inputs/gains"));
    }
    let exact =
        x.iter().map(|&v| (v as f64).powi(2)).sum::<f64>() / (1.0 - H as f64 * 2.0f64.powi(-53));
    if exact * (1.0 + gamma(H)) > f32::MAX as f64 {
        return Err(err("norm sum may overflow fp32"));
    }
    let depth = H / p.options.threads_per_threadgroup + 31 + 31;
    let ds = (gamma(H) + gamma(depth)) * exact / H as f64;
    let denom = exact / H as f64 + 1e-5;
    let relative = (1.0 + ds / (denom - ds)).sqrt() - 1.0 + 16.0 * U;
    let inv = 1.0 / (denom - ds).sqrt();
    let out = x
        .iter()
        .zip(gain)
        .map(|(&x, &g)| {
            (x as f64 * g as f64).abs() * inv * (relative + gamma(4))
                + 8.0 * H as f64 * f32::MIN_POSITIVE as f64 * (1.0 + (g as f64).abs())
                    / 1e-5f64.sqrt()
        })
        .collect::<Vec<_>>();
    if denom <= ds || out.iter().any(|x| !x.is_finite()) {
        return Err(err("norm budget cannot exclude overflow"));
    }
    Ok(out)
}
/// Same q4 SIMD/FMA map as gemv_envelope: 2*K source operations conservatively
/// cover ordered FMA too. The sum of |w|*input_error propagates the hidden norm.
fn dot_budget(
    p: &ThreadgroupProgram,
    w: &[Q4Block],
    x: &[f32],
    input_error: &[f64],
    rows: usize,
) -> Result<Vec<f64>> {
    let k = x.len();
    if w.len() != rows * k / 32 || input_error.len() != k {
        return Err(err("wrong dot envelope lengths"));
    }
    let reassociates = uses_dot(p);
    let round = if reassociates {
        gamma(2 * k) + gamma(2 * (k / 32).div_ceil(8) + 2 + 31)
    } else {
        0.0
    };
    let mut result = vec![0.0; rows];
    for r in 0..rows {
        let mut products = 0.0;
        let mut incoming = 0.0;
        for b in 0..k / 32 {
            for (j, v) in w[r * (k / 32) + b].dequantize().into_iter().enumerate() {
                let i = b * 32 + j;
                products += (v as f64 * x[i] as f64).abs();
                incoming += (v as f64).abs() * input_error[i];
            }
        }
        if products * (1.0 + round) + incoming > f32::MAX as f64 {
            return Err(err("dot sum may overflow fp32"));
        }
        result[r] = (round * products + (1.0 + round) * incoming)
            / (1.0 - k as f64 * 2.0f64.powi(-53))
            + (2 * k + 128) as f64 * f32::MIN_POSITIVE as f64;
    }
    if result.iter().any(|x| !x.is_finite() || *x < 0.0) {
        return Err(err("nonfinite dot budget"));
    }
    Ok(result)
}
#[derive(Clone, Debug, Default)]
pub struct Agreement {
    pub checked_elements: usize,
    pub max_local_error: BTreeMap<String, f64>,
    pub max_local_budget: BTreeMap<String, f64>,
    pub final_reference_error: f64,
    /// Maximum coordinate of the input-only B_final, not a replay discrepancy.
    pub final_composed_budget: f64,
}
fn compare(
    name: &str,
    reference: &[f32],
    device: &[f32],
    budget: &[f64],
    report: &mut Agreement,
) -> Result<()> {
    if reference.len() != device.len() || reference.len() != budget.len() {
        return Err(Diagnostic::new(
            "E_AGREEMENT",
            format!("{name}: length mismatch"),
        ));
    }
    let mut worst = 0.0f64;
    let mut maxbudget = 0.0f64;
    for (i, ((&r, &a), &b)) in reference.iter().zip(device).zip(budget).enumerate() {
        let e = (r as f64 - a as f64).abs();
        if !r.is_finite() || !a.is_finite() || !b.is_finite() || b < 0.0 || e > b {
            return Err(Diagnostic::new(
                "E_AGREEMENT",
                format!("{name}[{i}]: reference={r}, device={a}, error={e}, budget={b}"),
            ));
        }
        worst = worst.max(e);
        maxbudget = maxbudget.max(b);
        report.checked_elements += 1;
    }
    report.max_local_error.insert(name.into(), worst);
    report.max_local_budget.insert(name.into(), maxbudget);
    Ok(())
}
fn half_budget(r: f32, e: f64) -> f64 {
    let widen = |v: f64| f16_to_f32(f32_to_f16(v as f32)) as f64;
    // Outward f32 conversion before monotone fp16 rounding; covers binade and
    // subnormal boundaries without an empirical fp16 tolerance.
    let lo = r as f64 - e;
    let hi = r as f64 + e;
    let pad = hi.abs().max(lo.abs()) * 2.0 * U + f32::MIN_POSITIVE as f64;
    let gold = widen(r as f64);
    (gold - widen(lo - pad))
        .abs()
        .max((widen(hi + pad) - gold).abs())
}
fn rotate_bounds(raw: &[f32], e: &[f64], trig: &[f32], heads: usize) -> Vec<f64> {
    let mut out = vec![0.0; heads * 64];
    for h in 0..heads {
        for j in 0..32 {
            let a = h * 64 + j;
            let b = a + 32;
            let c = (trig[j] as f64).abs();
            let s = (trig[j + 32] as f64).abs();
            out[a] = c * e[a]
                + s * e[b]
                + gamma(3)
                    * (c * (raw[a] as f64).abs() + s * (raw[b] as f64).abs() + c * e[a] + s * e[b]);
            out[b] = s * e[a]
                + c * e[b]
                + gamma(3)
                    * (s * (raw[a] as f64).abs() + c * (raw[b] as f64).abs() + s * e[a] + c * e[b]);
        }
    }
    out
}
/// Check Q, both complete caches (prefix bit exact), attention, both residuals,
/// and FFN. Then compare the final output to the full reference composition.
pub fn compare_layer(plan: &HostPlan, input: &Buffers, actual: &Buffers) -> Result<Agreement> {
    crate::layer::check_plan(plan)?;
    let mut reference = input.clone();
    crate::layer::interpret_layer(&reference_ops(), &mut reference).map_err(|e| {
        if matches!(e.code, "E_LAYER_NUMERIC" | "E_ATTENTION_NUMERIC") {
            err(format!(
                "reference exceeds automatic layer envelope domain: {}",
                e.message
            ))
        } else {
            e
        }
    })?;
    // Compute and refuse the envelope before inspecting any device buffer.
    let composed = bound::propagate(plan, input, &reference)?;
    bound::useful(floats(&reference, "out")?, &composed)?;
    let mut report = compare_local(plan, input, actual, &reference)?;
    compare(
        "out_composed",
        floats(&reference, "out")?,
        floats(actual, "out")?,
        &composed,
        &mut report,
    )?;
    report.final_reference_error = report.max_local_error["out_composed"];
    report.final_composed_budget = report.max_local_budget["out_composed"];
    Ok(report)
}

fn compare_local(
    plan: &HostPlan,
    input: &Buffers,
    actual: &Buffers,
    reference: &Buffers,
) -> Result<Agreement> {
    let p = |stage| {
        &plan
            .dispatches
            .iter()
            .find(|d| d.stage == stage)
            .unwrap()
            .kernel
    };
    let mut report = Agreement::default();
    let x = floats(input, "x")?;
    let g = floats(input, "g1")?;
    let xn = norm(x, g);
    let ne = norm_budget(p(Stage::NormQkv), x, g)?;
    let qe = dot_budget(p(Stage::NormQkv), weights(input, "qkv")?, &xn, &ne, 3072)?;
    let raw = floats(&reference, "qkv_raw")?;
    let trig = floats(input, "trig")?;
    let qr = rotate_bounds(&raw[..H], &qe[..H], trig, 32);
    compare(
        "q",
        floats(&reference, "q")?,
        floats(actual, "q")?,
        &qr,
        &mut report,
    )?;
    let kr = rotate_bounds(&raw[H..H + 512], &qe[H..H + 512], trig, 8);
    let mut rotated = raw[H..H + 512].to_vec();
    for h in 0..8 {
        for j in 0..32 {
            let i = h * 64 + j;
            let a = rotated[i];
            let b = rotated[i + 32];
            rotated[i] = a * trig[j] - b * trig[j + 32];
            rotated[i + 32] = a * trig[j + 32] + b * trig[j];
        }
    }
    for name in ["kc", "vc"] {
        let r = halves(&reference, name)?;
        let a = halves(actual, name)?;
        if r.len() != 8 * CAPACITY * 64 || a.len() != r.len() {
            return Err(Diagnostic::new("E_AGREEMENT", "cache length mismatch"));
        }
        let mut limit = vec![0.0; r.len()];
        for h in 0..8 {
            for j in 0..64 {
                let row = h * 64 + j;
                let i = (h * CAPACITY + LEN) * 64 + j;
                limit[i] = if name == "kc" {
                    half_budget(rotated[row], kr[row])
                } else {
                    half_budget(raw[H + 512 + row], qe[H + 512 + row])
                };
            }
        }
        for i in 0..r.len() {
            if i / 64 % CAPACITY != LEN && r[i] != a[i] {
                return Err(Diagnostic::new(
                    "E_AGREEMENT",
                    format!("{name}: untouched prefix bits changed at {i}"),
                ));
            }
        }
        compare(
            name,
            &r.iter().map(|x| f16_to_f32(*x)).collect::<Vec<_>>(),
            &a.iter().map(|x| f16_to_f32(*x)).collect::<Vec<_>>(),
            &limit,
            &mut report,
        )?;
    }
    let ai = crate::layer::attention_instance(plan.schedule)?;
    let mut att = Buffers::from([
        ("q".into(), actual["q"].clone()),
        ("kc".into(), actual["kc"].clone()),
        ("vc".into(), actual["vc"].clone()),
        ("out".into(), Buffer::F32(vec![0.0; H])),
    ]);
    let ae = crate::attention::envelope(&ai, crate::layer::attention_options(plan.schedule), &att)?;
    interpret(&ai, &mut att)?;
    let limits = (0..H).map(|i| ae.absolute[i / 64]).collect::<Vec<_>>();
    compare(
        "attn",
        floats(&att, "out")?,
        floats(actual, "attn")?,
        &limits,
        &mut report,
    )?;
    let residual = |wname: &str,
                    iname: &str,
                    rname: &str,
                    stage,
                    report: &mut Agreement|
     -> Result<(Vec<f32>, Vec<f64>)> {
        let x = floats(actual, iname)?;
        let w = weights(input, wname)?;
        let residual = if rname == "x" {
            floats(input, rname)?
        } else {
            floats(actual, rname)?
        };
        let raw = gemv(w, x, H);
        let mut bound = dot_budget(p(stage), w, x, &vec![0.0; x.len()], H)?;
        let out = raw
            .iter()
            .zip(residual)
            .map(|(a, b)| a + b)
            .collect::<Vec<_>>();
        for i in 0..H {
            bound[i] += 2.0 * U * ((raw[i] as f64).abs() + (residual[i] as f64).abs() + bound[i]);
        }
        compare(
            if stage == Stage::OutputResidual {
                "resid"
            } else {
                "out"
            },
            &out,
            floats(
                actual,
                if stage == Stage::OutputResidual {
                    "resid"
                } else {
                    "out"
                },
            )?,
            &bound,
            report,
        )?;
        Ok((out, bound))
    };
    residual("o", "attn", "x", Stage::OutputResidual, &mut report)?;
    let x = floats(actual, "resid")?;
    let g = floats(input, "g2")?;
    let xn = norm(x, g);
    let ne = norm_budget(p(Stage::NormGateUp), x, g)?;
    let w = weights(input, "gu")?;
    let gu = gemv(w, &xn, 2 * F);
    let ge = dot_budget(p(Stage::NormGateUp), w, &xn, &ne, 2 * F)?;
    if gu.iter().any(|g| !g.is_finite() || g.abs() > 80.0) {
        return Err(err(
            "SiLU exp envelope requires finite gate/up magnitudes <=80",
        ));
    }
    let mut ff = vec![0.0; F];
    let mut fe = vec![0.0; F];
    for i in 0..F {
        let a = gu[i];
        let b = gu[F + i];
        let silu = a / (1.0 + (-a).exp());
        ff[i] = silu * b;
        // |SiLU'| <= 2 everywhere. exp relative error <= 8u is declared,
        // with rounded division/add/multiply covered by the remaining gamma.
        let es = 2.0 * ge[i] + gamma(16) * (a as f64).abs();
        fe[i] = es * (b as f64).abs()
            + (silu as f64).abs() * ge[F + i]
            + es * ge[F + i]
            + gamma(3) * (ff[i] as f64).abs();
    }
    compare("ff", &ff, floats(actual, "ff")?, &fe, &mut report)?;
    residual("down", "ff", "resid", Stage::DownResidual, &mut report)?;
    Ok(report)
}
