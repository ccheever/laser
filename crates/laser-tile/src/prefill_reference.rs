//! Ascending fp32 FMA reference; casts are schedule approximations, not semantics.
use crate::layer_reference::{floats, halves, norm, weights};
use crate::prefill::{F, H, M, Stage};
use crate::*;
use std::{fs, path::Path};
pub fn read_fixture(directory: &Path) -> Result<Buffers> {
    let mut b = Buffers::new();
    for (name, e, ext) in [
        ("qkv", ElementType::Q4B32, "q4"),
        ("o", ElementType::Q4B32, "q4"),
        ("gu", ElementType::Q4B32, "q4"),
        ("down", ElementType::Q4B32, "q4"),
        ("x", ElementType::F32, "f32"),
        ("g1", ElementType::F32, "f32"),
        ("g2", ElementType::F32, "f32"),
        ("trig", ElementType::F32, "f32"),
    ] {
        b.insert(
            name.into(),
            buffer_from_bytes(
                e,
                &fs::read(directory.join(format!("{name}.{ext}")))
                    .map_err(crate::host::io_error)?,
            )?,
        );
    }
    Ok(b)
}
/// Full stable softmax: ascending dimension FMA, ascending-token denominator,
/// then ascending-token FMA of normalized probabilities times fp16 values.
pub fn attention(q: &[f32], keys: &[u16], values: &[u16], m: usize) -> Vec<f32> {
    let mut out = vec![0.; m * H];
    for t in 0..m {
        for h in 0..32 {
            let mut scores = vec![0.; t + 1];
            let mut maximum = f32::NEG_INFINITY;
            for (j, s) in scores.iter_mut().enumerate() {
                let mut dot = 0.;
                for d in 0..64 {
                    dot = q[t * H + h * 64 + d]
                        .mul_add(f16_to_f32(keys[((h / 4) * m + j) * 64 + d]), dot);
                }
                *s = dot * 0.125;
                maximum = maximum.max(*s);
            }
            let mut den = 0.;
            for s in &mut scores {
                *s = (*s - maximum).exp();
                den += *s;
            }
            for d in 0..64 {
                let mut y = 0.;
                for (j, s) in scores.iter().enumerate() {
                    y = (s / den).mul_add(f16_to_f32(values[((h / 4) * m + j) * 64 + d]), y);
                }
                out[t * H + h * 64 + d] = y;
            }
        }
    }
    out
}
pub fn reference_stage(stage: Stage, b: &mut Buffers) -> Result<()> {
    use Stage::*;
    match stage {
        Norm1 | Norm2 => {
            let (x, g, y) = if stage == Norm1 {
                ("x", "g1", "norm1")
            } else {
                ("resid", "g2", "norm2")
            };
            let mut out = Vec::with_capacity(M * H);
            for row in floats(b, x)?.as_chunks::<H>().0 {
                out.extend(norm(row, floats(b, g)?));
            }
            b.insert(y.into(), Buffer::F32(out));
        }
        Qkv | O | Gu | Down => {
            let (w, x, y, n) = match stage {
                Qkv => ("qkv", "norm1", "qkv_raw", 3072),
                O => ("o", "attn", "o_raw", H),
                Gu => ("gu", "norm2", "gu_raw", 2 * F),
                Down => ("down", "ff", "down_raw", H),
                _ => unreachable!(),
            };
            let k = if stage == Down { F } else { H };
            let out = matmul(weights(b, w)?, floats(b, x)?, n, k);
            b.insert(y.into(), Buffer::F32(out));
        }
        RopeCache => {
            let raw = floats(b, "qkv_raw")?;
            let trig = floats(b, "trig")?;
            let mut q = vec![0.; M * H];
            let mut kc = vec![0; 8 * M * 64];
            let mut vc = kc.clone();
            for t in 0..M {
                for h in 0..40 {
                    for j in 0..32 {
                        let a = raw[t * 3072 + h * 64 + j];
                        let bb = raw[t * 3072 + h * 64 + j + 32];
                        let c = trig[t * 64 + j];
                        let s = trig[t * 64 + j + 32];
                        let (r0, r1) = (a * c - bb * s, a * s + bb * c);
                        if h < 32 {
                            q[t * H + h * 64 + j] = r0;
                            q[t * H + h * 64 + j + 32] = r1;
                        } else {
                            let i = ((h - 32) * M + t) * 64 + j;
                            kc[i] = f32_to_f16(r0);
                            kc[i + 32] = f32_to_f16(r1);
                        }
                    }
                }
                for h in 0..8 {
                    for d in 0..64 {
                        vc[(h * M + t) * 64 + d] = f32_to_f16(raw[t * 3072 + H + 512 + h * 64 + d]);
                    }
                }
            }
            b.extend([
                ("q".into(), Buffer::F32(q)),
                ("kc".into(), Buffer::F16(kc)),
                ("vc".into(), Buffer::F16(vc)),
            ]);
        }
        Attend => {
            let out = attention(floats(b, "q")?, halves(b, "kc")?, halves(b, "vc")?, M);
            b.insert("attn".into(), Buffer::F32(out));
        }
        Residual1 | Residual2 => {
            let (a, x, y) = if stage == Residual1 {
                ("o_raw", "x", "resid")
            } else {
                ("down_raw", "resid", "out")
            };
            let out = floats(b, a)?
                .iter()
                .zip(floats(b, x)?)
                .map(|(a, b)| a + b)
                .collect();
            b.insert(y.into(), Buffer::F32(out));
        }
        Silu => {
            let mut out = Vec::with_capacity(M * F);
            for row in floats(b, "gu_raw")?.as_chunks::<{ 2 * F }>().0 {
                for i in 0..F {
                    out.push((row[i] / (1. + (-row[i]).exp())) * row[F + i]);
                }
            }
            b.insert("ff".into(), Buffer::F32(out));
        }
        CastAttention | DequantQkv | DequantO | DequantGu | DequantDown => (),
    }
    Ok(())
}
pub fn interpret(b: &mut Buffers) -> Result<()> {
    use Stage::*;
    for stage in [
        Norm1, Qkv, RopeCache, Attend, O, Residual1, Norm2, Gu, Silu, Down, Residual2,
    ] {
        reference_stage(stage, b)?;
    }
    Ok(())
}

/// Output coordinates are independent vector lanes. Only K is a reduction,
/// and each coordinate executes the reference's ascending fp32 FMA sequence.
pub(crate) fn matmul(w: &[Q4Block], x: &[f32], n: usize, k: usize) -> Vec<f32> {
    let mut xt = vec![0.; M * k];
    for t in 0..M {
        for j in 0..k {
            xt[j * M + t] = x[t * k + j];
        }
    }
    let mut yt = vec![0.; M * n];
    let chunk = n.div_ceil(8);
    std::thread::scope(|scope| {
        for (part, rows) in yt.chunks_mut(chunk * M).enumerate() {
            let xt = &xt;
            scope.spawn(move || {
                for (local, out) in rows.chunks_mut(M).enumerate() {
                    let row = part * chunk + local;
                    for block in 0..k / 32 {
                        for (j, weight) in w[row * (k / 32) + block]
                            .dequantize()
                            .into_iter()
                            .enumerate()
                        {
                            let col = block * 32 + j;
                            for (o, &a) in out.iter_mut().zip(&xt[col * M..(col + 1) * M]) {
                                *o = weight.mul_add(a, *o);
                            }
                        }
                    }
                }
            });
        }
    });
    let mut out = vec![0.; M * n];
    for t in 0..M {
        for r in 0..n {
            out[t * n + r] = yt[r * M + t];
        }
    }
    out
}
