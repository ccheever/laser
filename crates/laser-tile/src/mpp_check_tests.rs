use crate::collective::{self, Participants};
use crate::lowered::*;
use crate::*;

fn program(dims: [i64; 6], dtype: &str, initial: &str) -> ThreadgroupProgram {
    let source = include_str!("../examples/gemm.tile")
        .replace("f16", dtype)
        .replace("f32[BM, BN] 0", &format!("f32[BM, BN] {initial}"));
    let params = ["M", "N", "K", "BM", "BN", "BK"]
        .into_iter()
        .zip(dims)
        .map(|(n, v)| (n.into(), v))
        .collect();
    lower(
        &instantiate(&parse(&source).unwrap(), &params).unwrap(),
        LoweringOptions {
            threads_per_threadgroup: 128,
            matmul: MatmulLowering::Mpp,
        },
    )
    .unwrap()
}

fn direct() -> ThreadgroupProgram {
    program([19, 21, 11, 16, 16, 8], "f16", "0")
}

fn rejects(program: &ThreadgroupProgram, code: &str) {
    assert_eq!(check(program).unwrap_err().code, code);
    assert_eq!(emit(program).unwrap_err().code, code);
    // Rejection must precede binding validation, compilation and any GPU work.
    assert_eq!(
        run_device(program, &mut Buffers::new()).unwrap_err().code,
        code
    );
    assert_eq!(
        benchmark_device(program, &mut Buffers::new(), 20)
            .unwrap_err()
            .code,
        code
    );
}

#[test]
fn mpp_checker_accepts_device_fixtures_and_tuner_schedules() {
    for dtype in ["f16", "bf16"] {
        for [m, n, k] in [
            [1, 1, 1],
            [67, 71, 73],
            [17, 19, 23],
            [512, 2048, 2048],
            [512, 512, 2048],
            [512, 8192, 2048],
            [512, 2048, 8192],
            [513, 515, 2053],
        ] {
            let p = program([m, n, k, 64, 64, 32], dtype, "0");
            let report = check(&p).unwrap();
            assert!(!report.enumerated_threadgroups);
            assert!(emit(&p).unwrap().contains("execution_simdgroups<4>"));
        }
        for [bm, bn] in [[16, 64], [64, 32], [64, 64], [16, 16], [8, 16], [16, 8]] {
            let p = program([67, 71, 73, bm, bn, 16], dtype, "0");
            check(&p).unwrap();
        }
        for dims in [
            [1, 1, 1, 16, 16, 8],
            [67, 71, 73, 16, 16, 8],
            [17, 19, 23, 16, 16, 8],
        ] {
            let p = program(dims, dtype, "2");
            assert!(p.threadgroup_bytes() > 0);
            check(&p).unwrap();
        }
    }
}

#[test]
fn mpp_checker_rejects_divergent_or_incomplete_participation() {
    for condition in [
        Expression::Builtin(Builtin::ThreadIndex).index(IndexOp::Less, Expression::Int(127)),
        Expression::Builtin(Builtin::SimdGroupIndex).index(IndexOp::Less, Expression::Int(3)),
        Expression::Builtin(Builtin::SimdLaneIndex).index(IndexOp::Less, Expression::Int(0)),
    ] {
        let mut p = direct();
        p.body = vec![Instruction::If {
            condition,
            then_body: p.body,
            else_body: vec![],
        }];
        rejects(&p, "E_CHECK_COLLECTIVE");
    }
    for threads in [96, 127, 129, 160] {
        let mut p = direct();
        p.options.threads_per_threadgroup = threads;
        rejects(&p, "E_CHECK_COLLECTIVE");
    }
    let mut p = direct();
    let Instruction::CooperativeMatmul { simdgroups, .. } = &mut p.body[0] else {
        unreachable!()
    };
    *simdgroups = 3;
    rejects(&p, "E_CHECK_COLLECTIVE");
}

#[test]
fn mpp_checker_rejects_overlapping_collective_writers_and_wrong_ownership() {
    let mut p = direct();
    let op = collective::operation(&p.body[0]).unwrap();
    assert_eq!(
        op.participants,
        Participants::SimdGroupSet { first: 0, count: 4 }
    );
    assert_eq!(
        op.footprints
            .iter()
            .filter(|f| f.access == Access::Write)
            .count(),
        1
    );
    p.body.push(Instruction::Barrier);
    p.body.push(p.body[0].clone());
    rejects(&p, "E_CHECK_DEVICE_RACE");
    let mut p = direct();
    let Instruction::CooperativeMatmul { result, .. } = &mut p.body[0] else {
        unreachable!()
    };
    result.origin[0] = Expression::Int(0);
    rejects(&p, "E_CHECK_OWNERSHIP");
}

