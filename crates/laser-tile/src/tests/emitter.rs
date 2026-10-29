use crate::lowered::{Expression as X, Instruction as S};
use crate::*;
use std::collections::BTreeMap;

fn instance(text: &str, values: &[(&str, i64)]) -> Instance {
    instantiate(
        &parse(text).unwrap(),
        &values.iter().map(|(n, v)| (n.to_string(), *v)).collect(),
    )
    .unwrap()
}
fn gemm() -> Instance {
    instance(
        include_str!("../../examples/gemm.tile"),
        &[
            ("M", 17),
            ("N", 19),
            ("K", 23),
            ("BM", 16),
            ("BN", 8),
            ("BK", 16),
        ],
    )
}
fn options(threads: usize, matrices: bool) -> LoweringOptions {
    LoweringOptions {
        threads_per_threadgroup: threads,
        matmul: if matrices {
            lowered::MatmulLowering::Simdgroup
        } else {
            lowered::MatmulLowering::Scalar
        },
    }
}

#[test]
fn matrix_schedule_and_scalar_fallback_are_visible_in_last_stage() {
    let inst = gemm();
    let scalar = lower(&inst, options(64, false)).unwrap();
    let simd = lower(&inst, options(64, true)).unwrap();
    let partial_group = lower(&inst, options(7, true)).unwrap();
    assert_eq!(scalar.matrix_operations(), 0);
    assert_eq!(simd.matrix_operations(), 1);
    assert_eq!(partial_group.matrix_operations(), 0);
    assert!(
        !print_msl(&scalar)
            .unwrap()
            .contains("simdgroup_multiply_accumulate(")
    );
    assert!(
        print_msl(&simd)
            .unwrap()
            .contains("simdgroup_multiply_accumulate(")
    );
    let different_shape = instance(
        include_str!("../../examples/gemm.tile"),
        &[
            ("M", 17),
            ("N", 19),
            ("K", 23),
            ("BM", 16),
            ("BN", 7),
            ("BK", 16),
        ],
    );
    assert_eq!(
        lower(&different_shape, options(64, true))
            .unwrap()
            .matrix_operations(),
        0
    );
}

#[test]
fn printer_prints_the_inspected_program_after_mutation() {
    let mut program = lower(&gemm(), options(32, true)).unwrap();
    program.entry = "changed_entry".into();
    program.body = vec![
        S::Store {
            buffer: "d_C".into(),
            index: X::Int(3),
            value: X::F32Bits(0x3f800000),
        },
        S::Barrier,
    ];
    assert_eq!(print_msl(&program).unwrap_err().code, "E_CHECK_OWNERSHIP");
    let text = print_msl_debug_unchecked(&program);
    assert!(text.contains("kernel void changed_entry("));
    assert!(text.contains("d_C[3L] = as_type<float>(0x3f800000u);"));
    assert_eq!(text.matches("threadgroup_barrier(").count(), 1);
    assert!(!text.contains("simdgroup_multiply_accumulate("));
}

#[test]
fn resource_and_runtime_error_boundaries_are_diagnostics() {
    let inst = gemm();
    for threads in [0, 1025] {
        assert_eq!(
            lower(&inst, options(threads, true)).unwrap_err().code,
            "E_SCHEDULE"
        );
    }
    let huge = instance(
        include_str!("../../examples/gemm.tile"),
        &[
            ("M", 1),
            ("N", 1),
            ("K", 1),
            ("BM", 128),
            ("BN", 128),
            ("BK", 128),
        ],
    );
    assert_eq!(
        lower(&huge, options(32, true)).unwrap_err().code,
        "E_RESOURCE"
    );
    let source = include_str!("../../examples/vector_add.tile")
        .replace("f32", "i32")
        .replace("add a, b", "div a, b");
    let division = instance(&source, &[("N", 3), ("BN", 4)]);
    assert_eq!(
        lower(&division, options(32, true)).unwrap_err().code,
        "E_UNSUPPORTED"
    );
    let program = lower(&inst, options(32, true)).unwrap();
    let mut buffers = synthetic_buffers(&inst);
    buffers.insert("A".into(), Buffer::F16(vec![0]));
    // Binding failure occurs before clang or GPU access, including on Linux.
    assert_eq!(
        run_device(&program, &mut buffers).unwrap_err().code,
        "E_BINDING"
    );
}

