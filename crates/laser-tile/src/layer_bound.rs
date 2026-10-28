//! Reference-centred forward uncertainty, computed without device buffers.
// @ref LLP 0010#53-what-the-meaning-covers-and-floats — input-derived numerical
// arguments remain conditional on the declared floating implementation.
use super::{U, err, gamma, half_budget, uses_dot, uses_norm};
use crate::layer::{CAPACITY, H, HostPlan, LEN, Stage};
use crate::layer_reference::{floats, halves, weights};
use crate::*;

// Each positive f64 sum is inflated for its own evaluation. All dimensions in
// this graph are below this many operations, including per-row reductions.
const PAD: f64 = 1.0 + 65536.0 * f64::EPSILON;
#[path = "layer_bound_ffn.rs"]
mod ffn;
#[path = "layer_bound_norm.rs"]
mod matrix_norm;

#[derive(Clone)]
struct Error {
    each: Vec<f64>,
    l2: f64,
    local: Vec<f64>,
}
impl Error {
    fn new(each: Vec<f64>) -> Self {
        let l2 = l2(&each);
        Self {
            local: vec![0.0; each.len()],
            each,
            l2,
        }
    }
    fn with_local(mut self, local: Vec<f64>) -> Self {
        self.local = local;
        self
    }
    fn zero(n: usize) -> Self {
        Self::new(vec![0.0; n])
    }
    fn cap(mut self, l2: f64) -> Self {
        self.l2 = self.l2.min(l2 * PAD);
        for e in &mut self.each {
            *e = e.min(self.l2);
        }
        self
    }
}
fn l2(x: &[f64]) -> f64 {
    (x.iter().map(|x| x * x).sum::<f64>() * PAD).sqrt() * PAD
}

const TINY: f64 = f32::MIN_POSITIVE as f64;

fn checked(reference: &[f32], e: Vec<f64>, name: &str) -> Result<Vec<f64>> {
    if reference.len() != e.len()
        || reference.iter().zip(&e).any(|(&r, &b)| {
            !r.is_finite() || !b.is_finite() || b < 0.0 || (r as f64).abs() + b > f32::MAX as f64
        })
    {
        return Err(err(format!(
            "{name}: nonfinite or overflowing propagated envelope"
        )));
    }
    Ok(e.into_iter().map(|x| x * PAD).collect())
}

/// RMS conditioning uses the *lower* possible mean square, including epsilon.
/// Zero/small means do not silently receive the reference inverse scale.
fn norm(p: &ThreadgroupProgram, x: &[f32], gain: &[f32], e: &Error, r: &[f32]) -> Result<Error> {
    let n = x.len();
    if !uses_norm(p) && e.l2 == 0.0 {
        return Ok(Error::zero(n));
    }
    let incoming_l2 = e.l2;
    let e = &e.each;
    let mean = x.iter().map(|&v| (v as f64).powi(2)).sum::<f64>() / n as f64;
    let lo = x
        .iter()
        .zip(e)
        .map(|(&v, &b)| ((v as f64).abs() - b).max(0.0).powi(2))
        .sum::<f64>()
        / n as f64
        / PAD;
    let hi = x
        .iter()
        .zip(e)
        .map(|(&v, &b)| ((v as f64).abs() + b).powi(2))
        .sum::<f64>()
        / n as f64
        * PAD;
    let eps = 1e-5f32 as f64;
    if hi * n as f64 * (1.0 + gamma(n)) > f32::MAX as f64 {
        return Err(err("propagated norm sum may overflow fp32"));
    }
    let ref_l2 = l2(&x.iter().map(|&x| x as f64).collect::<Vec<_>>());
    let lo = lo.max((ref_l2 / PAD / PAD - incoming_l2).max(0.0).powi(2) / n as f64 / PAD);
    let hi = hi.min((ref_l2 + incoming_l2).powi(2) / n as f64 * PAD);
    let inv = 1.0 / (mean + eps).sqrt();
    let inv_hi = 1.0 / (lo + eps).sqrt();
    let inv_lo = 1.0 / (hi + eps).sqrt();
    let di = (inv_hi - inv).abs().max((inv_lo - inv).abs()) * PAD;
    let depth = if uses_norm(p) {
        n / p.options.threads_per_threadgroup + 62
    } else {
        n
    };
    let sum_error = gamma(depth) * hi + (2 * n) as f64 * TINY;
    let denom_lo = (lo + eps - sum_error) / (1.0 + gamma(2));
    if denom_lo <= 0.0 {
        return Err(err("norm conditioning cannot exclude a zero denominator"));
    }
    let relative = (1.0 + sum_error / denom_lo).sqrt() - 1.0 + 16.0 * U;
    let mut result = Vec::with_capacity(n);
    let mut round_only = Vec::with_capacity(n);
    for i in 0..n {
        let a = (x[i] as f64).abs();
        let g = (gain[i] as f64).abs();
        let incoming = g * (e[i] * inv_hi + a * di);
        let rounding = g * (a + e[i]) / denom_lo.sqrt() * (relative + gamma(4));
        let defect = (x[i] as f64 * inv * gain[i] as f64 - r[i] as f64).abs();
        let local = rounding + defect + 8.0 * n as f64 * TINY * (1.0 + g) / eps.sqrt();
        result.push(incoming + local);
        round_only.push(local);
    }
    let gain_max = gain.iter().map(|v| (*v as f64).abs()).fold(0.0, f64::max);
    Ok(Error::new(checked(r, result, "norm")?)
        .cap(gain_max * incoming_l2 * inv_hi + l2(&round_only))
        .with_local(round_only))
}

