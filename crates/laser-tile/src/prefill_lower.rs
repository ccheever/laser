//! Fixed graph lowering. Staging and reuse barriers remain explicit in TC3 IR.
use crate::lowered::{Expression as X, IndexOp as I, Instruction as S, ScalarType as T, *};
use crate::prefill::{F, H, M, Schedule, Stage};
use crate::prefill_ir::PrefillInstruction as A;
use crate::{Access, Binary, ElementType as E, Result};
fn n(x: usize) -> X {
    X::int(x)
}
fn pid(x: usize) -> X {
    X::Builtin(Builtin::ProgramId(x))
}
fn tid() -> X {
    X::Builtin(Builtin::ThreadIndex)
}
fn add(x: X, y: X) -> X {
    x.index(I::Add, y)
}
fn mul(x: X, y: usize) -> X {
    x.index(I::Mul, n(y))
}
fn v(x: &str) -> X {
    X::var(x)
}
fn load(x: &str, i: X) -> X {
    X::load(x, i)
}
fn ar(x: X, op: Binary, y: X) -> X {
    x.arithmetic(op, E::F32, y)
}
fn store(b: &str, i: X, value: X) -> S {
    S::Store {
        buffer: b.into(),
        index: i,
        value,
    }
}
fn buf(name: &str, element: E, shape: [usize; 2], access: Access) -> DeviceBuffer {
    DeviceBuffer {
        name: name.into(),
        binding: name.into(),
        element,
        shape,
        access,
        output_tile: None,
    }
}
fn r(
    name: &str,
    space: MemorySpace,
    element: E,
    bounds: [usize; 2],
    origin: [X; 2],
    shape: [usize; 2],
) -> Box<TensorRegion> {
    Box::new(TensorRegion {
        buffer: name.into(),
        space,
        element,
        bounds,
        origin,
        shape,
    })
}
fn program(
    entry: &str,
    grid: [usize; 2],
    threads: usize,
    mut buffers: Vec<DeviceBuffer>,
    body: Vec<S>,
) -> ThreadgroupProgram {
    for b in &mut buffers {
        if b.access == Access::Write && b.shape[0] % grid[0] == 0 && b.shape[1] % grid[1] == 0 {
            b.output_tile = Some([b.shape[0] / grid[0], b.shape[1] / grid[1]]);
        }
    }
    ThreadgroupProgram {
        entry: entry.into(),
        grid,
        options: LoweringOptions {
            threads_per_threadgroup: threads,
            matmul: MatmulLowering::Mpp,
        },
        device_buffers: buffers,
        threadgroup_buffers: vec![],
        body,
    }
}
fn each(count: usize, body: Vec<S>) -> Vec<S> {
    vec![S::For {
        index: "round".into(),
        start: n(0),
        end: n(count / 128),
        step: n(1),
        body: vec![S::Let {
            name: "i".into(),
            ty: T::Index,
            value: add(mul(v("round"), 128), tid()),
        }]
        .into_iter()
        .chain(body)
        .collect(),
    }]
}
fn projection(stage: Stage) -> (&'static str, &'static str, &'static str, usize, usize) {
    match stage {
        Stage::Qkv | Stage::DequantQkv => ("qkv", "norm1h", "qkv_raw", 3072, H),
        Stage::O | Stage::DequantO => ("o", "attnh", "o_raw", H, H),
        Stage::Gu | Stage::DequantGu => ("gu", "norm2h", "gu_raw", 2 * F, H),
        Stage::Down | Stage::DequantDown => ("down", "ffh", "down_raw", H, F),
        _ => unreachable!(),
    }
}
fn gemm(stage: Stage, s: Schedule) -> Result<ThreadgroupProgram> {
    let (w, x, y, nn, k) = projection(stage);
    let (bm, bn, bk) = (s.bm, s.bn, s.bk);
    let row = mul(pid(0), bm);
    let col = mul(pid(1), bn);
    let dense = format!("{w}_dense");
    if !s.fused_q4 {
        let instance = crate::instantiate(
            &crate::parse(include_str!("../examples/gemm.tile"))?,
            &[
                ("M".into(), M as i64),
                ("N".into(), nn as i64),
                ("K".into(), k as i64),
                ("BM".into(), bm as i64),
                ("BN".into(), bn as i64),
                ("BK".into(), bk as i64),
            ]
            .into(),
        )?;
        let chosen = crate::tune::Schedule {
            parameters: instance.parameters().clone(),
            options: LoweringOptions {
                threads_per_threadgroup: 128,
                matmul: MatmulLowering::Mpp,
            },
            gemv: None,
        };
        let crate::tune::Program::Single(mut p) = crate::tune::lower_schedule(&instance, &chosen)?
        else {
            unreachable!()
        };
        p.entry = format!("prefill_{w}");
        for b in &mut p.device_buffers {
            b.binding = match b.binding.as_str() {
                "A" => x.into(),
                "B" => dense.clone(),
                "C" => y.into(),
                _ => unreachable!(),
            };
        }
        return Ok(*p);
    }
    let mut p = program(
        &format!("prefill_{w}"),
        [M / bm, nn / bn],
        128,
        vec![
            buf(w, E::Q4B32, [nn, k / 32], Access::Read),
            buf(x, E::F16, [M, k], Access::Read),
            buf(y, E::F32, [M, nn], Access::Write),
        ],
        vec![
            A::Q4Matmul {
                input: r(
                    x,
                    MemorySpace::Device,
                    E::F16,
                    [M, k],
                    [row.clone(), n(0)],
                    [bm, k],
                ),
                weights: w.into(),
                weight_offset: mul(col.clone(), k / 32 * 18),
                result: r(
                    y,
                    MemorySpace::Device,
                    E::F32,
                    [M, nn],
                    [row, col],
                    [bm, bn],
                ),
                scratch_a: "pa".into(),
                scratch_b: "pb".into(),
                zero: n(0),
                bk,
            }
            .instruction(),
        ],
    );
    p.threadgroup_buffers = vec![
        ThreadgroupBuffer {
            name: "pa".into(),
            element: T::U16,
            len: bm * bk,
        },
        ThreadgroupBuffer {
            name: "pb".into(),
            element: T::U16,
            len: bk * bn,
        },
    ];
    Ok(p)
}
fn dequant(stage: Stage, s: Schedule) -> ThreadgroupProgram {
    let (w, _, _, nn, k) = projection(stage);
    let name = format!("{w}_dense");
    let bn = s.bn;
    let bk = s.bk;
    program(
        &format!("prefill_dequant_{w}"),
        [k / bk, nn / bn],
        128,
        vec![
            buf(w, E::Q4B32, [nn, k / 32], Access::Read),
            buf(&name, E::F16, [k, nn], Access::Write),
        ],
        vec![
            A::Dequant {
                weights: w.into(),
                offset: add(mul(pid(1), bn * k / 32 * 18), mul(pid(0), bk / 32 * 18)),
                rows: bn,
                k,
                block: bk,
                destination: r(
                    &name,
                    MemorySpace::Device,
                    E::F16,
                    [k, nn],
                    [mul(pid(0), bk), mul(pid(1), bn)],
                    [bk, bn],
                ),
            }
            .instruction(),
        ],
    )
}
/// Named causal primitive. The conservative cache footprint covers its allocation;
/// the fixed template reads only ascending tokens <= query position.
pub fn attend_prefill() -> ThreadgroupProgram {
    crate::prefill_attention::lower()
}
pub fn attend_prefill_simple() -> ThreadgroupProgram {
    let qo = add(mul(pid(0), H), mul(pid(1), 64));
    program(
        "attend_prefill",
        [M, 32],
        32,
        vec![
            buf("q", E::F32, [M, H], Access::Read),
            buf("kc", E::F16, [8 * M, 64], Access::Read),
            buf("vc", E::F16, [8 * M, 64], Access::Read),
            buf("attn", E::F32, [M, H], Access::Write),
        ],
        vec![
            A::Attend {
                query: "q".into(),
                keys: "kc".into(),
                values: "vc".into(),
                output: "attn".into(),
                query_offset: qo.clone(),
                cache_offset: mul(pid(1).index(I::Div, n(4)), M * 64),
                output_offset: qo,
                token: pid(0),
                tokens: M,
            }
            .instruction(),
        ],
    )
}
pub(crate) fn kernel(stage: Stage, s: Schedule) -> Result<ThreadgroupProgram> {
    use Stage::*;
    Ok(match stage {
        Qkv | O | Gu | Down => gemm(stage, s)?,
        DequantQkv | DequantO | DequantGu | DequantDown => dequant(stage, s),
        Norm1 | Norm2 => {
            let (x, g, y, h) = if stage == Norm1 {
                ("x", "g1", "norm1", "norm1h")
            } else {
                ("resid", "g2", "norm2", "norm2h")
            };
            program(
                &format!("prefill_{y}"),
                [M, 1],
                32,
                vec![
                    buf(x, E::F32, [M, H], Access::Read),
                    buf(g, E::F32, [H, 1], Access::Read),
                    buf(y, E::F32, [M, H], Access::Write),
                    buf(h, E::F16, [M, H], Access::Write),
                ],
                vec![
                    A::Norm {
                        input: x.into(),
                        gain: g.into(),
                        output: y.into(),
                        half: h.into(),
                        offset: mul(pid(0), H),
                        zero: n(0),
                    }
                    .instruction(),
                ],
            )
        }
        Attend => {
            if s.flash {
                attend_prefill()
            } else {
                attend_prefill_simple()
            }
        }
        CastAttention => program(
            "prefill_cast_attention",
            [M, 1],
            128,
            vec![
                buf("attn", E::F32, [M, H], Access::Read),
                buf("attnh", E::F16, [M, H], Access::Write),
            ],
            each(
                H,
                vec![store(
                    "attnh",
                    add(mul(pid(0), H), v("i")),
                    load("attn", add(mul(pid(0), H), v("i"))).convert(E::F32, E::F16),
                )],
            ),
        ),
        Residual1 | Residual2 => {
            let (a, b, y) = if stage == Residual1 {
                ("o_raw", "x", "resid")
            } else {
                ("down_raw", "resid", "out")
            };
            let idx = add(mul(pid(0), H), v("i"));
            program(
                &format!("prefill_{y}"),
                [M, 1],
                128,
                vec![
                    buf(a, E::F32, [M, H], Access::Read),
                    buf(b, E::F32, [M, H], Access::Read),
                    buf(y, E::F32, [M, H], Access::Write),
                ],
                each(
                    H,
                    vec![store(
                        y,
                        idx.clone(),
                        ar(load(a, idx.clone()), Binary::Add, load(b, idx)),
                    )],
                ),
            )
        }
        Silu => {
            let gate = load("gu_raw", add(mul(pid(0), 2 * F), v("i")));
            let up = load("gu_raw", add(add(mul(pid(0), 2 * F), n(F)), v("i")));
            let value = ar(
                X::Numeric(Box::new(crate::gemv_ir::Numeric::Layer(
                    crate::layer_ir::LayerNumeric::Silu(gate),
                ))),
                Binary::Mul,
                up,
            );
            let idx = add(mul(pid(0), F), v("i"));
            program(
                "prefill_silu",
                [M, 1],
                128,
                vec![
                    buf("gu_raw", E::F32, [M, 2 * F], Access::Read),
                    buf("ff", E::F32, [M, F], Access::Write),
                    buf("ffh", E::F16, [M, F], Access::Write),
                ],
                each(
                    F,
                    vec![
                        S::Let {
                            name: "value".into(),
                            ty: T::F32,
                            value,
                        },
                        store("ff", idx.clone(), v("value")),
                        store("ffh", idx, v("value").convert(E::F32, E::F16)),
                    ],
                ),
            )
        }
        RopeCache => rope_program(
            [M, 1],
            128,
            vec![
                buf("qkv_raw", E::F32, [M, 3072], Access::Read),
                buf("trig", E::F32, [M, 64], Access::Read),
                buf("q", E::F32, [M, H], Access::Write),
                buf("kc", E::F16, [8 * M, 64], Access::Write),
                buf("vc", E::F16, [8 * M, 64], Access::Write),
            ],
            vec![
                A::RopeCache {
                    raw: "qkv_raw".into(),
                    trig: "trig".into(),
                    query: "q".into(),
                    keys: "kc".into(),
                    values: "vc".into(),
                    raw_offset: mul(pid(0), 3072),
                    trig_offset: mul(pid(0), 64),
                    query_offset: mul(pid(0), H),
                    cache_offset: mul(pid(0), 64),
                }
                .instruction(),
            ],
        ),
    })
}

fn rope_program(
    grid: [usize; 2],
    threads: usize,
    buffers: Vec<DeviceBuffer>,
    body: Vec<S>,
) -> ThreadgroupProgram {
    let mut p = program("prefill_rope_cache", grid, threads, buffers, body);
    for b in &mut p.device_buffers {
        if ["kc", "vc"].contains(&b.name.as_str()) {
            b.output_tile = None;
        }
    }
    p
}