#[test]
fn affine_cancellation_is_normalized_before_printing() {
    let source = include_str!("../../examples/vector_add.tile").replace(
        "load A [pid0,",
        "load A [pid0 + (pid1 * 9223372036854775807 - pid1 * 9223372036854775807),",
    );
    let inst = instance(&source, &[("N", 19), ("BN", 8)]);
    let program = lower(&inst, options(32, true)).unwrap();
    assert!(!print_msl(&program).unwrap().contains("9223372036854775807"));
}

#[test]
fn wire_encoding_preserves_payloads_signed_zeros_and_q4_layout() {
    let buffers = [
        Buffer::F32(vec![-0.0, f32::from_bits(0xff800001), f32::from_bits(1)]),
        Buffer::F16(vec![1, 0x8000, 0x7c01, 0xffff]),
        Buffer::BF16(vec![1, 0x8000, 0x7f81, 0xffff]),
        Buffer::I32(vec![i32::MIN, -1, i32::MAX]),
        Buffer::U8(vec![0, 255]),
        Buffer::Q4B32(vec![Q4Block {
            scale: 0x1234,
            qs: std::array::from_fn(|j| j as u8),
        }]),
    ];
    for buffer in buffers {
        let bytes = buffer_bytes(&buffer);
        let decoded = buffer_from_bytes(buffer.element(), &bytes).unwrap();
        assert_eq!(buffer_bytes(&decoded), bytes);
        if buffer.element() == ElementType::Q4B32 {
            assert_eq!(&bytes[..4], &[0x34, 0x12, 0, 1]);
        }
    }
    for element in [
        ElementType::F32,
        ElementType::F16,
        ElementType::BF16,
        ElementType::I32,
        ElementType::Q4B32,
    ] {
        assert_eq!(
            buffer_from_bytes(element, &[0]).unwrap_err().code,
            "E_BINDING"
        );
    }
}

#[test]
fn envelope_checks_reject_corruption_and_do_not_relax_integer_outputs() {
    let inst = instance(
        include_str!("../../examples/vector_add.tile"),
        &[("N", 3), ("BN", 4)],
    );
    let mut reference = synthetic_buffers(&inst);
    interpret(&inst, &mut reference).unwrap();
    let mut actual = reference.clone();
    let Buffer::F32(c) = actual.get_mut("C").unwrap() else {
        unreachable!()
    };
    c[1] += 0.125;
    assert_eq!(
        compare_outputs(&inst, &reference, &actual, &BTreeMap::new())
            .unwrap_err()
            .code,
        "E_AGREEMENT"
    );
    let envelope = BTreeMap::from([(
        "C".into(),
        Envelope::Tolerance {
            absolute: 0.2,
            relative: 0.0,
        },
    )]);
    assert!(compare_outputs(&inst, &reference, &actual, &envelope).is_ok());
    actual.insert("C".into(), Buffer::F32(vec![]));
    assert_eq!(
        compare_outputs(&inst, &reference, &actual, &envelope)
            .unwrap_err()
            .code,
        "E_AGREEMENT"
    );
    for value in [-1.0, f64::INFINITY, f64::NAN] {
        let envelope = BTreeMap::from([(
            "C".into(),
            Envelope::Tolerance {
                absolute: value,
                relative: 0.0,
            },
        )]);
        assert_eq!(
            compare_outputs(&inst, &reference, &reference, &envelope)
                .unwrap_err()
                .code,
            "E_ENVELOPE"
        );
    }
    let integers = instance(
        &include_str!("../../examples/vector_add.tile").replace("f32", "i32"),
        &[("N", 3), ("BN", 4)],
    );
    let mut reference = synthetic_buffers(&integers);
    interpret(&integers, &mut reference).unwrap();
    let mut actual = reference.clone();
    let Buffer::I32(c) = actual.get_mut("C").unwrap() else {
        unreachable!()
    };
    c[1] += 1;
    assert_eq!(
        compare_outputs(&integers, &reference, &actual, &envelope)
            .unwrap_err()
            .code,
        "E_AGREEMENT"
    );
}