fn dot(
    p: &ThreadgroupProgram,
    w: &[Q4Block],
    x: &[f32],
    e: &Error,
    r: &[f32],
    operator: bool,
) -> Result<Error> {
    let k = x.len();
    if !uses_dot(p) && e.l2 == 0.0 {
        return Ok(Error::zero(r.len()));
    }
    let round = gamma(if uses_dot(p) {
        2 * (k / 32).div_ceil(8) + 33
    } else {
        k
    });
    let mut result = vec![0.0; r.len()];
    let mut local = vec![0.0; r.len()];
    for row in 0..r.len() {
        let (mut sum, mut products, mut incoming, mut row2) = (0.0, 0.0, 0.0, 0.0);
        for b in 0..k / 32 {
            for (j, v) in w[row * (k / 32) + b].dequantize().into_iter().enumerate() {
                let i = b * 32 + j;
                let v = v as f64;
                sum += v * x[i] as f64;
                products += (v * x[i] as f64).abs();
                incoming += v.abs() * e.each[i];
                row2 += v * v;
            }
        }
        incoming = (incoming * PAD).min((row2 * PAD).sqrt() * e.l2 * PAD);
        // Rounding depends on sum(abs(w)*abs(device_input)), whose incoming
        // contribution uses abs(W), even when signed W has a smaller norm.
        let product_error = w[row * (k / 32)..(row + 1) * (k / 32)]
            .iter()
            .enumerate()
            .map(|(b, w)| {
                w.dequantize()
                    .iter()
                    .enumerate()
                    .map(|(j, &v)| (v as f64).abs() * e.each[b * 32 + j])
                    .sum::<f64>()
            })
            .sum::<f64>()
            * PAD;
        let mag = products * PAD + product_error;
        if mag * (1.0 + round) > f32::MAX as f64 {
            return Err(err("propagated dot sum may overflow fp32"));
        }
        local[row] = round * mag
            + (sum - r[row] as f64).abs()
            + products * (PAD - 1.0)
            + (2 * k + 128) as f64 * TINY;
        result[row] = incoming + local[row];
    }
    let out = Error::new(checked(r, result, "dot")?);
    Ok((if operator && e.l2 > 0.0 {
        out.cap(matrix_norm::operator(w, r.len(), k)? * e.l2 + l2(&local))
    } else {
        out
    })
    .with_local(local))
}

fn rotate(raw: &[f32], e: &[f64], trig: &[f32], r: &[f32]) -> Result<Vec<f64>> {
    let mut out = vec![0.0; raw.len()];
    for h in 0..raw.len() / 64 {
        for j in 0..32 {
            let a = h * 64 + j;
            let b = a + 32;
            let c = trig[j] as f64;
            let s = trig[j + 32] as f64;
            for (i, ca, cb) in [(a, c, -s), (b, s, c)] {
                let propagated = ca.abs() * e[a] + cb.abs() * e[b];
                let mag = ca.abs() * (raw[a] as f64).abs() + cb.abs() * (raw[b] as f64).abs();
                let ideal = ca * raw[a] as f64 + cb * raw[b] as f64;
                if (mag + propagated) * (1.0 + gamma(3)) > f32::MAX as f64 {
                    return Err(err("propagated RoPE products may overflow fp32"));
                }
                out[i] = propagated
                    + gamma(3) * (mag + propagated)
                    + (ideal - r[i] as f64).abs()
                    + (PAD - 1.0) * mag
                    + 8.0 * TINY;
            }
        }
    }
    checked(r, out, "RoPE")
}

