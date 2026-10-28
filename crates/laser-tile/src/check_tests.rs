use super::*;
use crate::lowered::{Expression as X, IndexOp as I, Instruction as S};

fn tid() -> X {
    X::Builtin(Builtin::ThreadIndex)
}
fn pid(axis: usize) -> X {
    X::Builtin(Builtin::ProgramId(axis))
}
fn n(x: i64) -> X {
    X::Int(x)
}
fn store(buffer: &str, index: X) -> S {
    S::Store {
        buffer: buffer.into(),
        index,
        value: X::F32Bits(0),
    }
}
fn read(buffer: &str, index: X) -> S {
    S::Let {
        name: "loaded".into(),
        ty: ScalarType::F32,
        value: X::load(buffer, index),
    }
}
fn branch(condition: X, body: Vec<S>) -> S {
    S::If {
        condition,
        then_body: body,
        else_body: vec![],
    }
}
fn program(body: Vec<S>) -> ThreadgroupProgram {
    ThreadgroupProgram {
        entry: "checked_kernel".into(),
        grid: [1, 1],
        options: LoweringOptions {
            threads_per_threadgroup: 32,
            matmul: MatmulLowering::Simdgroup,
        },
        device_buffers: vec![],
        threadgroup_buffers: vec![ThreadgroupBuffer {
            name: "scratch".into(),
            element: ScalarType::F32,
            len: 64,
        }],
        body,
    }
}
fn output(p: &mut ThreadgroupProgram, shape: [usize; 2], tile: Option<[usize; 2]>) {
    p.device_buffers.push(DeviceBuffer {
        name: "out".into(),
        binding: "C".into(),
        shape,
        output_tile: tile,
        access: Access::Write,
        element: ElementType::F32,
    });
}
fn rejects(p: &ThreadgroupProgram, code: &str) -> Diagnostic {
    let d = check(p).unwrap_err();
    assert_eq!(d.code, code, "{d}");
    assert!(!d.message.is_empty());
    d
}
fn matrices() -> Vec<S> {
    ["ma", "mb", "mc"]
        .into_iter()
        .map(|name| S::MatrixDeclare {
            name: name.into(),
            element: MatrixElement::F32,
        })
        .collect()
}
fn mac() -> S {
    S::MatrixMultiplyAccumulate {
        result: "mc".into(),
        lhs: "ma".into(),
        rhs: "mb".into(),
        accumulator: "mc".into(),
    }
}

#[test]
fn missing_barrier_between_other_threads_write_and_read() {
    let mut p = program(vec![
        store("scratch", tid()),
        read("scratch", tid().index(I::Add, n(1)).index(I::Rem, n(32))),
    ]);
    let d = rejects(&p, "E_CHECK_RACE");
    assert!(
        d.message.contains("body/0")
            && d.message.contains("body/1")
            && d.message.contains("barrier interval 0")
    );
    p.body.insert(1, S::Barrier);
    check(&p).unwrap();
    // Even an adjacent scalar read/write by one thread is safe without a fence.
    check(&program(vec![
        store("scratch", tid()),
        read("scratch", tid()),
    ]))
    .unwrap();
}

#[test]
fn barrier_under_thread_dependent_branch_is_rejected_even_if_unreachable() {
    for bound in [0, 16, 1024] {
        rejects(
            &program(vec![branch(
                tid().index(I::Less, n(bound)),
                vec![S::Barrier],
            )]),
            "E_CHECK_UNIFORMITY",
        );
    }
    let mut p = program(vec![branch(pid(0).index(I::Less, n(1)), vec![S::Barrier])]);
    p.grid = [3, 1];
    assert!(check(&p).unwrap().regions > 1);
}

#[test]
fn two_threads_writing_one_device_address_and_cross_group_collision() {
    let mut p = program(vec![store("out", n(0))]);
    output(&mut p, [1, 32], None);
    rejects(&p, "E_CHECK_DEVICE_RACE");
    p.options.threads_per_threadgroup = 1;
    p.grid = [2, 1];
    let d = rejects(&p, "E_CHECK_DEVICE_RACE");
    assert!(d.message.contains("gid: Some"));
    p.body[0] = store("out", pid(0));
    assert!(check(&p).unwrap().enumerated_threadgroups);
}

#[test]
fn threadgroup_and_device_bounds_are_checked_on_actual_masked_accesses() {
    let mut p = program(vec![store("scratch", tid().index(I::Add, n(33)))]);
    rejects(&p, "E_CHECK_BOUNDS");
    p.body = vec![store("scratch", n(-1))];
    rejects(&p, "E_CHECK_BOUNDS");
    p.body = vec![branch(
        tid().index(I::Less, n(0)),
        vec![store("scratch", n(999))],
    )];
    check(&p).unwrap();
    p.body = vec![store("out", tid().index(I::Add, n(1)))];
    output(&mut p, [1, 32], Some([1, 32]));
    rejects(&p, "E_CHECK_BOUNDS");
}

