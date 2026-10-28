//! TC3 contracts for prefill collectives; no arbitrary source or hidden bindings.
use crate::collective::{CollectiveOperation, Footprint, Participants};
use crate::lowered::*;
use crate::prefill_ir::PrefillInstruction as A;
use crate::{Access, Diagnostic, ElementType as E, Result};
fn f<'a>(
    buffer: &'a str,
    offset: &'a Expression,
    rows: usize,
    columns: usize,
    stride: usize,
    element: ScalarType,
    access: Access,
) -> Footprint<'a> {
    Footprint {
        buffer,
        offset,
        rows,
        columns,
        stride,
        element,
        access,
        clipping: None,
    }
}
fn region(r: &TensorRegion, access: Access) -> Footprint<'_> {
    Footprint {
        buffer: &r.buffer,
        offset: &Expression::Int(0),
        rows: r.shape[0],
        columns: r.shape[1],
        stride: r.bounds[1],
        element: ScalarType::storage(r.element),
        access,
        clipping: Some(r),
    }
}
pub(crate) fn operation(a: &A) -> CollectiveOperation<'_> {
    use Access::{Read, Write};
    use ScalarType::{F32, U8, U16};
    let (participants, footprints) = match a {
        A::Flash {
            query,
            keys,
            values,
            output,
            query_offset,
            cache_offset,
            output_offset,
            scratch,
            zero,
            ..
        } => {
            let mut fp = vec![
                f(query, query_offset, 8, 64, 2048, F32, Read),
                f(keys, cache_offset, 512, 64, 64, U16, Read),
                f(values, cache_offset, 512, 64, 64, U16, Read),
                f(output, output_offset, 8, 64, 2048, F32, Write),
            ];
            for (name, (_, element, len)) in scratch.iter().zip(crate::prefill_attention::SCRATCH) {
                fp.push(f(name, zero, 1, len, len, element, Write));
            }
            (Participants::SimdGroupSet { first: 0, count: 1 }, fp)
        }
        A::RopeCache {
            raw,
            trig,
            query,
            keys,
            values,
            raw_offset,
            trig_offset,
            query_offset,
            cache_offset,
        } => (
            Participants::SimdGroupSet { first: 0, count: 4 },
            vec![
                f(raw, raw_offset, 1, 3072, 3072, F32, Read),
                f(trig, trig_offset, 1, 64, 64, F32, Read),
                f(query, query_offset, 1, 2048, 2048, F32, Write),
                f(keys, cache_offset, 8, 64, 512 * 64, U16, Write),
                f(values, cache_offset, 8, 64, 512 * 64, U16, Write),
            ],
        ),
        A::Norm {
            input,
            gain,
            output,
            half,
            offset,
            zero,
        } => (
            Participants::SimdGroup,
            vec![
                f(input, offset, 1, 2048, 2048, F32, Read),
                f(gain, zero, 1, 2048, 2048, F32, Read),
                f(output, offset, 1, 2048, 2048, F32, Write),
                f(half, offset, 1, 2048, 2048, U16, Write),
            ],
        ),
        A::Q4Matmul {
            input,
            weights,
            weight_offset,
            result,
            scratch_a,
            scratch_b,
            zero,
            bk,
        } => (
            Participants::SimdGroupSet { first: 0, count: 4 },
            vec![
                region(input, Read),
                f(
                    weights,
                    weight_offset,
                    result.shape[1],
                    input.shape[1] / 32 * 18,
                    input.shape[1] / 32 * 18,
                    U8,
                    Read,
                ),
                region(result, Write),
                f(
                    scratch_a,
                    zero,
                    1,
                    input.shape[0] * bk,
                    input.shape[0] * bk,
                    U16,
                    Write,
                ),
                f(
                    scratch_b,
                    zero,
                    1,
                    result.shape[1] * bk,
                    result.shape[1] * bk,
                    U16,
                    Write,
                ),
            ],
        ),
        A::Dequant {
            weights,
            offset,
            rows,
            k,
            block,
            destination,
        } => (
            Participants::SimdGroupSet { first: 0, count: 4 },
            vec![
                f(
                    weights,
                    offset,
                    *rows,
                    block / 32 * 18,
                    k / 32 * 18,
                    U8,
                    Read,
                ),
                region(destination, Write),
            ],
        ),
        A::Attend {
            query,
            keys,
            values,
            output,
            query_offset,
            cache_offset,
            output_offset,
            tokens,
            ..
        } => (
            Participants::SimdGroup,
            vec![
                f(query, query_offset, 1, 64, 64, F32, Read),
                f(keys, cache_offset, *tokens, 64, 64, U16, Read),
                f(values, cache_offset, *tokens, 64, 64, U16, Read),
                f(output, output_offset, 1, 64, 64, F32, Write),
            ],
        ),
    };
    CollectiveOperation {
        participants,
        footprints,
    }
}
fn bad(s: &str) -> Diagnostic {
    Diagnostic::new("E_CHECK_COLLECTIVE", s)
}
fn device(p: &ThreadgroupProgram, name: &str, el: E, access: Access) -> bool {
    p.device_buffers
        .iter()
        .any(|b| b.name == name && b.element == el && b.access == access)
}
fn tensor(p: &ThreadgroupProgram, r: &TensorRegion, access: Access) -> Result<()> {
    if r.bounds
        .into_iter()
        .chain(r.shape)
        .any(|x| x == 0 || x > i32::MAX as usize)
    {
        return Err(bad("invalid prefill tensor extents"));
    }
    for axis in 0..2 {
        let lo = index(&r.origin[axis], [0, 0])?;
        let hi = index(&r.origin[axis], [p.grid[0] - 1, p.grid[1] - 1])?;
        if lo < 0 || hi < lo || hi as usize + r.shape[axis] > r.bounds[axis] {
            return Err(bad("prefill rectangle is not wholly inside its allocation"));
        }
    }
    let valid = match r.space {
        MemorySpace::Device => p.device_buffers.iter().any(|b| {
            b.name == r.buffer
                && b.element == r.element
                && b.shape == r.bounds
                && b.access == access
        }),
        MemorySpace::Threadgroup => p.threadgroup_buffers.iter().any(|b| {
            b.name == r.buffer
                && b.element == ScalarType::storage(r.element)
                && r.bounds[0].checked_mul(r.bounds[1]) == Some(b.len)
        }),
    };
    if !valid {
        return Err(bad("prefill tensor allocation, type or space mismatch"));
    }
    Ok(())
}
pub(crate) fn validate(a: &A, p: &ThreadgroupProgram, threadgroup_uniform: bool) -> Result<()> {
    use Access::{Read, Write};
    if matches!(a, A::Flash { .. } | A::Q4Matmul { .. }) && !threadgroup_uniform {
        return Err(bad(
            "internal staging barriers require threadgroup-uniform control",
        ));
    }
    match a {
        A::Flash {
            query,
            keys,
            values,
            output,
            token_start,
            scratch,
            zero,
            ..
        } => {
            let start =
                Expression::Builtin(Builtin::ProgramId(0)).index(IndexOp::Mul, Expression::Int(8));
            if *zero != Expression::Int(0)
                || *token_start != start
                || p.grid != [64, 32]
                || p.options.threads_per_threadgroup != 32
                || !device(p, query, E::F32, Read)
                || !device(p, keys, E::F16, Read)
                || !device(p, values, E::F16, Read)
                || !device(p, output, E::F32, Write)
            {
                return Err(bad(
                    "flash prefill requires 8x32 tiles, 512 queries and one full SIMD group",
                ));
            }
            for (i, (name, (_, el, len))) in scratch
                .iter()
                .zip(crate::prefill_attention::SCRATCH)
                .enumerate()
            {
                if scratch[..i].contains(name)
                    || !p
                        .threadgroup_buffers
                        .iter()
                        .any(|b| b.name == *name && b.element == el && b.len == len)
                {
                    return Err(bad(
                        "flash scratch must have distinct exact allocations/types",
                    ));
                }
            }
        }
        A::RopeCache {
            raw,
            trig,
            query,
            keys,
            values,
            ..
        } => {
            if !device(p, raw, E::F32, Read)
                || !device(p, trig, E::F32, Read)
                || !device(p, query, E::F32, Write)
                || !device(p, keys, E::F16, Write)
                || !device(p, values, E::F16, Write)
            {
                return Err(bad(
                    "RoPE/cache requires device fp32 QKV/trig/query and fp16 caches",
                ));
            }
        }
        A::Norm {
            input,
            gain,
            output,
            half,
            zero,
            ..
        } => {
            if *zero != Expression::Int(0)
                || !device(p, input, E::F32, Read)
                || !device(p, gain, E::F32, Read)
                || !device(p, output, E::F32, Write)
                || !device(p, half, E::F16, Write)
            {
                return Err(bad(
                    "prefill norm requires fp32 device inputs/results and fp16 packed output",
                ));
            }
        }
        A::Q4Matmul {
            input,
            weights,
            result,
            scratch_a,
            scratch_b,
            zero,
            bk,
            ..
        } => {
            tensor(p, input, Read)?;
            tensor(p, result, Write)?;
            let [bm, k] = input.shape;
            let bn = result.shape[1];
            let scratch = |name: &str, len| {
                p.threadgroup_buffers
                    .iter()
                    .any(|b| b.name == name && b.element == ScalarType::U16 && b.len == len)
            };
            if input.space != MemorySpace::Device
                || result.space != MemorySpace::Device
                || input.element != E::F16
                || result.element != E::F32
                || ![2048, 8192].contains(&k)
                || input.origin[1] != Expression::Int(0)
                || input.bounds[1] != k
                || ![16, 32, 64].contains(&bm)
                || ![16, 32, 64].contains(&bn)
                || result.shape[0] != bm
                || ![32, 64, 128].contains(bk)
                || !device(p, weights, E::Q4B32, Read)
                || *zero != Expression::Int(0)
                || scratch_a == scratch_b
                || !scratch(scratch_a, bm * bk)
                || !scratch(scratch_b, bn * bk)
                || p.options.threads_per_threadgroup != 128
            {
                return Err(bad(
                    "fused q4 MPP requires full K, four groups and distinct exact fp16 scratch tiles",
                ));
            }
        }
        A::Dequant {
            weights,
            rows,
            k,
            block,
            destination,
            ..
        } => {
            tensor(p, destination, Write)?;
            if !device(p, weights, E::Q4B32, Read)
                || ![2048, 8192].contains(k)
                || ![32, 64, 128, 2048, 8192].contains(block)
                || block > k
                || destination.shape != [*block, *rows]
                || destination.element != E::F16
                || ![16, 32, 64].contains(rows)
            {
                return Err(bad("prefill dequant shape/format mismatch"));
            }
        }
        A::Attend {
            query,
            keys,
            values,
            output,
            tokens,
            token,
            ..
        } => {
            if *tokens != 512
                || *token != Expression::Builtin(Builtin::ProgramId(0))
                || p.grid[0] != 512
                || !device(p, query, E::F32, Read)
                || !device(p, keys, E::F16, Read)
                || !device(p, values, E::F16, Read)
                || !device(p, output, E::F32, Write)
            {
                return Err(bad(
                    "attend_prefill requires M=512 causal queries and fp16 caches",
                ));
            }
        }
    }
    Ok(())
}

fn index(x: &Expression, pid: [usize; 2]) -> Result<i64> {
    match x {
        Expression::Int(n) if *n >= 0 => Ok(*n),
        Expression::Builtin(Builtin::ProgramId(a)) if *a < 2 => Ok(pid[*a] as i64),
        Expression::Index {
            op: IndexOp::Add,
            lhs,
            rhs,
        } => index(lhs, pid)?
            .checked_add(index(rhs, pid)?)
            .ok_or_else(|| bad("origin overflow")),
        Expression::Index {
            op: IndexOp::Mul,
            lhs,
            rhs,
        } if matches!(rhs.as_ref(), Expression::Int(_)) => index(lhs, pid)?
            .checked_mul(index(rhs, pid)?)
            .ok_or_else(|| bad("origin overflow")),
        _ => Err(bad(
            "prefill rectangles require monotone threadgroup affine origins",
        )),
    }
}