fn residual(raw: &[f32], a: &[f32], e: &Error, ae: &Error, r: &[f32]) -> Result<Error> {
    let local = (0..r.len())
        .map(|i| {
            U * ((raw[i] as f64).abs() + (a[i] as f64).abs() + e.each[i] + ae.each[i])
                + (raw[i] as f64 + a[i] as f64 - r[i] as f64).abs()
                + 4.0 * TINY
        })
        .collect::<Vec<_>>();
    let each = (0..r.len())
        .map(|i| e.each[i] + ae.each[i] + local[i])
        .collect();
    Ok(Error::new(checked(r, each, "residual")?)
        .cap(e.l2 + ae.l2 + l2(&local))
        .with_local(local))
}

fn silu(gu: &[f32], error: &Error, r: &[f32]) -> Result<Error> {
    let e = &error.each;
    if gu.iter().zip(e).any(|(&v, &b)| (v as f64).abs() + b > 80.0) {
        return Err(err("propagated SiLU gate/up interval exceeds magnitude 80"));
    }
    let mut lipschitz = 0.0f64;
    let mut local = Vec::with_capacity(r.len());
    let mut each = Vec::with_capacity(r.len());
    for i in 0..r.len() {
        let a = gu[i] as f64;
        let b = gu[r.len() + i] as f64;
        let s = a / (1.0 + (-a).exp());
        // |SiLU'| <= 5/4: |x|*sigmoid(x)*(1-sigmoid(x)) <= 1/4,
        // since cosh(x/2)^2 >= 1+x^2/4 >= |x|.
        let es = 1.25 * e[i];
        let rounding = gamma(16) * (a.abs() + e[i]);
        let numerical = rounding * (b.abs() + e[r.len() + i])
            + gamma(3) * (s.abs() + es + rounding) * (b.abs() + e[r.len() + i])
            + (s * b - r[i] as f64).abs()
            + 32.0 * TINY;
        local.push(numerical);
        each.push(es * b.abs() + (s.abs() + es) * e[r.len() + i] + numerical);
        lipschitz = lipschitz.max((1.25 * b.abs()).hypot(s.abs()));
    }
    // Each bilinear remainder <= 5/4*|da*db|; their Euclidean norm is
    // <= 5/8 * ||(da,db)||_2^2, without assuming independent errors.
    Ok(Error::new(checked(r, each, "SiLU*up")?)
        .cap(lipschitz * error.l2 + 0.625 * error.l2.powi(2) + l2(&local))
        .with_local(local))
}