#[test]
fn matrix_collective_cannot_execute_on_a_partial_simd_group() {
    let mut body = matrices();
    body.push(branch(tid().index(I::Less, n(16)), vec![mac()]));
    rejects(&program(body), "E_CHECK_COLLECTIVE");
    let mut body = matrices();
    body.push(mac());
    let mut p = program(body);
    p.options.threads_per_threadgroup = 7;
    rejects(&p, "E_CHECK_COLLECTIVE");
    p.options.threads_per_threadgroup = 64;
    let call = p.body.pop().unwrap();
    p.body.push(branch(
        X::Builtin(Builtin::SimdGroupIndex).index(I::Less, n(1)),
        vec![call],
    ));
    check(&p).unwrap();
}

#[test]
fn collective_footprints_count_for_races_and_bounds() {
    let mut body = matrices();
    body.push(S::MatrixStore {
        matrix: "mc".into(),
        buffer: "scratch".into(),
        offset: n(0),
        stride: 8,
    });
    body.push(read("scratch", tid()));
    let mut p = program(body);
    rejects(&p, "E_CHECK_RACE");
    p.body.insert(4, S::Barrier);
    check(&p).unwrap();
    p.body.pop();
    p.body.pop();
    p.options.threads_per_threadgroup = 64;
    rejects(&p, "E_CHECK_RACE");
    p.options.threads_per_threadgroup = 32;
    let S::MatrixStore { offset, .. } = &mut p.body[3] else {
        unreachable!()
    };
    *offset = n(1);
    rejects(&p, "E_CHECK_BOUNDS");
    p.body = vec![
        S::MatrixDeclare {
            name: "half_matrix".into(),
            element: MatrixElement::F16,
        },
        branch(
            n(0),
            vec![S::MatrixLoad {
                matrix: "half_matrix".into(),
                buffer: "scratch".into(),
                offset: n(0),
                stride: 8,
                element: MatrixElement::F16,
            }],
        ),
    ];
    rejects(&p, "E_CHECK_COLLECTIVE");
}

#[test]
fn declared_simd_group_sets_use_one_general_footprint_contract() {
    let p = program(vec![]);
    let mut p = p;
    p.options.threads_per_threadgroup = 96;
    let offset = n(0);
    let operation = || CollectiveOperation {
        participants: Participants::SimdGroupSet { first: 1, count: 2 },
        footprints: vec![collective::Footprint {
            clipping: None,
            buffer: "scratch",
            offset: &offset,
            rows: 8,
            columns: 8,
            stride: 8,
            element: ScalarType::F32,
            access: Access::Write,
        }],
    };
    let mut work = Work {
        used: 0,
        limit: 10000,
    };
    let mut e = Executor {
        program: &p,
        region: [[0, 0]; 2],
        work: &mut work,
        threadgroup: Log::default(),
        device: Log::default(),
        concrete_writes: None,
        epoch: 0,
    };
    let lanes = vec![BTreeMap::new(); 96];
    let fail = e.collective(operation(), &(32..95).collect::<Vec<_>>(), &lanes, "mpp");
    assert!(matches!(
        fail,
        Err(Failure::Reject(Diagnostic {
            code: "E_CHECK_COLLECTIVE",
            ..
        }))
    ));
    assert!(
        e.collective(operation(), &(32..96).collect::<Vec<_>>(), &lanes, "mpp")
            .is_ok()
    );
}

#[test]
fn symbolic_ownership_checks_billions_of_threads_without_enumerating_groups() {
    let mut p = program(vec![store(
        "out",
        pid(1).index(I::Mul, n(32)).index(I::Add, tid()),
    )]);
    p.grid = [1, 31_250_000];
    output(&mut p, [1, 1_000_000_000], Some([1, 32]));
    let report = check(&p).unwrap();
    assert_eq!(report.regions, 1);
    assert!(!report.enumerated_threadgroups);
    assert!(report.work < 2000, "{}", report.work);
    p.body[0] = store("out", tid());
    rejects(&p, "E_CHECK_OWNERSHIP");
}

#[test]
fn symbolic_threadgroup_aliasing_uses_exact_equations() {
    let mut p = program(vec![
        branch(tid().index(I::Less, n(1)), vec![store("scratch", pid(0))]),
        branch(
            tid().index(I::GreaterEqual, n(1)),
            vec![read("scratch", tid())],
        ),
    ]);
    p.grid = [32, 1];
    rejects(&p, "E_CHECK_RACE");
    // Odd symbolic addresses cannot collide with the even concrete addresses.
    p.body[0] = branch(
        tid().index(I::Less, n(1)),
        vec![store(
            "scratch",
            pid(0).index(I::Mul, n(2)).index(I::Add, n(1)),
        )],
    );
    p.body[1] = branch(
        tid().index(I::GreaterEqual, n(1)),
        vec![read("scratch", tid().index(I::Mul, n(2)))],
    );
    check(&p).unwrap();
}

