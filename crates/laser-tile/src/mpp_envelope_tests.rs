use crate::lowered::*;
use crate::*;

pub(crate) fn integer_matmul_beside_mpp() {
    let kernel = parse(
        "kernel mixed_mpp {
        params [N];
        read A: f16[N, N]; read B: f16[N, N];
        read I: i32[N, N]; read J: i32[N, N];
        write C: f32[N, N] tile [N, N];
        write D: f32[N, N] tile [N, N];
        grid [1, 1];
        fz = splat f32[N, N] 0; iz = splat i32[N, N] 0;
        a = load A [0, 0] tile [N, N] unmasked;
        b = load B [0, 0] tile [N, N] unmasked;
        i = load I [0, 0] tile [N, N] unmasked;
        j = load J [0, 0] tile [N, N] unmasked;
        c = matmul a, b, fz as f32;
        store C [pid0 * N, pid1 * N] = c unmasked;
        m = matmul i, j, iz as i32; d = convert m to f32;
        store D [pid0 * N, pid1 * N] = d unmasked;
    }",
    )
    .unwrap();
    let instance = instantiate(&kernel, &Parameters::from([("N".into(), 16)])).unwrap();
    let p = lower(
        &instance,
        LoweringOptions {
            threads_per_threadgroup: 128,
            matmul: MatmulLowering::Mpp,
        },
    )
    .unwrap();
    assert_eq!(p.matrix_operations(), 1);
    assert!(emit(&p).unwrap().contains("execution_simdgroups<4>"));
    let mut buffers = synthetic_buffers(&instance);
    buffers.insert("A".into(), Buffer::F16(vec![f32_to_f16(0.5); 256]));
    buffers.insert("B".into(), Buffer::F16(vec![f32_to_f16(1.0); 256]));
    buffers.insert("I".into(), Buffer::I32(vec![i32::MAX; 256]));
    buffers.insert("J".into(), Buffer::I32(vec![i32::MAX; 256]));
    let envelopes = comparison_envelopes(&instance, &p, &buffers).unwrap();
    assert_eq!(envelopes["D"], Envelope::BitExact);
    assert!(
        matches!(envelopes["C"], Envelope::Tolerance { absolute, .. } if absolute > 0.0 && absolute < 1e-3)
    );
    let mut reference = buffers.clone();
    interpret(&instance, &mut reference).unwrap();
    // Wrapped integer multiplication produces 16, not zero. MPP's neighbor
    // must not lend it any tolerance, including after conversion to float.
    let mut corrupted = reference.clone();
    corrupted.insert("D".into(), Buffer::F32(vec![0.0; 256]));
    assert_eq!(
        compare_outputs(&instance, &reference, &corrupted, &envelopes)
            .unwrap_err()
            .code,
        "E_AGREEMENT"
    );
    let mut corrupted = reference.clone();
    corrupted.insert("C".into(), Buffer::F32(vec![0.0; 256]));
    assert_eq!(
        compare_outputs(&instance, &reference, &corrupted, &envelopes)
            .unwrap_err()
            .code,
        "E_AGREEMENT"
    );
}

#[test]
fn mpp_ineligible_and_scalar_paths_keep_their_exact_envelopes() {
    for (dtype, tile, threads, kind, matrices) in [
        ("f16", [16, 16, 8], 128, MatmulLowering::Mpp, true),
        ("bf16", [16, 16, 8], 128, MatmulLowering::Mpp, true),
        ("f16", [16, 16, 8], 64, MatmulLowering::Mpp, false),
        ("f32", [16, 16, 8], 128, MatmulLowering::Mpp, false),
        ("f16", [8, 8, 8], 128, MatmulLowering::Mpp, false),
        ("f16", [7, 9, 5], 128, MatmulLowering::Mpp, false),
        ("f16", [16, 16, 8], 128, MatmulLowering::Scalar, false),
        ("f16", [16, 16, 8], 32, MatmulLowering::Simdgroup, true),
    ] {
        let source = include_str!("../examples/gemm.tile").replace("f16", dtype);
        let params = ["M", "N", "K", "BM", "BN", "BK"]
            .into_iter()
            .zip([17, 19, 23, tile[0], tile[1], tile[2]])
            .map(|(n, v)| (n.into(), v))
            .collect();
        let instance = instantiate(&parse(&source).unwrap(), &params).unwrap();
        let p = lower(
            &instance,
            LoweringOptions {
                threads_per_threadgroup: threads,
                matmul: kind,
            },
        )
        .unwrap();
        assert_eq!(p.matrix_operations() > 0, matrices);
        let envelope = comparison_envelopes(&instance, &p, &synthetic_buffers(&instance)).unwrap();
        assert_eq!(envelope["C"] == Envelope::BitExact, !matrices);
    }
}