fn attention(
    plan: &HostPlan,
    reference: &Buffers,
    qe: &[f64],
    ke: &[f64],
    ve: &[f64],
) -> Result<Error> {
    let q = floats(reference, "q")?;
    let k = halves(reference, "kc")?;
    let v = halves(reference, "vc")?;
    let groups = plan.schedule.attention_threads / 32;
    let splits = plan.schedule.splits;
    let carry = CAPACITY.div_ceil(splits).div_ceil(groups);
    let mut out = vec![0.0; H];
    for head in 0..32 {
        let (mut products, mut vmax) = (0.0f64, 0.0f64);
        let mut scores = vec![0.0; CAPACITY];
        let mut shifts = vec![0.0; CAPACITY];
        for t in 0..CAPACITY {
            let base = (head / 4 * CAPACITY + t) * 64;
            let (mut prod, mut pe, mut score) = (0.0, 0.0, 0.0);
            for j in 0..64 {
                let qi = head * 64 + j;
                let ki = base + j;
                let qr = q[qi] as f64;
                let kr = f16_to_f32(k[ki]) as f64;
                prod += (qr.abs() + qe[qi]) * (kr.abs() + ke[ki]);
                pe += qr.abs() * ke[ki] + qe[qi] * (kr.abs() + ke[ki]);
                score += qr * kr;
                vmax = vmax.max((f16_to_f32(v[ki]) as f64).abs() + ve[ki]);
            }
            products = products.max(prod * PAD);
            scores[t] = score / 8.0;
            shifts[t] = pe * PAD / 8.0;
        }
        let score = products / 8.0 * (1.0 + gamma(64));
        let delta = (gamma(64) + gamma(33)) * products / 8.0;
        let eta = 2.0 * delta
            + 8.0 * U * score
            + 2.0 * (carry + 4) as f64 * 8.0 * U
            + 2.0 * gamma(4 * carry + 4 * groups + 4 * splits + 8)
            + 2.0 * gamma(CAPACITY + 3);
        if !eta.is_finite()
            || eta > 0.0625
            || products > f32::MAX as f64 / 8.0
            || vmax * (CAPACITY + splits + groups) as f64 > f32::MAX as f64 / 8.0
        {
            return Err(err("propagated attention exceeds declared envelope domain"));
        }
        let accum = 2.0 * gamma(CAPACITY + carry + groups + splits + 8);
        let numerical = vmax * (eta.exp_m1() + accum)
            + 64.0 * (CAPACITY + carry + groups + splits + 8) as f64 * TINY * (1.0 + vmax);
        let maxscore = scores.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let probs = scores
            .iter()
            .map(|s| (s - maxscore).exp())
            .collect::<Vec<_>>();
        let sum = probs.iter().sum::<f64>();
        let probs = probs.iter().map(|p| p / sum).collect::<Vec<_>>();
        // Host logits are f64 sums too. Their absolute error scales with
        // products; a fixed relative pad on probabilities would be insufficient
        // for the high-logit end of attention's otherwise admitted domain.
        let probability_pad = (4.0 * (PAD - 1.0) * (1.0 + products)).exp() * PAD;
        let lower = probs
            .iter()
            .zip(&shifts)
            .map(|(p, s)| p * (-s).exp())
            .sum::<f64>()
            / probability_pad
            / PAD;
        let center_error = vmax * (probability_pad - 1.0 + PAD - 1.0);
        for j in 0..64 {
            let value = |t| f16_to_f32(v[(head / 4 * CAPACITY + t) * 64 + j]) as f64;
            let center = (0..CAPACITY).map(|t| probs[t] * value(t)).sum::<f64>();
            let propagated = (0..CAPACITY)
                .map(|t| {
                    let vi = (head / 4 * CAPACITY + t) * 64 + j;
                    probs[t]
                        * probability_pad
                        * (((value(t) - center).abs() + center_error) * shifts[t].exp_m1()
                            + ve[vi] * shifts[t].exp())
                })
                .sum::<f64>()
                * PAD
                / lower;
            out[head * 64 + j] = numerical + propagated + (1.0 + vmax) * (PAD - 1.0);
        }
    }
    Ok(Error::new(checked(
        floats(reference, "attn")?,
        out,
        "attention",
    )?))
}

