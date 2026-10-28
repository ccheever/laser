//! Fused q4b32 load/dequant/matvec lowering. The recognizer is also the
//! numerical-envelope predicate; an unmatched source keeps its ordered path.
use crate::collective::Participants;
use crate::gemv_ir::Numeric;
use crate::lowered::{
    Builtin, DeviceBuffer, Expression as X, IndexOp as I, Instruction as S, ScalarType as T,
};
use crate::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GemvSchedule {
    pub rows_per_simdgroup: usize,
    pub unroll: usize,
}
impl Default for GemvSchedule {
    fn default() -> Self {
        Self {
            rows_per_simdgroup: 1,
            unroll: 1,
        }
    }
}

pub(crate) struct Plan {
    pub weights: String,
    pub input: String,
    pub output: String,
    pub rows: usize,
    pub blocks: usize,
    pub k: usize,
    pub tile_rows: usize,
    pub padded_k: usize,
}

fn affine_is(instance: &Instance, expr: &Expr, terms: &[(&str, usize)]) -> bool {
    let Ok(a) = crate::validate::lowering_affine(expr, instance.parameters()) else {
        return false;
    };
    a.offset == 0
        && a.terms
            == terms
                .iter()
                .map(|(n, v)| (n.to_string(), *v as i64))
                .collect()
}
fn zero_padding(p: &Option<String>) -> bool {
    p.as_ref().is_none_or(|s| s.parse::<f32>() == Ok(0.0))
}

/// One shared eligibility predicate for fusion and its reassociation envelope.
/// Matches the load/dequant/matmul carry chain, by def-use and affine origins,
/// never by kernel/parameter names. Other graphs retain their original order.
pub(crate) fn plan(instance: &Instance, options: LoweringOptions) -> Option<Plan> {
    if options.matmul == crate::lowered::MatmulLowering::Scalar
        || options.threads_per_threadgroup == 0
        || !options.threads_per_threadgroup.is_multiple_of(32)
    {
        return None;
    }
    let [
        Statement::Let {
            name: zero,
            op:
                Op::Splat {
                    element: ElementType::F32,
                    literal,
                    ..
                },
        },
        Statement::For {
            index,
            start,
            end,
            carries,
            body,
            yields,
        },
        Statement::Store {
            buffer: output,
            value: result,
            ..
        },
    ] = instance.kernel().body.as_slice()
    else {
        return None;
    };
    if literal.parse::<f32>().ok()? != 0.0 || instance.eval(start).ok()? != 0 {
        return None;
    }
    let [carry] = carries.as_slice() else {
        return None;
    };
    if carry.initial != *zero || carry.result != *result {
        return None;
    }
    let [
        Statement::Let {
            name: packed,
            op:
                Op::Load {
                    buffer: weights,
                    origin: wo,
                    masked: true,
                    padding: wp,
                    ..
                },
        },
        Statement::Let {
            name: w,
            op: Op::DequantQ4B32 { value: packed_use },
        },
        Statement::Let {
            name: x,
            op:
                Op::Load {
                    buffer: input,
                    origin: xo,
                    masked: true,
                    padding: xp,
                    ..
                },
        },
        Statement::Let {
            name: next,
            op:
                Op::Matmul {
                    lhs,
                    rhs,
                    init,
                    accumulator: ElementType::F32,
                },
        },
    ] = body.as_slice()
    else {
        return None;
    };
    if packed_use != packed
        || lhs != w
        || rhs != x
        || init != &carry.argument
        || yields.as_slice() != [next.clone()]
        || !zero_padding(wp)
        || !zero_padding(xp)
    {
        return None;
    }
    let vt = instance.value_types();
    let bt = instance.buffer_types();
    let [bm, bb] = vt[packed].shape;
    let [m, q] = bt[weights].shape;
    let [k, n] = bt[input].shape;
    if bt[weights].element != ElementType::Q4B32
        || bt[input].element != ElementType::F32
        || bt[output].element != ElementType::F32
        || bt[output].shape != [m, 1]
        || vt[x].shape != [bb.checked_mul(32)?, 1]
        || n != 1
        || k > q.checked_mul(32)?
        || !affine_is(instance, &wo[0], &[("pid0", bm)])
        || !affine_is(instance, &wo[1], &[(index, bb)])
        || !affine_is(instance, &xo[0], &[(index, bb * 32)])
        || !affine_is(instance, &xo[1], &[])
    {
        return None;
    }
    let iterations = instance.eval(end).ok()? as usize;
    if iterations != q.div_ceil(bb) {
        return None;
    }
    Some(Plan {
        weights: weights.clone(),
        input: input.clone(),
        output: output.clone(),
        rows: m,
        blocks: q,
        k,
        tile_rows: bm,
        padded_k: iterations.checked_mul(bb)?.checked_mul(32)?,
    })
}