#[test]
fn unsupported_indexing_control_and_caps_fail_closed() {
    rejects(
        &program(vec![store("scratch", pid(0).index(I::Mul, pid(0)))]),
        "E_CHECK_PATTERN",
    );
    rejects(
        &program(vec![store("scratch", X::load("scratch", n(0)))]),
        "E_CHECK_PATTERN",
    );
    rejects(
        &program(vec![S::For {
            index: "i".into(),
            start: tid(),
            end: n(32),
            step: n(1),
            body: vec![],
        }]),
        "E_CHECK_UNIFORMITY",
    );
    let p = program(vec![S::For {
        index: "i".into(),
        start: n(0),
        end: n(1_000_000),
        step: n(1),
        body: vec![],
    }]);
    assert_eq!(
        check_with_limits(
            &p,
            CheckLimits {
                max_work: 100,
                max_regions: 1
            }
        )
        .unwrap_err()
        .code,
        "E_CHECK_LIMIT"
    );
    let mut p = program(vec![store("out", pid(0))]);
    p.grid = [10000, 1];
    p.options.threads_per_threadgroup = 1;
    output(&mut p, [1, 10000], None);
    rejects(&p, "E_CHECK_LIMIT");
    let p = program(vec![S::For {
        index: "i".into(),
        start: n(i64::MAX - 1),
        end: n(i64::MAX),
        step: n(2),
        body: vec![],
    }]);
    rejects(&p, "E_CHECK_OVERFLOW");
}

#[test]
fn final_mutations_are_rechecked_by_emit_and_run_before_any_host_effect() {
    let mut p = program(vec![store("out", tid())]);
    output(&mut p, [1, 32], Some([1, 32]));
    crate::emit(&p).unwrap();
    p.body[0] = store("out", n(0));
    assert_eq!(crate::emit(&p).unwrap_err().code, "E_CHECK_DEVICE_RACE");
    assert_eq!(
        crate::print_msl(&p).unwrap_err().code,
        "E_CHECK_DEVICE_RACE"
    );
    // Empty bindings would otherwise fail first. No driver build or GPU access.
    assert_eq!(
        crate::run_device(&p, &mut crate::Buffers::new())
            .unwrap_err()
            .code,
        "E_CHECK_DEVICE_RACE"
    );
    assert!(crate::print_msl_debug_unchecked(&p).starts_with("// DEBUG ONLY: UNCHECKED"));
}

fn emit_fixture(source: &str, parameters: &[(&str, i64)], schedules: &[(usize, bool)]) {
    let instance = crate::instantiate(
        &crate::parse(source).unwrap(),
        &parameters
            .iter()
            .map(|(n, v)| (n.to_string(), *v))
            .collect(),
    )
    .unwrap();
    for &(threads, matrices) in schedules {
        let p = crate::lower(
            &instance,
            LoweringOptions {
                threads_per_threadgroup: threads,
                matmul: if matrices {
                    MatmulLowering::Simdgroup
                } else {
                    MatmulLowering::Scalar
                },
            },
        )
        .unwrap();
        let report = check(&p).unwrap_or_else(|e| {
            panic!(
                "{} {parameters:?} threads={threads} matrices={matrices}: {e}",
                instance.kernel().name
            )
        });
        let msl = crate::emit(&p).unwrap();
        assert!(msl.contains(&format!("kernel void {}", p.entry)));
        assert!(!report.enumerated_threadgroups);
    }
}

