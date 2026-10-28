use crate::gemv::{GemvSchedule, lower_with_schedule};
use crate::lowered::{Builtin, Expression as X, IndexOp, Instruction as S, MatmulLowering};
use crate::*;

pub(super) fn instance(m: usize, k: usize, bm: usize, bb: usize) -> Instance {
    let source = include_str!("../examples/q4_matvec.tile")
        .replace("[M, Q, BM, BB]", "[M, Q, K, BM, BB]")
        .replace("f32[Q * 32, 1]", "f32[K, 1]");
    instantiate(
        &parse(&source).unwrap(),
        &[
            ("M", m),
            ("Q", k.div_ceil(32)),
            ("K", k),
            ("BM", bm),
            ("BB", bb),
        ]
        .into_iter()
        .map(|(n, v)| (n.into(), v as i64))
        .collect(),
    )
    .unwrap()
}
fn options(t: usize) -> LoweringOptions {
    LoweringOptions {
        threads_per_threadgroup: t,
        matmul: MatmulLowering::Simdgroup,
    }
}
fn mutate_sum(body: &mut [S]) -> bool {
    for s in body {
        if matches!(s, S::SimdSum { .. }) {
            *s = S::If {
                condition: X::Builtin(Builtin::SimdLaneIndex).index(IndexOp::Less, X::int(31)),
                then_body: vec![s.clone()],
                else_body: vec![],
            };
            return true;
        }
        if let S::For { body, .. } = s {
            if mutate_sum(body) {
                return true;
            }
        }
    }
    false
}
fn remove_writer_guard(body: &mut [S]) -> bool {
    for s in body {
        match s {
            S::For { body, .. } => {
                if remove_writer_guard(body) {
                    return true;
                }
            }
            S::If { then_body, .. } if then_body.iter().any(|s| matches!(s, S::Store { .. })) => {
                *s = then_body[0].clone();
                return true;
            }
            _ => (),
        }
    }
    false
}

#[test]
fn gemv_checker_accepts_schedules_and_rejects_divergence_and_writers() {
    for (m, k, bm, bb, t, rows, unroll) in [
        (17, 105, 8, 2, 64, 2, 2),
        (8, 256, 4, 8, 128, 1, 1),
        (5, 32, 3, 1, 32, 4, 4),
    ] {
        let inst = instance(m, k, bm, bb);
        let program = lower_with_schedule(
            &inst,
            options(t),
            GemvSchedule {
                rows_per_simdgroup: rows,
                unroll,
            },
        )
        .unwrap();
        let source = emit(&program).unwrap();
        assert_eq!(program.threadgroup_bytes(), 0);
        assert!(
            source.contains("simd_sum")
                && source.contains("fma(")
                && source.contains("packed_uchar4")
        );
        let mut bad = program.clone();
        assert!(mutate_sum(&mut bad.body));
        assert_eq!(emit(&bad).unwrap_err().code, "E_CHECK_COLLECTIVE");
    }
    let mut bad = lower(&instance(8, 256, 4, 8), options(128)).unwrap();
    assert!(remove_writer_guard(&mut bad.body));
    assert_eq!(emit(&bad).unwrap_err().code, "E_CHECK_DEVICE_RACE");
}

/// CPU schedule oracle: per-lane vector FMAs, pairwise horizontal add, then
/// the documented simultaneous XOR butterfly. Separate from the tile oracle.
fn scheduled_reference(inst: &Instance, buffers: &mut Buffers) {
    let p = crate::gemv::plan(inst, options(32)).unwrap();
    let Buffer::Q4B32(w) = &buffers[&p.weights] else {
        panic!()
    };
    let Buffer::F32(x) = &buffers[&p.input] else {
        panic!()
    };
    let mut y = Vec::with_capacity(p.rows);
    for row in 0..p.rows {
        let mut lanes = [0.0; 32];
        for lane in 0..32 {
            let mut a = [0.0f32; 4];
            for b in (lane / 4..p.blocks).step_by(8) {
                let w = w[row * p.blocks + b].dequantize();
                for hi in 0..2 {
                    for c in 0..4 {
                        let j = (lane % 4) * 4 + c + hi * 16;
                        a[c] = w[j].mul_add(x.get(b * 32 + j).copied().unwrap_or(0.0), a[c]);
                    }
                }
            }
            lanes[lane] = (a[0] + a[1]) + (a[2] + a[3]);
        }
        y.push(crate::gemv_ir::simd_sum_reference(lanes)[0]);
    }
    buffers.insert(p.output, Buffer::F32(y));
}

