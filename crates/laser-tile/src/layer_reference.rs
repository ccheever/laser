//! Named graph operations of the tile reference interpreter. Ordered fp32 FMA
//! for dot/norm is explicit here (generic tile Matmul uses separate mul/add).
use crate::layer::{CAPACITY, F, H, LEN, Op, Schedule};
use crate::*;
use std::{fs, path::Path};
fn s(x: &str) -> String {
    x.into()
}
pub fn reference_ops() -> Vec<Op> {
    vec![
        Op::Norm {
            input: s("x"),
            gain: s("g1"),
            output: s("norm1"),
        },
        Op::Gemv {
            weights: s("qkv"),
            input: s("norm1"),
            output: s("qkv_raw"),
            rows: 3072,
            k: H,
        },
        Op::RopeAppend {
            input: s("qkv_raw"),
            query: s("q"),
            keys: s("kc"),
            values: s("vc"),
            trig: s("trig"),
            len: LEN,
        },
        Op::Attend {
            query: s("q"),
            keys: s("kc"),
            values: s("vc"),
            output: s("attn"),
        },
        Op::Gemv {
            weights: s("o"),
            input: s("attn"),
            output: s("o_raw"),
            rows: H,
            k: H,
        },
        Op::Residual {
            input: s("o_raw"),
            residual: s("x"),
            output: s("resid"),
        },
        Op::Norm {
            input: s("resid"),
            gain: s("g2"),
            output: s("norm2"),
        },
        Op::Gemv {
            weights: s("gu"),
            input: s("norm2"),
            output: s("gu_raw"),
            rows: 2 * F,
            k: H,
        },
        Op::SiluMultiply {
            input: s("gu_raw"),
            output: s("ff"),
        },
        Op::Gemv {
            weights: s("down"),
            input: s("ff"),
            output: s("down_raw"),
            rows: H,
            k: F,
        },
        Op::Residual {
            input: s("down_raw"),
            residual: s("resid"),
            output: s("out"),
        },
    ]
}
pub(crate) fn floats<'a>(b: &'a Buffers, n: &str) -> Result<&'a [f32]> {
    match b.get(n) {
        Some(Buffer::F32(x)) => Ok(x),
        _ => Err(Diagnostic::new("E_BINDING", format!("missing fp32 {n}"))),
    }
}
pub(crate) fn halves<'a>(b: &'a Buffers, n: &str) -> Result<&'a [u16]> {
    match b.get(n) {
        Some(Buffer::F16(x)) => Ok(x),
        _ => Err(Diagnostic::new("E_BINDING", format!("missing fp16 {n}"))),
    }
}
pub(crate) fn weights<'a>(b: &'a Buffers, n: &str) -> Result<&'a [Q4Block]> {
    match b.get(n) {
        Some(Buffer::Q4B32(x)) => Ok(x),
        _ => Err(Diagnostic::new("E_BINDING", format!("missing q4 {n}"))),
    }
}
pub(crate) fn norm(x: &[f32], g: &[f32]) -> Vec<f32> {
    let sum = x.iter().fold(0.0f32, |a, &x| x.mul_add(x, a));
    let inv = 1.0 / (sum / x.len() as f32 + 1e-5).sqrt();
    x.iter().zip(g).map(|(&x, &g)| (x * inv) * g).collect()
}
pub(crate) fn gemv(w: &[Q4Block], x: &[f32], rows: usize) -> Vec<f32> {
    let blocks = x.len() / 32;
    (0..rows)
        .map(|r| {
            let mut a = 0.0;
            for b in 0..blocks {
                for (j, wt) in w[r * blocks + b].dequantize().into_iter().enumerate() {
                    a = wt.mul_add(x[b * 32 + j], a);
                }
            }
            a
        })
        .collect()
}
pub(crate) fn interpret_op(op: &Op, b: &mut Buffers) -> Result<()> {
    let put = match op {
        Op::Norm {
            input,
            gain,
            output,
        } => Some((output.clone(), norm(floats(b, input)?, floats(b, gain)?))),
        Op::Gemv {
            weights: w,
            input,
            output,
            rows,
            k,
        } => {
            let x = floats(b, input)?;
            let w = weights(b, w)?;
            if x.len() != *k || w.len() != rows * k / 32 {
                return Err(Diagnostic::new(
                    "E_BINDING",
                    "wrong ordered GEMV dimensions",
                ));
            }
            Some((output.clone(), gemv(w, x, *rows)))
        }
        Op::Residual {
            input,
            residual,
            output,
        } => Some((
            output.clone(),
            floats(b, input)?
                .iter()
                .zip(floats(b, residual)?)
                .map(|(x, y)| x + y)
                .collect(),
        )),
        Op::SiluMultiply { input, output } => {
            let both = floats(b, input)?;
            Some((
                output.clone(),
                (0..F)
                    .map(|i| (both[i] / (1.0 + (-both[i]).exp())) * both[F + i])
                    .collect(),
            ))
        }
        Op::RopeAppend {
            input,
            query,
            keys,
            values,
            trig,
            len,
        } => {
            if *len >= CAPACITY {
                return Err(Diagnostic::new(
                    "E_BINDING",
                    "KV append position out of range",
                ));
            }
            let raw = floats(b, input)?;
            let trig = floats(b, trig)?;
            let mut q = raw[..H].to_vec();
            let mut k = raw[H..H + 512].to_vec();
            for x in [&mut q, &mut k] {
                for h in 0..x.len() / 64 {
                    for j in 0..32 {
                        let a = x[h * 64 + j];
                        let bb = x[h * 64 + j + 32];
                        x[h * 64 + j] = a * trig[j] - bb * trig[j + 32];
                        x[h * 64 + j + 32] = a * trig[j + 32] + bb * trig[j];
                    }
                }
            }
            let mut kc = halves(b, keys)?.to_vec();
            let mut vc = halves(b, values)?.to_vec();
            for h in 0..8 {
                for j in 0..64 {
                    let dst = (h * CAPACITY + len) * 64 + j;
                    kc[dst] = f32_to_f16(k[h * 64 + j]);
                    vc[dst] = f32_to_f16(raw[H + 512 + h * 64 + j]);
                }
            }
            b.insert(keys.clone(), Buffer::F16(kc));
            b.insert(values.clone(), Buffer::F16(vc));
            Some((query.clone(), q))
        }
        Op::Attend {
            query,
            keys,
            values,
            output,
        } => {
            let mut args = Buffers::from([
                ("q".into(), b[query].clone()),
                ("kc".into(), b[keys].clone()),
                ("vc".into(), b[values].clone()),
                ("out".into(), Buffer::F32(vec![0.0; H])),
            ]);
            interpret(
                &crate::layer::attention_instance(Schedule::default())?,
                &mut args,
            )?;
            b.insert(output.clone(), args.remove("out").unwrap());
            None
        }
    };
    if let Some((n, x)) = put {
        if x.iter().any(|x| !x.is_finite()) {
            return Err(Diagnostic::new("E_LAYER_NUMERIC", "nonfinite graph result"));
        }
        b.insert(n, Buffer::F32(x));
    }
    Ok(())
}
pub fn interpret_layer(ops: &[Op], b: &mut Buffers) -> Result<()> {
    if ops != reference_ops() {
        return Err(Diagnostic::new("E_LAYER_GRAPH", "unsupported decode graph"));
    }
    validate_inputs(b)?;
    for op in ops {
        crate::interpret::interpret_layer_op(op, b)?;
    }
    Ok(())
}
/// Read the exact seed/weights/trigonometric table emitted by decode_reference.h.
pub fn read_fixture(path: &Path) -> Result<Buffers> {
    let mut b = Buffers::new();
    for (name, ext, ty) in [
        ("x", "f32", ElementType::F32),
        ("g1", "f32", ElementType::F32),
        ("g2", "f32", ElementType::F32),
        ("trig", "f32", ElementType::F32),
        ("kc", "f16", ElementType::F16),
        ("vc", "f16", ElementType::F16),
        ("qkv", "q4", ElementType::Q4B32),
        ("o", "q4", ElementType::Q4B32),
        ("gu", "q4", ElementType::Q4B32),
        ("down", "q4", ElementType::Q4B32),
    ] {
        b.insert(
            name.into(),
            buffer_from_bytes(
                ty,
                &fs::read(path.join(format!("{name}.{ext}"))).map_err(crate::host::io_error)?,
            )?,
        );
    }
    Ok(b)
}

fn validate_inputs(b: &Buffers) -> Result<()> {
    for (name, len) in [("x", H), ("g1", H), ("g2", H), ("trig", 64)] {
        let a = floats(b, name)?;
        if a.len() != len || a.iter().any(|v| !v.is_finite()) {
            return Err(Diagnostic::new(
                "E_BINDING",
                format!("invalid finite {name} length/data"),
            ));
        }
    }
    for (name, rows, k) in [
        ("qkv", 3072, H),
        ("o", H, H),
        ("gu", 2 * F, H),
        ("down", H, F),
    ] {
        let a = weights(b, name)?;
        if a.len() != rows * k / 32 || a.iter().any(|v| !f16_to_f32(v.scale).is_finite()) {
            return Err(Diagnostic::new(
                "E_BINDING",
                format!("invalid finite {name} weights"),
            ));
        }
    }
    for name in ["kc", "vc"] {
        let a = halves(b, name)?;
        if a.len() != 8 * CAPACITY * 64 || a.iter().any(|v| !f16_to_f32(*v).is_finite()) {
            return Err(Diagnostic::new(
                "E_BINDING",
                format!("invalid finite {name} cache"),
            ));
        }
    }
    Ok(())
}