pub(super) fn propagate(plan: &HostPlan, input: &Buffers, r: &Buffers) -> Result<Vec<f64>> {
    let p = |stage| {
        &plan
            .dispatches
            .iter()
            .find(|d| d.stage == stage)
            .unwrap()
            .kernel
    };
    let zero = Error::zero(H);
    let n1 = norm(
        p(Stage::NormQkv),
        floats(input, "x")?,
        floats(input, "g1")?,
        &zero,
        floats(r, "norm1")?,
    )?;
    let qraw = floats(r, "qkv_raw")?;
    let qkv = dot(
        p(Stage::NormQkv),
        weights(input, "qkv")?,
        floats(r, "norm1")?,
        &n1,
        qraw,
        false,
    )?;
    let trig = floats(input, "trig")?;
    let q = rotate(&qraw[..H], &qkv.each[..H], trig, floats(r, "q")?)?;
    let mut kr = qraw[H..H + 512].to_vec();
    for h in 0..8 {
        for j in 0..32 {
            let i = h * 64 + j;
            let (a, b) = (kr[i], kr[i + 32]);
            kr[i] = a * trig[j] - b * trig[j + 32];
            kr[i + 32] = a * trig[j + 32] + b * trig[j];
        }
    }
    let krot = rotate(&qraw[H..H + 512], &qkv.each[H..H + 512], trig, &kr)?;
    let (mut ke, mut ve) = (vec![0.0; 8 * CAPACITY * 64], vec![0.0; 8 * CAPACITY * 64]);
    for h in 0..8 {
        for j in 0..64 {
            let dst = (h * CAPACITY + LEN) * 64 + j;
            let row = h * 64 + j;
            ke[dst] = half_budget(kr[row], krot[row]);
            ve[dst] = half_budget(qraw[H + 512 + row], qkv.each[H + 512 + row]);
            if !ke[dst].is_finite() || !ve[dst].is_finite() {
                return Err(err("propagated fp16 append may overflow"));
            }
        }
    }
    let a = attention(plan, r, &q, &ke, &ve)?;
    let o = dot(
        p(Stage::OutputResidual),
        weights(input, "o")?,
        floats(r, "attn")?,
        &a,
        floats(r, "o_raw")?,
        true,
    )?;
    let resid = residual(
        floats(r, "o_raw")?,
        floats(input, "x")?,
        &o,
        &zero,
        floats(r, "resid")?,
    )?;
    let n2 = norm(
        p(Stage::NormGateUp),
        floats(r, "resid")?,
        floats(input, "g2")?,
        &resid,
        floats(r, "norm2")?,
    )?;
    let gu = dot(
        p(Stage::NormGateUp),
        weights(input, "gu")?,
        floats(r, "norm2")?,
        &n2,
        floats(r, "gu_raw")?,
        true,
    )?;
    let ff = silu(floats(r, "gu_raw")?, &gu, floats(r, "ff")?)?;
    let d = dot(
        p(Stage::DownResidual),
        weights(input, "down")?,
        floats(r, "ff")?,
        &ff,
        floats(r, "down_raw")?,
        false,
    )?;
    let out = residual(
        floats(r, "down_raw")?,
        floats(r, "resid")?,
        &d,
        &resid,
        floats(r, "out")?,
    )?;
    let linearized = ffn::propagate(input, r, &resid, &n2, &gu, &ff, &d, &out)?;
    let out = out
        .each
        .iter()
        .zip(linearized)
        .map(|(&a, b)| a.min(b))
        .collect::<Vec<_>>();
    Ok(out)
}

// Refuse an uncertainty as large as the peak reference signal. The 2^-10
// absolute floor lets an exactly zero reference have a small finite allowance.
pub(super) fn useful(reference: &[f32], bound: &[f64]) -> Result<()> {
    let scale = reference
        .iter()
        .map(|v| (*v as f64).abs())
        .fold(1.0 / 1024.0, f64::max);
    if reference.len() != bound.len()
        || reference.iter().any(|v| !v.is_finite())
        || bound
            .iter()
            .any(|b| !b.is_finite() || *b < 0.0 || *b > scale)
    {
        return Err(err(format!(
            "B_final exceeds useful envelope limit max(2^-10, ||R||_inf)={scale}; maximum bound={}",
            bound.iter().copied().fold(0.0, f64::max)
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn norm_perturbations_include_epsilon_conditioning_and_euclidean_error() {
        let mut p =
            crate::layer_lower::kernel(Stage::NormGateUp, crate::layer::Schedule::default())
                .unwrap();
        let gain = vec![1.0; H];
        for base in [0.0, 1e-7, 0.25] {
            let x = vec![base; H];
            let mut changed = x.clone();
            changed[0] += 2.0f32.powi(-12);
            changed[17] -= 2.0f32.powi(-13);
            let e = Error::new(
                x.iter()
                    .zip(&changed)
                    .map(|(&a, &b)| (a as f64 - b as f64).abs())
                    .collect(),
            );
            let r = crate::layer_reference::norm(&x, &gain);
            let a = crate::layer_reference::norm(&changed, &gain);
            let budget = norm(&p, &x, &gain, &e, &r).unwrap();
            let errors = r
                .iter()
                .zip(a)
                .map(|(&r, a)| (r as f64 - a as f64).abs())
                .collect::<Vec<_>>();
            assert!(errors.iter().zip(&budget.each).all(|(e, b)| e <= b));
            assert!(l2(&errors) <= budget.l2);
            if base == 0.0 {
                assert!(budget.each[0] > 0.07);
            }
        }
        p.body.clear();
        let x = vec![1.0; H];
        let r = crate::layer_reference::norm(&x, &gain);
        assert_eq!(
            norm(&p, &x, &gain, &Error::zero(H), &r).unwrap().each,
            vec![0.0; H]
        );
    }
}
