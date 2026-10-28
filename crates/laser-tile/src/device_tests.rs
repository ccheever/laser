use crate::*;
use std::collections::BTreeMap;

fn instance(text: &str, params: &[(&str, i64)]) -> Instance {
    instantiate(
        &parse(text).unwrap(),
        &params.iter().map(|(n, v)| (n.to_string(), *v)).collect(),
    )
    .unwrap()
}
fn differential(instance: Instance, threads: usize, matrices: bool, envelope: Envelope) {
    let buffers = synthetic_buffers(&instance);
    differential_buffers(instance, threads, matrices, buffers, envelope);
}
fn differential_buffers(
    instance: Instance,
    threads: usize,
    matrices: bool,
    mut device: Buffers,
    envelope: Envelope,
) -> Comparison {
    let program = lower(
        &instance,
        LoweringOptions {
            threads_per_threadgroup: threads,
            matmul: if matrices {
                lowered::MatmulLowering::Simdgroup
            } else {
                lowered::MatmulLowering::Scalar
            },
        },
    )
    .unwrap();
    let mut reference = device.clone();
    interpret(&instance, &mut reference).unwrap();
    let run = run_device(&program, &mut device).unwrap();
    let envelopes = if crate::gemv_envelope::has_sum(&program.body) {
        comparison_envelopes(&instance, &program, &device).unwrap()
    } else {
        instance
            .kernel()
            .buffers
            .iter()
            .map(|b| (b.name.clone(), envelope))
            .collect::<BTreeMap<_, _>>()
    };
    let comparison = compare_outputs(&instance, &reference, &device, &envelopes).unwrap();
    assert!(run.gpu_start_seconds > 0.0 && run.device_seconds > 0.0);
    eprintln!(
        "{} params={:?} threads={} matrices={} shared={} bytes: {} elements, max error {}, GPU {:.3} us on {}",
        instance.kernel().name,
        instance.parameters(),
        threads,
        program.matrix_operations(),
        program.threadgroup_bytes(),
        comparison.elements,
        comparison.maximum_absolute_error,
        run.device_seconds * 1e6,
        run.device
    );
    comparison
}

#[test]
fn device_examples() {
    if std::env::var("LASER_TILE_DEVICE").as_deref() != Ok("1") {
        return;
    }
    let exact = Envelope::BitExact;
    for (n, bn, t) in [(1, 1, 1), (37, 8, 32), (19, 64, 64)] {
        differential(
            instance(
                include_str!("../examples/vector_add.tile"),
                &[("N", n), ("BN", bn)],
            ),
            t,
            true,
            exact,
        );
    }
    for (m, n, bm, bk, t) in [(1, 1, 1, 1, 1), (7, 19, 3, 4, 32), (3, 5, 8, 16, 64)] {
        differential(
            instance(
                include_str!("../examples/row_sum.tile"),
                &[("M", m), ("N", n), ("BM", bm), ("BK", bk)],
            ),
            t,
            true,
            exact,
        );
    }
    for (m, n, bm, bn, t) in [(1, 1, 1, 1, 1), (19, 7, 4, 3, 32), (5, 3, 16, 8, 64)] {
        differential(
            instance(
                include_str!("../examples/column_sum.tile"),
                &[("M", m), ("N", n), ("BM", bm), ("BN", bn)],
            ),
            t,
            true,
            exact,
        );
    }
    for (m, n, k, bm, bn, bk, t) in [
        (1, 1, 1, 1, 1, 1, 1),
        (7, 9, 13, 4, 3, 5, 32),
        (13, 17, 19, 8, 16, 8, 32),
        (3, 5, 7, 16, 16, 16, 64),
        (17, 9, 23, 16, 8, 16, 128),
    ] {
        let inst = instance(
            include_str!("../examples/gemm.tile"),
            &[
                ("M", m),
                ("N", n),
                ("K", k),
                ("BM", bm),
                ("BN", bn),
                ("BK", bk),
            ],
        );
        let terms = (k as usize).div_ceil(bk as usize) * bk as usize;
        let tolerance = if bm % 8 == 0 && bn % 8 == 0 && bk % 8 == 0 {
            fp32_product_envelope(terms, 1.0, 0.0).unwrap()
        } else {
            exact
        };
        differential(inst, t, true, tolerance);
    }
    for (m, q, bm, bb, t) in [(1, 1, 1, 1, 1), (7, 3, 4, 2, 32), (3, 5, 8, 8, 64)] {
        differential(
            instance(
                include_str!("../examples/q4_matvec.tile"),
                &[("M", m), ("Q", q), ("BM", bm), ("BB", bb)],
            ),
            t,
            true,
            exact,
        );
    }
}

#[path = "tests/device_numeric.rs"]
mod numeric;