#[test]
fn existing_kernel_shapes_and_schedule_families_are_checked_without_a_gpu() {
    let schedules = [
        (1, false),
        (7, true),
        (32, false),
        (32, true),
        (64, true),
        (128, true),
    ];
    for (n, bn) in [(1, 1), (37, 8), (19, 64)] {
        emit_fixture(
            include_str!("../examples/vector_add.tile"),
            &[("N", n), ("BN", bn)],
            &schedules,
        );
    }
    for (m, n, bm, bk) in [(1, 1, 1, 1), (7, 19, 3, 4), (3, 5, 8, 16)] {
        emit_fixture(
            include_str!("../examples/row_sum.tile"),
            &[("M", m), ("N", n), ("BM", bm), ("BK", bk)],
            &schedules,
        );
    }
    for (m, n, bm, bn) in [(1, 1, 1, 1), (19, 7, 4, 3), (5, 3, 16, 8)] {
        emit_fixture(
            include_str!("../examples/column_sum.tile"),
            &[("M", m), ("N", n), ("BM", bm), ("BN", bn)],
            &schedules,
        );
    }
    for (m, n, k, bm, bn, bk) in [
        (1, 1, 1, 1, 1, 1),
        (7, 9, 13, 4, 3, 5),
        (13, 17, 19, 8, 16, 8),
        (3, 5, 7, 16, 16, 16),
        (17, 9, 23, 16, 8, 16),
    ] {
        emit_fixture(
            include_str!("../examples/gemm.tile"),
            &[
                ("M", m),
                ("N", n),
                ("K", k),
                ("BM", bm),
                ("BN", bn),
                ("BK", bk),
            ],
            &schedules,
        );
    }
    for (m, q, bm, bb) in [(1, 1, 1, 1), (7, 3, 4, 2), (3, 5, 8, 8)] {
        emit_fixture(
            include_str!("../examples/q4_matvec.tile"),
            &[("M", m), ("Q", q), ("BM", bm), ("BB", bb)],
            &schedules,
        );
    }
    for (a, b) in [
        ("f32", "f32"),
        ("bf16", "bf16"),
        ("f16", "bf16"),
        ("bf16", "f32"),
        ("f32", "f16"),
    ] {
        let source = include_str!("../examples/gemm.tile")
            .replace("A: f16", &format!("A: {a}"))
            .replace("B: f16", &format!("B: {b}"));
        emit_fixture(
            &source,
            &[
                ("M", 17),
                ("N", 19),
                ("K", 71),
                ("BM", 16),
                ("BN", 16),
                ("BK", 24),
            ],
            &schedules,
        );
    }
}

#[test]
fn nested_simultaneous_and_empty_carries_and_negative_masks_are_checked() {
    let source = "kernel carries {params [N,BN,R];read A: f32[1,N];
      write C: f32[1,N] tile [1,BN];grid [1,ceildiv(N,BN)];
      a = load A [-1,pid1*BN-1] tile [1,BN] masked else 3;
      b = splat f32[1,BN] 7;
      for i in 0 .. R carry (x = a -> xout, y = b -> yout) {
        for j in 0 .. R carry (z = x -> zout) { zz = add z,y; yield zz; }
        yield y,zout;
      }
      for empty in R .. R carry (e = xout -> eout) { yield e; }
      c = add eout,yout;store C [pid0,pid1*BN] = c masked;}";
    emit_fixture(
        source,
        &[("N", 19), ("BN", 8), ("R", 3)],
        &[(1, false), (7, true), (32, true), (64, true)],
    );
}

#[test]
fn unowned_device_write_results_match_independent_exhaustive_oracle() {
    for a in 0..5 {
        for b in 0..5 {
            for c in 0..5 {
                let index = pid(0)
                    .index(I::Mul, n(a))
                    .index(I::Add, pid(1).index(I::Mul, n(b)))
                    .index(I::Add, tid().index(I::Mul, n(c)));
                let mut p = program(vec![store("out", index)]);
                p.grid = [3, 2];
                p.options.threads_per_threadgroup = 4;
                output(&mut p, [1, 128], None);
                let mut seen = std::collections::BTreeSet::new();
                let mut unique = true;
                for x in 0..3 {
                    for y in 0..2 {
                        for t in 0..4 {
                            unique &= seen.insert(a * x + b * y + c * t);
                        }
                    }
                }
                assert_eq!(check(&p).is_ok(), unique, "{a}*gid0 + {b}*gid1 + {c}*tid");
            }
        }
    }
}

#[test]
fn fixed_model_shapes_check_symbolically_with_small_staging_tiles() {
    for (source, params) in [
        (
            include_str!("../examples/gemm.tile"),
            vec![
                ("M", 512),
                ("N", 8192),
                ("K", 2048),
                ("BM", 8),
                ("BN", 8),
                ("BK", 32),
            ],
        ),
        (
            include_str!("../examples/q4_matvec.tile"),
            vec![("M", 8192), ("Q", 64), ("BM", 4), ("BB", 4)],
        ),
    ] {
        let inst = crate::instantiate(
            &crate::parse(source).unwrap(),
            &params
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
        )
        .unwrap();
        let p = crate::lower(
            &inst,
            LoweringOptions {
                threads_per_threadgroup: 64,
                matmul: MatmulLowering::Simdgroup,
            },
        )
        .unwrap();
        let report = check(&p).unwrap();
        eprintln!(
            "{} grid={:?}: {} exact work units, {} symbolic regions",
            inst.kernel().name,
            p.grid,
            report.work,
            report.regions
        );
        assert_eq!(report.regions, 1);
        assert!(!report.enumerated_threadgroups);
        crate::emit(&p).unwrap();
    }
}