#[test]
fn automatic_envelope_is_exact_for_scalar_and_bounded_for_matrix() {
    let inst = gemm();
    let buffers = synthetic_buffers(&inst);
    let scalar = lower(&inst, options(32, false)).unwrap();
    assert_eq!(
        comparison_envelopes(&inst, &scalar, &buffers).unwrap()["C"],
        Envelope::BitExact
    );
    let matrix = lower(&inst, options(32, true)).unwrap();
    let envelope = comparison_envelopes(&inst, &matrix, &buffers).unwrap()["C"];
    assert!(
        matches!(envelope,Envelope::Tolerance {absolute,relative:0.0} if absolute>0.0 && absolute<0.01)
    );
    let mut nonfinite = buffers.clone();
    let Buffer::F16(a) = nonfinite.get_mut("A").unwrap() else {
        unreachable!()
    };
    a[0] = 0x7c00;
    assert_eq!(
        comparison_envelopes(&inst, &matrix, &nonfinite)
            .unwrap_err()
            .code,
        "E_ENVELOPE"
    );
    for (terms, product, initial) in [
        (usize::MAX, 1.0, 0.0),
        (1, f64::NAN, 0.0),
        (1, 1.0, -1.0),
        (1024, f64::MAX, 0.0),
    ] {
        assert_eq!(
            fp32_product_envelope(terms, product, initial)
                .unwrap_err()
                .code,
            "E_ENVELOPE"
        );
    }
}

// Sol and Grok, TC2 review: an exact integer matmul, and the measured range of
// integers fed to a matrix matmul, must not inherit matrix roundoff or 2^31.
#[test]
fn automatic_envelope_keeps_integer_matmuls_exact_beside_matrix_paths() {
    crate::mpp_envelope_tests::integer_matmul_beside_mpp();
    let inst = instance(
        "kernel mixed {
          params [N];
          read A: f32[N, N]; read B: f32[N, N]; read I: i32[N, N]; read J: i32[N, N];
          write C: f32[N, N] tile [N, N]; write D: f32[N, N] tile [N, N];
          write E: f32[N, N] tile [N, N];
          grid [1, 1];
          fz = splat f32[N, N] 0; iz = splat i32[N, N] 0;
          a = load A [0, 0] tile [N, N] unmasked; b = load B [0, 0] tile [N, N] unmasked;
          i = load I [0, 0] tile [N, N] unmasked; j = load J [0, 0] tile [N, N] unmasked;
          c = matmul a, b, fz as f32;
          store C [pid0 * N, pid1 * N] = c unmasked;
          m = matmul i, j, iz as i32; d = convert m to f32;
          store D [pid0 * N, pid1 * N] = d unmasked;
          w = convert i to f32; e = matmul w, b, fz as f32;
          store E [pid0 * N, pid1 * N] = e unmasked;
        }",
        &[("N", 8)],
    );
    let matrix = lower(&inst, options(32, true)).unwrap();
    assert!(matrix.matrix_operations() > 0);
    let mut buffers = synthetic_buffers(&inst);
    buffers.insert("A".into(), Buffer::F32(vec![0.5; 64]));
    buffers.insert("B".into(), Buffer::F32(vec![1.0; 64]));
    buffers.insert("I".into(), Buffer::I32(vec![i32::MAX; 64]));
    buffers.insert("J".into(), Buffer::I32(vec![i32::MAX; 64]));
    let envelopes = comparison_envelopes(&inst, &matrix, &buffers).unwrap();
    assert_eq!(envelopes["D"], Envelope::BitExact);
    assert!(matches!(envelopes["C"], Envelope::Tolerance { absolute, .. } if absolute < 1e-3));
    let mut reference = buffers.clone();
    interpret(&inst, &mut reference).unwrap();
    let mut actual = reference.clone();
    actual.insert("D".into(), Buffer::F32(vec![0.0; 64]));
    assert_eq!(
        compare_outputs(&inst, &reference, &actual, &envelopes)
            .unwrap_err()
            .code,
        "E_AGREEMENT"
    );
    // Zero integers converted into a matrix matmul: only the flush term remains.
    buffers.insert("I".into(), Buffer::I32(vec![0; 64]));
    let envelopes = comparison_envelopes(&inst, &matrix, &buffers).unwrap();
    assert!(matches!(envelopes["E"], Envelope::Tolerance { absolute, .. } if absolute < 1e-30));
}
