//! Fast ordered oracles for recognized products; other programs use Pilot's
//! tile interpreter. These are references, never candidate selection rules.
use crate::*;

pub(crate) fn key(instance: &Instance) -> String {
    if is_gemm(instance) {
        format!(
            "gemm:{:?}:{:?}",
            instance.buffer_types(),
            instance.kernel().buffers
        )
    } else if let Some(p) = gemv::plan(
        instance,
        LoweringOptions {
            threads_per_threadgroup: 32,
            matmul: crate::lowered::MatmulLowering::Simdgroup,
        },
    ) {
        format!(
            "gemv:{}:{}:{}:{}:{}:{}:{}",
            p.weights, p.input, p.output, p.rows, p.blocks, p.k, p.padded_k
        )
    } else {
        format!("{:?}:{:?}", instance.kernel(), instance.parameters())
    }
}

fn is_gemm(instance: &Instance) -> bool {
    [
        include_str!("../examples/gemm.tile"),
        include_str!("../examples/gemm_bf16.tile"),
    ]
    .iter()
    .any(|s| parse(s).is_ok_and(|k| &k == instance.kernel()))
}

pub(crate) fn reference(instance: &Instance, inputs: &Buffers) -> Result<Buffers> {
    if is_gemm(instance) {
        let widen = |b: &Buffer| match b {
            Buffer::F16(v) => v.iter().map(|x| f16_to_f32(*x)).collect::<Vec<_>>(),
            Buffer::BF16(v) => v.iter().map(|x| bf16_to_f32(*x)).collect(),
            _ => unreachable!(),
        };
        let [m, k] = instance.buffer_types()["A"].shape;
        let n = instance.buffer_types()["B"].shape[1];
        return Ok(Buffers::from([(
            "C".into(),
            Buffer::F32(product(&widen(&inputs["A"]), &widen(&inputs["B"]), m, n, k)),
        )]));
    }
    if let Some(p) = gemv::plan(
        instance,
        LoweringOptions {
            threads_per_threadgroup: 32,
            matmul: crate::lowered::MatmulLowering::Simdgroup,
        },
    ) {
        let (Buffer::Q4B32(w), Buffer::F32(x)) = (&inputs[&p.weights], &inputs[&p.input]) else {
            unreachable!()
        };
        let mut y = vec![0.0f32; p.rows];
        for (row, out) in y.iter_mut().enumerate() {
            for block in 0..p.blocks {
                for (j, value) in w[row * p.blocks + block]
                    .dequantize()
                    .into_iter()
                    .enumerate()
                {
                    *out += value * x.get(block * 32 + j).copied().unwrap_or(0.0);
                }
            }
            // Match the interpreter's masked positive-zero padding too.
            for _ in p.blocks * 32..p.padded_k {
                *out += 0.0;
            }
        }
        return Ok(Buffers::from([(p.output, Buffer::F32(y))]));
    }
    let mut output = inputs.clone();
    interpret(instance, &mut output)?;
    Ok(output)
}

// Threads own disjoint rows; only independent columns may vectorize. Separate
// fp32 multiply/add and ascending K are the interpreter's reference order.
pub(crate) fn product(a: &[f32], b: &[f32], m: usize, n: usize, k: usize) -> Vec<f32> {
    assert_eq!(a.len(), m * k);
    assert_eq!(b.len(), k * n);
    let mut c = vec![0.0; m * n];
    let rows = m.div_ceil(8);
    std::thread::scope(|scope| {
        for (aa, cc) in a.chunks(rows * k).zip(c.chunks_mut(rows * n)) {
            scope.spawn(move || {
                for (ar, cr) in aa.chunks_exact(k).zip(cc.chunks_exact_mut(n)) {
                    for (&av, br) in ar.iter().zip(b.chunks_exact(n)) {
                        for (cv, &bv) in cr.iter_mut().zip(br) {
                            *cv += av * bv;
                        }
                    }
                }
            });
        }
    });
    c
}
