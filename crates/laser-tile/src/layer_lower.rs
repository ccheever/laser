//! Explicit fusion boundaries; no optimizer or source-text substitution.
use crate::layer::{CAPACITY, F, H, LEN, Schedule, Stage};
use crate::layer_ir::{LayerInstruction as A, LayerNumeric};
use crate::lowered::{Expression as X, IndexOp as I, Instruction as S, ScalarType as T, *};
use crate::{Access, Binary, ElementType as E, Result};
fn n(i: usize) -> X {
    X::int(i)
}
fn v(s: &str) -> X {
    X::var(s)
}
fn id(b: Builtin) -> X {
    X::Builtin(b)
}
fn add(x: X, y: X) -> X {
    x.index(I::Add, y)
}
fn mul(x: X, y: usize) -> X {
    x.index(I::Mul, n(y))
}
fn ar(x: X, op: Binary, y: X) -> X {
    x.arithmetic(op, E::F32, y)
}
fn load(b: &str, i: X) -> X {
    X::load(b, i)
}
fn let_(name: &str, ty: T, value: X) -> S {
    S::Let {
        name: name.into(),
        ty,
        value,
    }
}
fn store(b: &str, i: X, value: X) -> S {
    S::Store {
        buffer: b.into(),
        index: i,
        value,
    }
}
fn guard(condition: X, then_body: Vec<S>, else_body: Vec<S>) -> S {
    S::If {
        condition,
        then_body,
        else_body,
    }
}
fn buf(
    name: &str,
    el: E,
    shape: [usize; 2],
    access: Access,
    tile: Option<[usize; 2]>,
) -> DeviceBuffer {
    DeviceBuffer {
        name: name.into(),
        binding: name.into(),
        element: el,
        shape,
        access,
        output_tile: tile,
    }
}
fn norm(threads: usize) -> Vec<S> {
    vec![
        S::Layer(A::NormSquares {
            input: "x".into(),
            partial: "partial".into(),
            zero: n(0),
            width: H,
            groups: threads / 32,
        }),
        S::Barrier,
        S::Layer(A::NormScale {
            input: "x".into(),
            gain: "gain".into(),
            partial: "partial".into(),
            output: "xn".into(),
            zero: n(0),
            width: H,
            groups: threads / 32,
        }),
        S::Barrier,
    ]
}
fn dot(row: X, k: usize, staged: bool, result: &str) -> S {
    S::Layer(A::Dot {
        weights: "w".into(),
        input: if staged { "xn" } else { "x" }.into(),
        weight_offset: mul(row, k / 32 * 18),
        input_offset: n(0),
        k,
        staged,
        result: result.into(),
    })
}
fn rotate(a: X, b: X, second: bool) -> X {
    let c = load("trig", v("j"));
    let s = load("trig", add(v("j"), n(32)));
    if second {
        ar(ar(a, Binary::Mul, s), Binary::Add, ar(b, Binary::Mul, c))
    } else {
        ar(ar(a, Binary::Mul, c), Binary::Sub, ar(b, Binary::Mul, s))
    }
}
pub(crate) fn kernel(stage: Stage, s: Schedule) -> Result<ThreadgroupProgram> {
    if matches!(stage, Stage::AttentionSplit | Stage::AttentionCombine) {
        let mut p = crate::attention_lower::lower(
            &crate::layer::attention_instance(s)?,
            crate::layer::attention_options(s),
        )?;
        p.combine.device_buffers[1].binding = "attn".into();
        return Ok(if stage == Stage::AttentionSplit {
            p.split
        } else {
            p.combine
        });
    }
    let threads = match stage {
        Stage::NormQkv => s.qkv_threads,
        Stage::NormGateUp => s.gate_threads,
        _ => s.residual_threads,
    };
    if ![32, 64, 128, 256, 512, 1024].contains(&threads) {
        return Err(crate::Diagnostic::new(
            "E_SCHEDULE",
            "layer thread count must be a power of two in 32..1024",
        ));
    }
    let groups = threads / 32;
    let staged = matches!(stage, Stage::NormQkv | Stage::NormGateUp);
    let (name, rows, k, wn, xn, yn) = match stage {
        Stage::NormQkv => ("layer_qkv", 3072, H, "qkv", "x", "q"),
        Stage::NormGateUp => ("layer_gate", 2 * F, H, "gu", "resid", "ff"),
        Stage::OutputResidual => ("layer_o", H, H, "o", "attn", "resid"),
        Stage::DownResidual => ("layer_down", H, F, "down", "ff", "out"),
        _ => unreachable!(),
    };
    let mut buffers = vec![
        buf("w", E::Q4B32, [rows, k / 32], Access::Read, None),
        buf("x", E::F32, [k, 1], Access::Read, None),
    ];
    buffers[0].binding = wn.into();
    buffers[1].binding = xn.into();
    let mut body = if staged { norm(threads) } else { vec![] };
    if staged {
        buffers.push(buf("gain", E::F32, [H, 1], Access::Read, None));
        buffers[2].binding = if stage == Stage::NormQkv { "g1" } else { "g2" }.into();
    }
    let base = add(
        mul(id(Builtin::ProgramId(0)), groups),
        id(Builtin::SimdGroupIndex),
    );
    let work = match stage {
        Stage::NormQkv => 1536,
        Stage::NormGateUp => F,
        _ => H,
    };
    if stage == Stage::NormQkv {
        buffers.extend([
            buf("q", E::F32, [H, 1], Access::Write, None),
            buf("kc", E::F16, [8 * CAPACITY, 64], Access::Write, None),
            buf("vc", E::F16, [8 * CAPACITY, 64], Access::Write, None),
            buf("trig", E::F32, [64, 1], Access::Read, None),
        ]);
        body.extend([
            let_("pair", T::Index, base),
            let_("j", T::Index, v("pair").index(I::Rem, n(32))),
            let_(
                "row",
                T::Index,
                add(mul(v("pair").index(I::Div, n(32)), 64), v("j")),
            ),
            dot(v("row"), k, true, "a"),
            dot(add(v("row"), n(32)), k, true, "b"),
        ]);
        let kv = vec![
            let_(
                "dst",
                T::Index,
                add(
                    mul(
                        add(
                            mul(
                                v("row")
                                    .index(I::Sub, n(H))
                                    .index(I::Div, n(64))
                                    .index(I::Rem, n(8)),
                                CAPACITY,
                            ),
                            n(LEN),
                        ),
                        64,
                    ),
                    v("j"),
                ),
            ),
            guard(
                v("pair").index(I::Less, n(1280)),
                vec![
                    store(
                        "kc",
                        v("dst"),
                        rotate(v("a"), v("b"), false).convert(E::F32, E::F16),
                    ),
                    store(
                        "kc",
                        add(v("dst"), n(32)),
                        rotate(v("a"), v("b"), true).convert(E::F32, E::F16),
                    ),
                ],
                vec![
                    store("vc", v("dst"), v("a").convert(E::F32, E::F16)),
                    store("vc", add(v("dst"), n(32)), v("b").convert(E::F32, E::F16)),
                ],
            ),
        ];
        body.push(guard(
            id(Builtin::SimdLaneIndex).index(I::Less, n(1)),
            vec![guard(
                v("pair").index(I::Less, n(1024)),
                vec![
                    store("q", v("row"), rotate(v("a"), v("b"), false)),
                    store("q", add(v("row"), n(32)), rotate(v("a"), v("b"), true)),
                ],
                kv,
            )],
            vec![],
        ));
    } else {
        buffers.push(buf(
            "y",
            E::F32,
            [work, 1],
            Access::Write,
            Some([groups, 1]),
        ));
        buffers.last_mut().unwrap().binding = yn.into();
        body.extend([let_("row", T::Index, base), dot(v("row"), k, staged, "a")]);
        let value = if stage == Stage::NormGateUp {
            body.push(dot(add(v("row"), n(F)), k, true, "b"));
            ar(
                X::Numeric(Box::new(crate::gemv_ir::Numeric::Layer(
                    LayerNumeric::Silu(v("a")),
                ))),
                Binary::Mul,
                v("b"),
            )
        } else {
            buffers.push(buf("residual", E::F32, [H, 1], Access::Read, None));
            buffers.last_mut().unwrap().binding = if stage == Stage::OutputResidual {
                "x"
            } else {
                "resid"
            }
            .into();
            ar(v("a"), Binary::Add, load("residual", v("row")))
        };
        body.push(guard(
            id(Builtin::SimdLaneIndex).index(I::Less, n(1)),
            vec![store("y", v("row"), value)],
            vec![],
        ));
    }
    let threadgroup_buffers = if staged {
        vec![
            ThreadgroupBuffer {
                name: "partial".into(),
                element: T::F32,
                len: groups,
            },
            ThreadgroupBuffer {
                name: "xn".into(),
                element: T::F32,
                len: H,
            },
        ]
    } else {
        vec![]
    };
    Ok(ThreadgroupProgram {
        entry: name.into(),
        grid: [work / groups, 1],
        options: LoweringOptions {
            threads_per_threadgroup: threads,
            matmul: crate::lowered::MatmulLowering::Scalar,
        },
        device_buffers: buffers,
        threadgroup_buffers,
        body,
    })
}