#[test]
fn mpp_checker_validates_regions_against_real_allocations() {
    for mutation in 0..12 {
        let mut p = direct();
        let Instruction::CooperativeMatmul {
            lhs, rhs, result, ..
        } = &mut p.body[0]
        else {
            unreachable!()
        };
        let code = match mutation {
            0 => {
                result.bounds[1] += 1;
                "E_CHECK_BOUNDS"
            }
            1 => {
                result.origin[0] = Expression::Int(19);
                "E_CHECK_BOUNDS"
            }
            2 => {
                result.origin[1] = Expression::Int(-1);
                "E_CHECK_BOUNDS"
            }
            3 => {
                lhs.space = MemorySpace::Threadgroup;
                "E_CHECK_COLLECTIVE"
            }
            4 => {
                lhs.element = ElementType::BF16;
                "E_CHECK_COLLECTIVE"
            }
            5 => {
                result.element = ElementType::F16;
                "E_CHECK_COLLECTIVE"
            }
            6 => {
                rhs.shape[0] -= 1;
                "E_CHECK_COLLECTIVE"
            }
            7 => {
                lhs.origin[1] = Expression::Int(1);
                "E_CHECK_COLLECTIVE"
            }
            8 => {
                result.shape[1] += 8;
                "E_CHECK_COLLECTIVE"
            }
            9 => {
                lhs.bounds[0] = i32::MAX as usize + 1;
                "E_CHECK_COLLECTIVE"
            }
            10 => {
                result.origin[0] = Expression::Int(i32::MAX as i64 + 1);
                "E_CHECK_BOUNDS"
            }
            11 => {
                result.origin[1] = Expression::Builtin(Builtin::SimdGroupIndex);
                "E_CHECK_COLLECTIVE"
            }
            _ => unreachable!(),
        };
        rejects(&p, code);
    }
    let mut p = direct();
    let Instruction::CooperativeMatmul { lhs, .. } = &mut p.body[0] else {
        unreachable!()
    };
    lhs.bounds[0] = i32::MAX as usize;
    lhs.origin[0] = Expression::Int(i32::MAX as i64 - 1);
    p.device_buffers
        .iter_mut()
        .find(|b| b.name == lhs.buffer)
        .unwrap()
        .shape = lhs.bounds;
    rejects(&p, "E_CHECK_OVERFLOW");
}

#[test]
fn mpp_optional_accumulator_is_a_real_read_requiring_a_barrier() {
    let mut p = program([16, 16, 8, 16, 16, 8], "f16", "0");
    p.threadgroup_buffers.push(ThreadgroupBuffer {
        name: "initial".into(),
        element: ScalarType::F32,
        len: 256,
    });
    let Instruction::CooperativeMatmul { accumulator, .. } = &mut p.body[0] else {
        unreachable!()
    };
    *accumulator = Some(Box::new(TensorRegion {
        buffer: "initial".into(),
        space: MemorySpace::Threadgroup,
        element: ElementType::F32,
        bounds: [16, 16],
        shape: [16, 16],
        origin: [Expression::Int(0), Expression::Int(0)],
    }));
    let op = collective::operation(&p.body[0]).unwrap();
    assert_eq!(op.footprints.len(), 4);
    assert_eq!(op.footprints[2].buffer, "initial");
    assert_eq!(op.footprints[2].access, Access::Read);
    p.body.insert(
        0,
        Instruction::Store {
            buffer: "initial".into(),
            index: Expression::Builtin(Builtin::ThreadIndex),
            value: Expression::F32Bits(0),
        },
    );
    rejects(&p, "E_CHECK_RACE");
    p.body.insert(1, Instruction::Barrier);
    check(&p).unwrap();
    p.threadgroup_buffers[0].len -= 1;
    rejects(&p, "E_CHECK_BOUNDS");
}

#[test]
fn mpp_clipped_footprint_matches_an_independent_cell_oracle() {
    let mut p = program([5, 7, 3, 16, 16, 8], "f16", "0");
    p.device_buffers
        .iter_mut()
        .find(|b| b.access == Access::Write)
        .unwrap()
        .output_tile = None;
    let Instruction::CooperativeMatmul {
        lhs, rhs, result, ..
    } = &mut p.body[0]
    else {
        unreachable!()
    };
    lhs.origin[0] = Expression::Int(2);
    rhs.origin[1] = Expression::Int(3);
    result.origin = [Expression::Int(2), Expression::Int(3)];
    let buffer = result.buffer.clone();
    check(&p).unwrap();
    for row in 0..5 {
        for col in 0..7 {
            let mut mutated = p.clone();
            mutated.body.push(Instruction::If {
                condition: Expression::Builtin(Builtin::ThreadIndex)
                    .index(IndexOp::Less, Expression::Int(1)),
                then_body: vec![Instruction::Store {
                    buffer: buffer.clone(),
                    index: Expression::Int(row * 7 + col),
                    value: Expression::F32Bits(0),
                }],
                else_body: vec![],
            });
            let overlaps = row >= 2 && col >= 3;
            match check(&mutated) {
                Ok(_) => assert!(!overlaps, "missing cell {row},{col}"),
                Err(e) => {
                    assert!(overlaps, "spurious cell {row},{col}: {e}");
                    assert_eq!(e.code, "E_CHECK_DEVICE_RACE");
                }
            }
        }
    }
}