/// Search-facing entry: the thread count is in LoweringOptions; row count and
/// K-loop unroll are explicit here. The source BM still owns each output tile.
pub fn lower_with_schedule(
    instance: &Instance,
    options: LoweringOptions,
    schedule: GemvSchedule,
) -> Result<ThreadgroupProgram> {
    try_lower(instance, options, schedule)?
        .ok_or_else(|| Diagnostic::new("E_SCHEDULE", "source is outside the fused q4 GEMV pattern"))
}

pub(crate) fn try_lower(
    instance: &Instance,
    options: LoweringOptions,
    schedule: GemvSchedule,
) -> Result<Option<ThreadgroupProgram>> {
    let Some(p) = plan(instance, options) else {
        return Ok(None);
    };
    if options.threads_per_threadgroup > 1024
        || !(1..=4).contains(&schedule.rows_per_simdgroup)
        || ![1, 2, 4, 8].contains(&schedule.unroll)
    {
        return Err(Diagnostic::new(
            "E_SCHEDULE",
            "GEMV requires 32..1024 threads in full groups, 1..4 rows/group and unroll 1/2/4/8",
        ));
    }
    let buffers = instance
        .kernel()
        .buffers
        .iter()
        .map(|b| {
            Ok(DeviceBuffer {
                name: format!("d_{}", b.name),
                binding: b.name.clone(),
                element: b.element,
                shape: instance.buffer_types()[&b.name].shape,
                access: b.access,
                output_tile: b.tile.as_ref().map(|s| instance.shape(s)).transpose()?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let body = emit_body(&p, options.threads_per_threadgroup, schedule);
    Ok(Some(ThreadgroupProgram {
        entry: format!("tile_{}", instance.kernel().name),
        grid: instance.grid(),
        options,
        device_buffers: buffers,
        threadgroup_buffers: vec![],
        body,
    }))
}

fn n(v: usize) -> X {
    X::int(v)
}
fn v(s: &str) -> X {
    X::var(s)
}
fn add(a: X, b: X) -> X {
    a.index(I::Add, b)
}
fn mul(a: X, b: X) -> X {
    a.index(I::Mul, b)
}
fn numeric(n: Numeric) -> X {
    X::Numeric(Box::new(n))
}
fn let_(name: &str, ty: T, value: X) -> S {
    S::Let {
        name: name.into(),
        ty,
        value,
    }
}
fn guard(condition: X, body: Vec<S>) -> S {
    S::If {
        condition,
        then_body: body,
        else_body: vec![],
    }
}
fn loop_(index: &str, end: usize, body: Vec<S>) -> S {
    S::For {
        index: index.into(),
        start: n(0),
        end: n(end),
        step: n(1),
        body,
    }
}
fn zero() -> X {
    X::F32Bits(0)
}

// @ref LLP 0010#572-what-laser-offers-on-inference — exact unpacking is fused
// with register accumulation; the vendor FMA/reduction remains envelope-checked.
fn emit_body(p: &Plan, threads: usize, s: GemvSchedule) -> Vec<S> {
    let rows = s.rows_per_simdgroup;
    let groups = threads / 32;
    let wbuf = format!("d_{}", p.weights);
    let xbuf = format!("d_{}", p.input);
    // Pointer offsets can use native 32-bit integer arithmetic when the entire
    // binding fits. This is an explicit IR cast; TC3 checks its actual range.
    let index = |x: X| {
        if p.rows
            .checked_mul(p.blocks)
            .and_then(|n| n.checked_mul(18))
            .is_some_and(|n| n <= u32::MAX as usize)
            && p.k <= u32::MAX as usize
        {
            X::Index32(Box::new(x))
        } else {
            x
        }
    };
    let mut round = vec![
        let_(
            "g_local",
            T::Index,
            mul(
                add(
                    mul(v("g_round"), n(groups)),
                    X::Builtin(Builtin::SimdGroupIndex),
                ),
                n(rows),
            ),
        ),
        let_(
            "g_base",
            T::Index,
            add(
                mul(X::Builtin(Builtin::ProgramId(0)), n(p.tile_rows)),
                v("g_local"),
            ),
        ),
    ];
    for r in 0..rows {
        round.push(let_(&format!("g_a{r}"), T::F32x4, zero().cast(T::F32x4)));
    }
    let mut kb = Vec::new();
    for u in 0..s.unroll {
        let block = add(
            mul(v("g_k"), n(8 * s.unroll)),
            add(
                X::Builtin(Builtin::SimdLaneIndex).index(I::Div, n(4)),
                n(u * 8),
            ),
        );
        let j = mul(X::Builtin(Builtin::SimdLaneIndex).index(I::Rem, n(4)), n(4));
        let bname = format!("g_b{u}");
        kb.push(let_(&bname, T::Index, block));
        let mut chunk = Vec::new();
        for hi in 0..2 {
            let offset = add(mul(v(&bname), n(32)), add(j.clone(), n(hi * 16)));
            let x = if p.k.is_multiple_of(32) && p.k == p.blocks * 32 {
                numeric(Numeric::Load4 {
                    buffer: xbuf.clone(),
                    index: index(offset),
                    element: ElementType::F32,
                })
            } else {
                numeric(Numeric::Pack4(std::array::from_fn(|c| {
                    let idx = add(offset.clone(), n(c));
                    X::Select {
                        condition: Box::new(idx.clone().index(I::Less, n(p.k))),
                        yes: Box::new(X::load(&xbuf, idx)),
                        no: Box::new(zero()),
                    }
                })))
            };
            chunk.push(let_(&format!("g_x{u}_{hi}"), T::F32x4, x));
        }
        for r in 0..rows {
            let row = add(v("g_base"), n(r));
            let offset = mul(add(mul(row.clone(), n(p.blocks)), v(&bname)), n(18));
            let scale = format!("g_d{u}_{r}");
            let bytes = format!("g_q{u}_{r}");
            let mut rb = vec![
                let_(
                    &scale,
                    T::F32,
                    numeric(Numeric::HalfLoad {
                        buffer: wbuf.clone(),
                        index: index(offset.clone()),
                    }),
                ),
                let_(
                    &bytes,
                    T::U8x4,
                    numeric(Numeric::Load4 {
                        buffer: wbuf.clone(),
                        index: index(add(offset, add(n(2), j.clone()))),
                        element: ElementType::U8,
                    }),
                ),
            ];
            let acc = format!("g_a{r}");
            for hi in 0..2 {
                rb.push(S::Assign {
                    name: acc.clone(),
                    value: numeric(Numeric::Fma {
                        lhs: numeric(Numeric::Dequant4 {
                            bytes: v(&bytes),
                            scale: v(&scale),
                            high: hi == 1,
                        }),
                        rhs: v(&format!("g_x{u}_{hi}")),
                        accumulator: v(&acc),
                    }),
                });
            }
            if p.rows.is_multiple_of(p.tile_rows) && p.tile_rows.is_multiple_of(groups * rows) {
                chunk.extend(rb);
            } else {
                chunk.push(guard(
                    row.index(I::Less, n(p.rows)).index(
                        I::And,
                        add(v("g_local"), n(r)).index(I::Less, n(p.tile_rows)),
                    ),
                    rb,
                ));
            }
        }
        if p.blocks.is_multiple_of(8 * s.unroll) {
            kb.extend(chunk);
        } else {
            kb.push(guard(v(&bname).index(I::Less, n(p.blocks)), chunk));
        }
    }
    round.push(loop_("g_k", p.blocks.div_ceil(8 * s.unroll), kb));
    for r in 0..rows {
        let input = format!("g_h{r}");
        let result = format!("g_s{r}");
        round.push(let_(
            &input,
            T::F32,
            numeric(Numeric::Horizontal4(v(&format!("g_a{r}")))),
        ));
        round.push(S::SimdSum {
            input,
            result: result.clone(),
            participants: Participants::SimdGroup,
        });
        let row = add(v("g_base"), n(r));
        let condition = X::Builtin(Builtin::SimdLaneIndex)
            .index(I::Less, n(1))
            .index(I::And, row.clone().index(I::Less, n(p.rows)))
            .index(
                I::And,
                add(v("g_local"), n(r)).index(I::Less, n(p.tile_rows)),
            );
        round.push(guard(
            condition,
            vec![S::Store {
                buffer: format!("d_{}", p.output),
                index: row,
                value: v(&result),
            }],
        ));
    }
    vec![loop_("g_round", p.tile_rows.div_ceil(groups * rows), round)]
}
