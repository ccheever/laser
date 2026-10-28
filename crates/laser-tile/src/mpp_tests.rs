use crate::lowered::*;
use crate::*;

fn gemm(source: &str, dims: [i64; 6]) -> Instance {
    let parameters = ["M", "N", "K", "BM", "BN", "BK"]
        .into_iter()
        .zip(dims)
        .map(|(n, v)| (n.into(), v))
        .collect();
    instantiate(&parse(source).unwrap(), &parameters).unwrap()
}
fn options() -> LoweringOptions {
    LoweringOptions {
        threads_per_threadgroup: 128,
        matmul: MatmulLowering::Mpp,
    }
}

#[test]
fn mpp_footprints_cover_the_complete_k_loop_and_ragged_intersection() {
    let instance = gemm(
        include_str!("../examples/gemm.tile"),
        [67, 71, 73, 64, 64, 32],
    );
    let program = lower(&instance, options()).unwrap();
    assert_eq!(program.threadgroup_bytes(), 0);
    let [
        Instruction::CooperativeMatmul {
            simdgroups,
            lhs,
            rhs,
            accumulator: None,
            result,
        },
    ] = program.body.as_slice()
    else {
        panic!("{program:?}");
    };
    assert_eq!(*simdgroups, 4);
    assert_eq!(
        (lhs.shape, rhs.shape, result.shape),
        ([64, 73], [73, 64], [64, 64])
    );
    assert_eq!(
        (lhs.bounds, rhs.bounds, result.bounds),
        ([67, 73], [73, 71], [67, 71])
    );
    assert_eq!(lhs.space, MemorySpace::Device);
    let msl = print_msl(&program).unwrap();
    assert!(msl.contains("execution_simdgroups<4>"));
    assert!(msl.contains("matmul2d_descriptor(64, 64, int(dynamic_extent), false, false, false"));
    assert_eq!(program.matrix_operations(), 1);
}

#[test]
fn mpp_stages_nonzero_initial_values_and_preserves_ineligible_fallback() {
    let source = include_str!("../examples/gemm.tile").replace("f32[BM, BN] 0", "f32[BM, BN] 2");
    let instance = gemm(&source, [13, 17, 19, 16, 16, 8]);
    let program = lower(&instance, options()).unwrap();
    assert!(program.threadgroup_bytes() > 0);
    assert!(print_msl(&program).unwrap().contains("mpp_acc.load(mpp_init)"));
    for (source, dims, threads) in [
        (source.clone(), [13, 17, 19, 16, 16, 8], 64),
        (source.replace("f16", "f32"), [13, 17, 19, 16, 16, 8], 128),
        (source.clone(), [13, 17, 19, 8, 8, 8], 128),
        (source, [13, 17, 19, 7, 9, 5], 128),
    ] {
        let program = lower(
            &gemm(&source, dims),
            LoweringOptions {
                threads_per_threadgroup: threads,
                ..options()
            },
        )
        .unwrap();
        assert_eq!(program.matrix_operations(), 0);
    }
}

#[test]
fn device_mpp_direct_and_staged_differential() {
    if std::env::var("LASER_TILE_DEVICE").as_deref() != Ok("1") {
        return;
    }
    for (dtype, rhs_type) in [
        ("f16", "f16"),
        ("bf16", "bf16"),
        ("f16", "bf16"),
        ("bf16", "f16"),
    ] {
        for dims in [
            [1, 1, 1, 64, 64, 32],
            [67, 71, 73, 64, 64, 32],
            [17, 19, 23, 32, 32, 16],
        ] {
            for initial in ["0", "2"] {
                let source = include_str!("../examples/gemm.tile")
                    .replace("f16", dtype)
                    .replace(&format!("read B: {dtype}"), &format!("read B: {rhs_type}"))
                    .replace("f32[BM, BN] 0", &format!("f32[BM, BN] {initial}"));
                // Nonzero initial values use staging; keep that schedule under 32 KiB.
                let dims = if initial == "2" {
                    [dims[0], dims[1], dims[2], 16, 16, 8]
                } else {
                    dims
                };
                let instance = gemm(&source, dims);
                let program = lower(&instance, options()).unwrap();
                let mut actual = synthetic_buffers(&instance);
                let envelope = comparison_envelopes(&instance, &program, &actual).unwrap();
                let mut reference = actual.clone();
                interpret(&instance, &mut reference).unwrap();
                let run = run_device(&program, &mut actual).unwrap();
                let comparison =
                    compare_outputs(&instance, &reference, &actual, &envelope).unwrap();
                eprintln!(
                    "MPP {dtype}/{rhs_type} {dims:?} init={initial}: {comparison:?}, GPU {} us",
                    run.device_seconds * 1e6
                );
            }
        }
    }
}

#[path = "../examples/gemm_reference/serial.rs"]
mod serial;

fn widened(buffer: &Buffer) -> Vec<f32> {
    match buffer {
        Buffer::F16(v) => v.iter().map(|v| f16_to_f32(*v)).collect(),
        Buffer::BF16(v) => v.iter().map(|v| bf16_to_f32(*v)).collect(),
        _ => unreachable!(),
    }
}