#[test]
fn gemv_envelope_tracks_only_fused_path_and_rejects_corruption() {
    let inst = instance(17, 105, 8, 2);
    let input = synthetic_buffers(&inst);
    let program = lower(&inst, options(64)).unwrap();
    let envelope = comparison_envelopes(&inst, &program, &input).unwrap();
    let mut reference = input.clone();
    interpret(&inst, &mut reference).unwrap();
    let mut actual = input.clone();
    scheduled_reference(&inst, &mut actual);
    compare_outputs(&inst, &reference, &actual, &envelope).unwrap();
    let Envelope::Tolerance { absolute, .. } = envelope["Y"] else {
        panic!()
    };
    let Buffer::F32(y) = actual.get_mut("Y").unwrap() else {
        panic!()
    };
    y[3] += (4.0 * absolute + 1.0) as f32;
    assert_eq!(
        compare_outputs(&inst, &reference, &actual, &envelope)
            .unwrap_err()
            .code,
        "E_AGREEMENT"
    );
    let scalar = lower(
        &inst,
        LoweringOptions {
            matmul: MatmulLowering::Scalar,
            ..options(64)
        },
    )
    .unwrap();
    assert_eq!(
        comparison_envelopes(&inst, &scalar, &input).unwrap()["Y"],
        Envelope::BitExact
    );
    // Merely being an N=1 matmul is not permission to widen a tolerance.
    let text = include_str!("../examples/gemm.tile");
    let inst = instantiate(
        &parse(text).unwrap(),
        &[
            ("M", 2),
            ("N", 1),
            ("K", 8),
            ("BM", 2),
            ("BN", 1),
            ("BK", 8),
        ]
        .into_iter()
        .map(|(k, v)| (k.into(), v))
        .collect(),
    )
    .unwrap();
    let p = lower(&inst, options(32)).unwrap();
    assert_eq!(
        comparison_envelopes(&inst, &p, &synthetic_buffers(&inst)).unwrap()["C"],
        Envelope::BitExact
    );
}

#[test]
fn gemv_tree_reference_has_declared_order() {
    let mut lanes = [0.0f32; 32];
    lanes[0] = 1e20;
    lanes[16] = -1e20;
    lanes[8] = 1.0;
    lanes[1] = 2.0;
    assert_eq!(crate::gemv_ir::simd_sum_reference(lanes)[0], 3.0);
}

#[test]
fn device_gemv_decode_shapes_and_ragged() {
    if std::env::var("LASER_TILE_DEVICE").as_deref() != Ok("1") {
        return;
    }
    for (m, k, threads, rows, unroll) in [
        (2048, 2048, 128, 1, 2),
        (512, 2048, 64, 1, 2),
        (8192, 2048, 64, 2, 2),
        (2048, 8192, 64, 1, 2),
        (19, 105, 64, 2, 4),
        (7, 33, 32, 3, 2),
    ] {
        let inst = instance(m, k, threads / 32 * rows, 8);
        let program = lower_with_schedule(
            &inst,
            options(threads),
            GemvSchedule {
                rows_per_simdgroup: rows,
                unroll,
            },
        )
        .unwrap();
        let mut device = synthetic_buffers(&inst);
        let envelope = comparison_envelopes(&inst, &program, &device).unwrap();
        let mut reference = device.clone();
        interpret(&inst, &mut reference).unwrap();
        let mut tree = device.clone();
        scheduled_reference(&inst, &mut tree);
        if let Buffer::F32(y) = device.get_mut("Y").unwrap() {
            y.fill(f32::NAN);
        }
        let run = run_device(&program, &mut device).unwrap();
        let agreement = compare_outputs(&inst, &reference, &device, &envelope).unwrap();
        let tree_agreement = compare_outputs(&inst, &tree, &device, &envelope).unwrap();
        let Envelope::Tolerance { absolute, .. } = envelope["Y"] else {
            panic!()
        };
        let Buffer::F32(y) = device.get_mut("Y").unwrap() else {
            panic!()
        };
        y[0] += (4.0 * absolute + 1.0) as f32;
        assert_eq!(
            compare_outputs(&inst, &reference, &device, &envelope)
                .unwrap_err()
                .code,
            "E_AGREEMENT"
        );
        eprintln!(
            "GEMV {m}x{k} threads={threads} rows={rows} unroll={unroll}: {} outputs, serial error={}, tree error={}, device={}",
            agreement.elements,
            agreement.maximum_absolute_error,
            tree_agreement.maximum_absolute_error,
            run.device
        );
    }
}

#[test]
fn gemv_checker_rejects_alignment_and_partial_group_mutations() {
    use crate::gemv_ir::Numeric;
    use crate::lowered::ScalarType;
    let mut program = lower(&instance(8, 256, 4, 8), options(128)).unwrap();
    program.body.insert(
        0,
        S::Let {
            name: "bad_half".into(),
            ty: ScalarType::F32,
            value: X::Numeric(Box::new(Numeric::HalfLoad {
                buffer: "d_W".into(),
                index: X::int(1),
            })),
        },
    );
    assert_eq!(emit(&program).unwrap_err().code, "E_CHECK_ALIGNMENT");
    let mut program = lower(&instance(8, 256, 4, 8), options(128)).unwrap();
    program.body.insert(
        0,
        S::Let {
            name: "bad_vector".into(),
            ty: ScalarType::F32x4,
            value: X::Numeric(Box::new(Numeric::Load4 {
                buffer: "d_X".into(),
                index: X::int(1),
                element: ElementType::F32,
            })),
        },
    );
    assert_eq!(emit(&program).unwrap_err().code, "E_CHECK_ALIGNMENT");
    let mut program = lower(&instance(8, 256, 4, 8), options(128)).unwrap();
    program.options.threads_per_threadgroup = 127;
    assert_eq!(emit(&program).unwrap_err().code, "E_CHECK_COLLECTIVE");
}

