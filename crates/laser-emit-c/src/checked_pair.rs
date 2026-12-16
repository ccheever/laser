//! @ref LLP 0034.008#first-transformation — one guarded u32 addition.
//! The proposal borrows the exact live IR. Reconstruct all premises before
//! producing C. Never persist pointers or turn this into a verifier mask.
use crate::EmitOptions;
use laser_ir::*;
use laser_syntax::{BinOp, ParamMode};
use std::ptr;

const U32: Ty = Ty::Scalar(ScalarTy::U32);
const BYTE: Ty = Ty::Scalar(ScalarTy::U8);
const BOOL: Ty = Ty::Scalar(ScalarTy::Bool);

#[derive(Clone, Copy)]
pub(super) struct Source<'a> {
    pub f: &'a IrFunction,
    pub iv: LocalId,
    pub start: &'a PureExpr,
    pub end: &'a PureExpr,
    pub body: &'a [IrStmt],
    pub opts: &'a EmitOptions,
}

#[derive(Clone, Copy)]
struct Proposal<'a> {
    source: Source<'a>,
    input: LocalId,
    acc: LocalId,
    site: u32,
    ty: Ty,
    op: BinOp,
    bound: u32,
    fallback: &'a [IrStmt],
}

fn propose(src: Source<'_>) -> Option<Proposal<'_>> {
    let IrStmt::SliceLoad { slice, .. } = src.body.first()? else {
        return None;
    };
    let IrStmt::Assign {
        dst,
        value: PureExpr::Binary { site_id, .. },
        ..
    } = src.body.last()?
    else {
        return None;
    };
    Some(Proposal {
        source: src,
        input: *slice,
        acc: *dst,
        site: *site_id,
        ty: U32,
        op: BinOp::Add,
        bound: 2,
        fallback: src.body,
    })
}

// One boolean contribution. Deliberately small grammar. No nested arithmetic
// or side effects. Only comparisons of the loaded byte with byte literals.
fn bit(term: &PureExpr, byte: LocalId) -> bool {
    let PureExpr::Cast {
        expr,
        to: ScalarTy::U32,
        sign_ext_bits: 0,
        ..
    } = term
    else {
        return false;
    };
    let compare = |e: &PureExpr| {
        matches!(e,
        PureExpr::Binary {op: BinOp::Lt | BinOp::Ge, lhs, rhs, ty: BOOL, ..}
        if matches!(**lhs, PureExpr::Local(id, BYTE, _) if id==byte)
        && matches!(**rhs, PureExpr::Int(0..=255, BYTE, _)))
    };
    match &**expr {
        PureExpr::Binary {
            op: BinOp::Or,
            lhs,
            rhs,
            ty: BOOL,
            ..
        } => compare(lhs) && compare(rhs),
        e => compare(e),
    }
}

struct Validated {
    acc: LocalId,
    site: u32,
}

fn check(src: Source<'_>, p: Proposal<'_>) -> Option<Validated> {
    let origin = p.source;
    if !ptr::eq(origin.f, src.f)
        || origin.iv != src.iv
        || !ptr::eq(origin.start, src.start)
        || !ptr::eq(origin.end, src.end)
        || !ptr::eq(origin.body, src.body)
        || !ptr::eq(origin.opts, src.opts)
        || !ptr::eq(p.fallback, src.body)
        || !src.opts.guard_sums
        || src.opts.force_all_checks
        || src.opts.audit_deleted_checks
        || p.op != BinOp::Add
        || p.ty != U32
        || p.bound != 2
        || !matches!(src.start, PureExpr::Int(0, U32, _))
    {
        return None;
    }
    let [
        IrStmt::SliceLoad {
            dst: temp,
            slice,
            index: PureExpr::Local(i, U32, _),
            site_id: read,
            ..
        },
        IrStmt::Let {
            dst: byte,
            value: PureExpr::Local(t, BYTE, _),
            ..
        },
        IrStmt::Assign {
            dst,
            value:
                PureExpr::Binary {
                    op: BinOp::Add,
                    ty: U32,
                    lhs,
                    rhs,
                    unchecked: false,
                    site_id,
                    ..
                },
            ..
        },
    ] = src.body
    else {
        return None;
    };
    if src.iv != *i
        || temp != t
        || temp == byte
        || p.input != *slice
        || p.acc != *dst
        || *site_id != p.site
        || !matches!(src.end, PureExpr::SliceLen{slice:id,..} if id==slice)
        || !matches!(**lhs,PureExpr::Local(id,U32,_) if id==*dst)
    {
        return None;
    }
    let PureExpr::Binary {
        op: BinOp::Add,
        ty: U32,
        lhs,
        rhs,
        site_id: inner,
        ..
    } = &**rhs
    else {
        return None;
    };
    if inner == site_id || read == site_id || read == inner || !bit(lhs, *byte) || !bit(rhs, *byte)
    {
        return None;
    }
    for (id, ty, mutable, param) in [
        (
            *slice,
            Ty::Slice {
                elem: ScalarTy::U8,
                writable: false,
            },
            false,
            true,
        ),
        (*i, U32, false, false),
        (*temp, BYTE, false, false),
        (*byte, BYTE, false, false),
        (*dst, U32, true, false),
    ] {
        let local = src.f.locals.get(id.0 as usize)?;
        if local.id != id
            || local.ty != ty
            || local.mode != ParamMode::In
            || local.is_mut != mutable
            || local.is_param != param
            || local.is_project
        {
            return None;
        }
    }
    Some(Validated {
        acc: *dst,
        site: *site_id,
    })
}

pub(super) fn guard(src: Source<'_>, end_tmp: u32) -> Option<(String, u32)> {
    let ok = check(src, propose(src)?)?;
    // Both operands are u32. MAX + 2*MAX < 2^34. C widens before
    // multiplication. Every successful prefix fits, including the final one.
    let test = format!(
        "_end_{end_tmp} != 0u && (uint64_t)l_{} + UINT64_C(2) * (uint64_t)_end_{end_tmp} <= UINT32_MAX",
        ok.acc.0
    );
    Some((test, ok.site))
}

#[cfg(test)]
mod tests {
    use super::*;
    const K: &str = include_str!("../../../examples/utf16_len.lsrk");
    #[test]
    fn mutations_are_rejected_before_emission() {
        let m = elaborate_source("text", &laser_syntax::compact::lower(K).unwrap());
        let f = &m.functions[0];
        let IrStmt::ForCounted {
            iv,
            start,
            end,
            body,
            ..
        } = &f.body[1]
        else {
            panic!()
        };
        let opts = EmitOptions {
            guard_sums: true,
            ..Default::default()
        };
        let s = Source {
            f,
            iv: *iv,
            start,
            end,
            body,
            opts: &opts,
        };
        let p = propose(s).unwrap();
        assert!(check(s, p).is_some());
        let copy = body.clone();
        for bad in [
            Proposal { bound: 1, ..p },
            Proposal {
                op: BinOp::Sub,
                ..p
            },
            Proposal {
                ty: Ty::Scalar(ScalarTy::I32),
                ..p
            },
            Proposal {
                site: p.site - 1,
                ..p
            },
            Proposal { acc: *iv, ..p },
            Proposal { input: *iv, ..p },
            Proposal {
                fallback: &copy,
                ..p
            },
            Proposal {
                source: Source { body: &copy, ..s },
                ..p
            },
            Proposal {
                source: Source { iv: p.acc, ..s },
                ..p
            },
        ] {
            assert!(check(s, bad).is_none());
        }
        let opts2 = opts.clone();
        assert!(check(Source { opts: &opts2, ..s }, p).is_none());
        for options in [
            EmitOptions {
                force_all_checks: true,
                ..opts.clone()
            },
            EmitOptions {
                audit_deleted_checks: true,
                ..opts.clone()
            },
            EmitOptions::default(),
        ] {
            let src = Source {
                opts: &options,
                ..s
            };
            assert!(guard(src, 0).is_none());
        }
        let b = crate::emit_module(&m, opts.clone());
        assert_eq!(b.validated_pairs, [p.site]);
        assert_eq!(b.guarded_checks, 1);
        assert_eq!(
            b.checks_emitted,
            crate::emit_module(&m, EmitOptions::default()).checks_emitted
        );
    }
}