#[test]
fn full_output_oracle_matches_the_interpreter_order() {
    for dtype in ["f16", "bf16"] {
        let source = include_str!("../examples/gemm.tile").replace("f16", dtype);
        let instance = gemm(&source, [13, 17, 19, 8, 8, 8]);
        let mut reference = synthetic_buffers(&instance);
        let expected = serial::product(
            &widened(&reference["A"]),
            &widened(&reference["B"]),
            13,
            17,
            19,
        );
        interpret(&instance, &mut reference).unwrap();
        assert_eq!(reference["C"], Buffer::F32(expected));
    }
    // This sequence distinguishes increasing K from a reordered reduction.
    assert_eq!(
        serial::product(&[1.0; 4], &[1e20, 1.0, -1e20, 1.0], 1, 1, 4),
        [1.0]
    );
    // A fused multiply-add would leave a nonzero residual in the last term.
    assert_eq!(
        serial::product(&[-1.0, 1.0000001], &[1.0, 0.9999999], 1, 1, 2),
        [0.0]
    );
}

#[test]
fn device_mpp_prefill_shapes_and_large_ragged_differential() {
    if std::env::var("LASER_TILE_DEVICE").as_deref() != Ok("1") {
        return;
    }
    for dtype in ["f16", "bf16"] {
        for [m, n, k] in [
            [512, 2048, 2048],
            [512, 512, 2048],
            [512, 8192, 2048],
            [512, 2048, 8192],
            [513, 515, 2053],
        ] {
            let source = include_str!("../examples/gemm.tile").replace("f16", dtype);
            let instance = gemm(&source, [m, n, k, 64, 64, 32]);
            let program = lower(&instance, options()).unwrap();
            let mut actual = synthetic_buffers(&instance);
            let c = serial::product(
                &widened(&actual["A"]),
                &widened(&actual["B"]),
                m as usize,
                n as usize,
                k as usize,
            );
            let reference = Buffers::from([("C".into(), Buffer::F32(c))]);
            let envelopes = std::collections::BTreeMap::from([(
                "C".into(),
                Envelope::Tolerance {
                    absolute: 0.002,
                    relative: 0.0002,
                },
            )]);
            let run = run_device(&program, &mut actual).unwrap();
            let checked = compare_outputs(&instance, &reference, &actual, &envelopes).unwrap();
            eprintln!(
                "prefill MPP {dtype} {m}x{n}x{k}: {} outputs vs ascending-K fp32 reference, max error {}; envelope 0.002 + 0.0002*abs(reference); GPU {:.3} us",
                checked.elements,
                checked.maximum_absolute_error,
                run.device_seconds * 1e6
            );
        }
    }
}

#[test]
fn printer_rejects_mpp_k_regions_that_do_not_match_the_tensor_extent() {
    let instance = gemm(
        include_str!("../examples/gemm.tile"),
        [19, 21, 11, 16, 16, 8],
    );
    for (start, count) in [(-3, 5), (3, 5), (0, 5), (0, 16)] {
        let mut program = lower(&instance, options()).unwrap();
        let Instruction::CooperativeMatmul { lhs, rhs, .. } = &mut program.body[0] else {
            unreachable!()
        };
        lhs.shape[1] = count;
        rhs.shape[0] = count;
        lhs.origin[1] = Expression::Int(start);
        rhs.origin[0] = Expression::Int(start);
        assert_eq!(print_msl(&program).unwrap_err().code, "E_CHECK_COLLECTIVE");
    }
}

#[test]
fn device_mpp_accumulates_in_fp32() {
    if std::env::var("LASER_TILE_DEVICE").as_deref() != Ok("1") {
        return;
    }
    for dtype in ["f16", "bf16"] {
        let source = include_str!("../examples/gemm.tile").replace("f16", dtype);
        let instance = gemm(&source, [17, 19, 2048, 64, 64, 32]);
        let encode = if dtype == "f16" {
            f32_to_f16
        } else {
            f32_to_bf16
        };
        let make = |v: Vec<u16>| {
            if dtype == "f16" {
                Buffer::F16(v)
            } else {
                Buffer::BF16(v)
            }
        };
        let b = (0..2048)
            .flat_map(|k| {
                std::iter::repeat_n(
                    encode(if k == 0 {
                        2048.0
                    } else if k == 2047 {
                        -2048.0
                    } else {
                        0.125
                    }),
                    19,
                )
            })
            .collect();
        let mut buffers = Buffers::from([
            ("A".into(), make(vec![encode(1.0); 17 * 2048])),
            ("B".into(), make(b)),
            ("C".into(), Buffer::F32(vec![f32::NAN; 17 * 19])),
        ]);
        let program = lower(&instance, options()).unwrap();
        run_device(&program, &mut buffers).unwrap();
        assert_eq!(buffers["C"], Buffer::F32(vec![255.75; 17 * 19]));
    }
}