#[test]
fn device_gemv_vector_dequant_all_finite_scales_and_nibbles() {
    if std::env::var("LASER_TILE_DEVICE").as_deref() != Ok("1") {
        return;
    }
    use crate::gemv_ir::Numeric;
    use crate::lowered::ScalarType;
    let text = "kernel probe { params [M, B]; read W: q4b32[M, 1]; write Y: f32[M, B] tile [1, B]; grid [M, 1]; p = load W [pid0, 0] tile [1, 1] masked; w = dequant_q4b32 p; store Y [pid0, pid1 * B] = w masked; }";
    let inst = instantiate(
        &parse(text).unwrap(),
        &[("M".into(), 65536), ("B".into(), 32)].into(),
    )
    .unwrap();
    let mut program = lower(&inst, options(32)).unwrap();
    let n = X::int;
    let pid = X::Builtin(Builtin::ProgramId(0));
    let tid = X::Builtin(Builtin::ThreadIndex);
    let block = pid.clone().index(IndexOp::Mul, n(18));
    let j = tid.clone().index(IndexOp::Mul, n(4));
    let numeric = |n| X::Numeric(Box::new(n));
    let mut body = vec![
        S::Let {
            name: "scale".into(),
            ty: ScalarType::F32,
            value: numeric(Numeric::HalfLoad {
                buffer: "d_W".into(),
                index: block.clone(),
            }),
        },
        S::Let {
            name: "bytes".into(),
            ty: ScalarType::U8x4,
            value: numeric(Numeric::Load4 {
                buffer: "d_W".into(),
                index: block.index(IndexOp::Add, j.clone().index(IndexOp::Add, n(2))),
                element: ElementType::U8,
            }),
        },
    ];
    for hi in 0..2 {
        let name = format!("values{hi}");
        body.push(S::Let {
            name: name.clone(),
            ty: ScalarType::F32x4,
            value: numeric(Numeric::Dequant4 {
                bytes: X::var("bytes"),
                scale: X::var("scale"),
                high: hi == 1,
            }),
        });
        for c in 0..4 {
            body.push(S::Store {
                buffer: "d_Y".into(),
                index: pid
                    .clone()
                    .index(IndexOp::Mul, n(32))
                    .index(IndexOp::Add, j.clone())
                    .index(IndexOp::Add, n(hi * 16 + c)),
                value: numeric(Numeric::Component4 {
                    value: X::var(&name),
                    component: c,
                }),
            });
        }
    }
    program.threadgroup_buffers.clear();
    program.body = vec![S::If {
        condition: tid.index(IndexOp::Less, n(4)),
        then_body: body,
        else_body: vec![],
    }];
    let mut device = Buffers::from([
        (
            "W".into(),
            Buffer::Q4B32(
                (0..=u16::MAX)
                    .map(|bits| Q4Block {
                        scale: if bits & 0x7c00 == 0x7c00 { 0 } else { bits },
                        qs: std::array::from_fn(|j| j as u8 | ((15 - j as u8) << 4)),
                    })
                    .collect(),
            ),
        ),
        ("Y".into(), Buffer::F32(vec![f32::NAN; 65536 * 32])),
    ]);
    let mut reference = device.clone();
    interpret(&inst, &mut reference).unwrap();
    run_device(&program, &mut device).unwrap();
    let agreement = compare_outputs(&inst, &reference, &device, &Default::default()).unwrap();
    eprintln!(
        "Vector dequant: {} outputs checked bit-exact, all 63488 finite fp16 scales and every nibble",
        agreement.elements
    );
}

#[test]
fn gemv_narrow_offsets_are_range_checked_and_keep_signed_index_arithmetic() {
    use crate::lowered::ScalarType;
    for bad in [-1, i64::from(u32::MAX) + 1] {
        let mut p = lower(&instance(8, 256, 4, 8), options(128)).unwrap();
        p.body.insert(
            0,
            S::Let {
                name: "bad_offset".into(),
                ty: ScalarType::Index,
                value: X::Index32(Box::new(X::Int(bad))),
            },
        );
        assert_eq!(emit(&p).unwrap_err().code, "E_CHECK_OVERFLOW");
    }
    let p = lower(&instance(8, 256, 4, 8), options(128)).unwrap();
    assert!(emit(&p).unwrap().contains("long(uint("));
}
