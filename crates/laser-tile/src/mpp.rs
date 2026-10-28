//! Fixed-pattern MPP lowering; the generic lowerer keeps all other operations.
use crate::lowered::{Builtin, Expression as X, IndexOp, Instruction, *};
use crate::*;
use std::collections::BTreeMap;

#[cfg(test)]
#[path = "mpp_tests.rs"]
mod tests;

pub(crate) fn eligible(options: LoweringOptions, a: TileType, b: TileType) -> bool {
    options.threads_per_threadgroup == 128
        && matches!(a.element, ElementType::F16 | ElementType::BF16)
        && matches!(b.element, ElementType::F16 | ElementType::BF16)
        && (a.shape[0].is_multiple_of(16) || b.shape[1].is_multiple_of(16))
}

fn region(buffer: String, ty: TileType, origin: [X; 2], shape: [usize; 2]) -> Box<TensorRegion> {
    Box::new(TensorRegion {
        space: if buffer.starts_with("d_") {
            MemorySpace::Device
        } else {
            MemorySpace::Threadgroup
        },
        buffer,
        element: ty.element,
        bounds: ty.shape,
        origin,
        shape,
    })
}

pub(crate) fn staged(
    instance: &Instance,
    name: &str,
    lhs: &str,
    rhs: &str,
    init: &str,
) -> Instruction {
    let tile = |s: &str| {
        let ty = instance.value_types()[s];
        region(format!("v_{s}"), ty, [X::Int(0), X::Int(0)], ty.shape)
    };
    Instruction::CooperativeMatmul {
        simdgroups: 4,
        lhs: tile(lhs),
        rhs: tile(rhs),
        accumulator: Some(tile(init)),
        result: tile(name),
    }
}

fn affine_is(instance: &Instance, expr: &Expr, index: &str, scale: usize) -> Result<bool> {
    let a = crate::validate::lowering_affine(expr, instance.parameters())?;
    let expected = if scale == 0 {
        BTreeMap::new()
    } else {
        BTreeMap::from([(index.into(), scale as i64)])
    };
    Ok(a.offset == 0 && a.terms == expected)
}

// @ref LLP 0010#574-if-the-tile-compiler-is-built — explicit MPP schedule;
// recognize only zero -> pure load/load/matmul K carry -> masked store. Moving
// this complete contraction into the vendor's dynamic-K loop avoids staging
// every SSA accumulator, and is not legal for observable intermediate values.
pub(crate) fn direct(
    instance: &Instance,
    options: LoweringOptions,
) -> Result<Option<Vec<Instruction>>> {
    if options.threads_per_threadgroup != 128 {
        return Ok(None);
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
            origin: co,
            value: result,
            ..
        },
    ] = instance.kernel().body.as_slice()
    else {
        return Ok(None);
    };
    let [carry] = carries.as_slice() else {
        return Ok(None);
    };
    let [
        Statement::Let {
            name: an,
            op:
                Op::Load {
                    buffer: ab,
                    origin: ao,
                    padding: ap,
                    ..
                },
        },
        Statement::Let {
            name: bn,
            op:
                Op::Load {
                    buffer: bb,
                    origin: bo,
                    padding: bp,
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
        return Ok(None);
    };
    let a = instance.value_types()[an];
    let b = instance.value_types()[bn];
    let at = instance.buffer_types()[ab];
    let bt = instance.buffer_types()[bb];
    let ct = instance.buffer_types()[output];
    let [m, bk] = a.shape;
    let n = b.shape[1];
    let k = at.shape[1];
    if literal != "0"
        || &carry.initial != zero
        || &carry.result != result
        || lhs != an
        || rhs != bn
        || init != &carry.argument
        || yields.as_slice() != [next.clone()]
        || ap.as_deref().is_some_and(|s| s != "0")
        || bp.as_deref().is_some_and(|s| s != "0")
        || !options.matmul_uses_matrices(a, b)
        || m > 64
        || n > 64
        || bt.shape[0] != k
        || ct.shape != [at.shape[0], bt.shape[1]]
        || at
            .shape
            .into_iter()
            .chain(bt.shape)
            .chain(ct.shape)
            .any(|v| v > i32::MAX as usize)
        || instance.eval(start)? != 0
        || instance.eval(end)? != k.div_ceil(bk) as i64
        || !affine_is(instance, &ao[0], "pid0", m)?
        || !affine_is(instance, &ao[1], index, bk)?
        || !affine_is(instance, &bo[0], index, bk)?
        || !affine_is(instance, &bo[1], "pid1", n)?
        || !affine_is(instance, &co[0], "pid0", m)?
        || !affine_is(instance, &co[1], "pid1", n)?
    {
        return Ok(None);
    }
    let row = X::Builtin(Builtin::ProgramId(0)).index(IndexOp::Mul, X::int(m));
    let col = X::Builtin(Builtin::ProgramId(1)).index(IndexOp::Mul, X::int(n));
    Ok(Some(vec![Instruction::CooperativeMatmul {
        simdgroups: 4,
        lhs: region(format!("d_{ab}"), at, [row.clone(), X::Int(0)], [m, k]),
        rhs: region(format!("d_{bb}"), bt, [X::Int(0), col.clone()], [k, n]),
        accumulator: None,
        result: region(format!("d_{output}"), ct, [row, col], [m, n]),
    }]))
}
