//! Reference-centred affine propagation across the FFN. Carrying the signed
//! first-order map avoids discarding cancellation at each consecutive GEMV.
//! Nonlinear Taylor remainders and every local rounding budget stay explicit.
use super::{Error, PAD, checked, l2, matrix_norm};
use crate::layer::{F, H};
use crate::layer_reference::{floats, weights};
use crate::*;

pub(super) fn propagate(
    input: &Buffers,
    reference: &Buffers,
    resid: &Error,
    norm: &Error,
    gu: &Error,
    ff: &Error,
    down: &Error,
    out: &Error,
) -> Result<Vec<f64>> {
    let x = floats(reference, "resid")?;
    let gain = floats(input, "g2")?;
    let gateup = floats(reference, "gu_raw")?;
    let wgu = weights(input, "gu")?
        .iter()
        .flat_map(|b| b.dequantize().map(f64::from))
        .collect::<Vec<_>>();
    let wd = weights(input, "down")?
        .iter()
        .flat_map(|b| b.dequantize().map(f64::from))
        .collect::<Vec<_>>();
    let mut slope_g = vec![0.0; F];
    let mut slope_u = vec![0.0; F];
    for i in 0..F {
        let a = gateup[i] as f64;
        let b = gateup[F + i] as f64;
        let sigmoid = 1.0 / (1.0 + (-a).exp());
        slope_g[i] = b * (sigmoid + a * sigmoid * (1.0 - sigmoid));
        slope_u[i] = a * sigmoid;
    }
    let mut weighted = wd.clone();
    for row in weighted.chunks_exact_mut(F) {
        for j in 0..F {
            row[j] *= slope_g[j];
        }
    }
    let mut jacobian = matrix_norm::product(&weighted, &wgu[..F * H], H, H, F, false, false);
    for (i, row) in weighted.chunks_exact_mut(F).enumerate() {
        for j in 0..F {
            row[j] = wd[i * F + j] * slope_u[j];
        }
    }
    let second = matrix_norm::product(&weighted, &wgu[F * H..], H, H, F, false, false);
    for (a, b) in jacobian.iter_mut().zip(second) {
        *a += b;
    }
    let refnorm = l2(&x.iter().map(|&v| v as f64).collect::<Vec<_>>());
    let eps = 1e-5f32 as f64;
    let denom = x.iter().map(|&x| (x as f64).powi(2)).sum::<f64>() / H as f64 + eps;
    let denom_lo = (refnorm / PAD / PAD - resid.l2).max(0.0).powi(2) / H as f64 / PAD + eps;
    let inv = 1.0 / denom.sqrt();
    let gainmax = gain.iter().map(|&x| (x as f64).abs()).fold(0.0, f64::max);
    // ||D^2 RMSNorm(x)[d,d]|| <= 6*max|gain|/(sqrt(H)*D)*||d||^2.
    let norm_remainder = 3.0 * gainmax / (H as f64).sqrt() / denom_lo * resid.l2.powi(2) * PAD;
    let norm_extra = norm_remainder + l2(&norm.local);
    let mut result = vec![0.0; H];
    // Uniform entrywise error of the two f64 matrix products and the f64
    // sigmoid slopes. This deliberately uses absolute row/column norms.
    let max_column = (0..H)
        .map(|j| (0..2 * F).map(|i| wgu[i * H + j].abs()).sum::<f64>() * PAD)
        .fold(0.0, f64::max);
    let max_slope = slope_g
        .iter()
        .chain(&slope_u)
        .map(|v| v.abs())
        .fold(1.0, f64::max);
    for i in 0..H {
        let row = &jacobian[i * H..(i + 1) * H];
        let downrow = &wd[i * F..(i + 1) * F];
        let maxweight = downrow.iter().map(|v| v.abs()).fold(0.0, f64::max);
        let entry_error = (PAD - 1.0) * maxweight * max_slope * max_column;
        let rownorm = l2(row) + (H as f64).sqrt() * entry_error;
        let dot = (0..H)
            .map(|j| row[j] * gain[j] as f64 * x[j] as f64)
            .sum::<f64>();
        let mut linear_box = 0.0;
        let mut linear2 = 0.0;
        for j in 0..H {
            let a = row[j] * gain[j] as f64 * inv
                - dot * x[j] as f64 / (H as f64 * denom * denom.sqrt())
                + if i == j { 1.0 } else { 0.0 };
            linear_box += a.abs() * resid.each[j];
            linear2 += a * a;
        }
        let linear = (linear_box * PAD).min((linear2 * PAD).sqrt() * resid.l2 * PAD)
            + (H as f64).sqrt() * entry_error * gainmax / denom_lo.sqrt() * resid.l2;
        let mut numerical = 0.0;
        let mut remainder_box = 0.0;
        let mut remainder_factor = 0.0f64;
        for j in 0..F {
            let w = downrow[j].abs();
            let slope_error = (PAD - 1.0) * max_slope;
            numerical += w
                * ((slope_g[j].abs() + slope_error) * gu.local[j]
                    + (slope_u[j].abs() + slope_error) * gu.local[F + j]
                    + ff.local[j]);
            let a = 0.375 * (gateup[F + j] as f64).abs();
            remainder_box += w * (a * gu.each[j].powi(2) + 1.25 * gu.each[j] * gu.each[F + j]);
            // Largest eigenvalue of [[a, 5/8],[5/8, 0]].
            remainder_factor = remainder_factor.max(w * (a + (a * a + 1.5625).sqrt()) / 2.0);
        }
        let nonlinear = (remainder_box * PAD).min(remainder_factor * gu.l2.powi(2) * PAD);
        result[i] = linear
            + rownorm * norm_extra
            + numerical * PAD
            + nonlinear
            + down.local[i]
            + out.local[i];
        // Host evaluation errors in slopes, projection, norms and additions.
        result[i] += (PAD - 1.0) * (1.0 + rownorm) * (1.0 + refnorm + resid.l2 + gu.l2)
            + 16.0 * (PAD - 1.0) * (1.0 + rownorm * gainmax / denom_lo.sqrt()) * resid.l2;
    }
    checked(floats(reference, "out")?, result, "affine FFN")
}