/// A final RMSNorm is the measured lm-head-free tail of the derived stack.
/// It is emitted and TC3-checked independently, outside the six-dispatch layer.
pub(crate) fn stack_tail() -> ThreadgroupProgram {
    let threads = 256;
    let mut body = norm(threads);
    body.push(S::For {
        index: "round".into(),
        start: n(0),
        end: n(H / threads),
        step: n(1),
        body: vec![
            let_(
                "i",
                T::Index,
                add(mul(v("round"), threads), id(Builtin::ThreadIndex)),
            ),
            store("y", v("i"), load("xn", v("i"))),
        ],
    });
    ThreadgroupProgram {
        entry: "layer_stack_tail".into(),
        grid: [1, 1],
        options: LoweringOptions {
            threads_per_threadgroup: threads,
            matmul: crate::lowered::MatmulLowering::Scalar,
        },
        device_buffers: vec![
            buf("x", E::F32, [H, 1], Access::Read, None),
            buf("gain", E::F32, [H, 1], Access::Read, None),
            buf("y", E::F32, [H, 1], Access::Write, Some([H, 1])),
        ],
        threadgroup_buffers: vec![
            ThreadgroupBuffer {
                name: "partial".into(),
                element: T::F32,
                len: threads / 32,
            },
            ThreadgroupBuffer {
                name: "xn".into(),
                element: T::F32,
                len: H,
            },
        ],
        body,
    }
}
