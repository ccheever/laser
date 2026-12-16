//! @ref LLP 0046.043#revision — two paths to one shared row transfer.
//! Permit paired reads before the condition but no store or flag writer.
use super::{
    BinOp, INDEXED, Terms, Word,
    portable::{local, offset, value},
};
use laser_ir::{IrFunction, IrStmt as S, LocalId, PureExpr as E, ScalarTy, Ty};

const U32: Ty = Ty::Scalar(ScalarTy::U32);

pub(super) struct Branch {
    pub start: usize,
    pub common: usize,
    pub field: usize,
}

pub(super) fn decode(body: &[u32], n: usize) -> Result<Branch, String> {
    let start = body
        .iter()
        .take_while(|&&w| w >> 24 == 0xad && w & (1 << 22) != 0)
        .count();
    let &[pair, cmn, eq, shift, cmp, hs, add, load, ..] = &body[start..] else {
        return Err("incomplete indexed guard".into());
    };
    let n = n as u32;
    let a = pair & 31;
    let b = (pair >> 10) & 31;
    let mark = (cmn >> 5) & 31;
    let t = shift & 31;
    let base = add & 31;
    let scratch = 9..=15;
    let field = if mark == b { 0 } else { 1 };
    let raw = if field == 0 { a } else { b };
    let dist = (eq >> 5) & 0x7ffff;
    let common = start + 2 + dist as usize;
    if [a, b, t, base].iter().any(|r| !scratch.contains(r))
        || a == b
        || (mark != a && mark != b)
        || common < start + 8
        || common > body.len()
        || pair != 0x29fe0000 + 1024 * b + 32 * n + a
        || cmn != 0x3100041f + 32 * mark
        || eq != 0x54000000 + 32 * dist
        || shift != 0x53027c00 + 32 * raw + t
        || cmp != 0x6b00001f + 65536 * (n + 3) + 32 * t
        || hs != 0x54000002 + 32 * (dist - 3)
        || add != 0x8b001400 + 65536 * t + 32 * (n + 2) + base
        || load != 0xad400000 + 1024 * ((load >> 10) & 31) + 32 * base + (load & 31)
    {
        return Err("invalid indexed branch, register or address".into());
    }
    Ok(Branch {
        start,
        common,
        field,
    })
}

fn shifted(e: &E, op: BinOp, id: LocalId) -> bool {
    matches!(e,E::Binary{op:x,lhs,rhs,..} if *x==op && e.ty()==U32 && lhs.ty()==U32 && local(lhs,id) && matches!(&**rhs,E::Int(2,..)))
}

pub(super) fn prefix<'a>(
    f: &IrFunction,
    body: &'a [S],
    iv: LocalId,
    desc: LocalId,
    src: LocalId,
    state: &[LocalId],
    env: &mut [Option<Word>],
    terms: &mut Terms,
    take: bool,
) -> Result<(usize, &'a [S]), String> {
    let bad = "expected marker test and bounded indexed read";
    let [
        S::SliceLoad {
            dst: first_word,
            slice: first,
            index: i,
            ..
        },
        S::Let {
            dst: a, value: va, ..
        },
        S::SliceLoad {
            dst: second_word,
            slice: second,
            index: j,
            ..
        },
        S::Let {
            dst: b, value: vb, ..
        },
        S::If {
            cond:
                E::Binary {
                    op: BinOp::Ne,
                    lhs: marker,
                    rhs: sentinel,
                    ..
                },
            then_body,
            else_body,
            ..
        },
        rest @ ..,
    ] = body
    else {
        return Err(bad.into());
    };
    let protected = |id: &LocalId| *id == iv || f.params.contains(id);
    let scalar = |id: &LocalId| !protected(id) && f.locals[id.0 as usize].ty == U32;
    if ![first_word, second_word, a, b].into_iter().all(scalar)
        || marker.ty() != U32
        || sentinel.ty() != U32
        || !local(va, *first_word)
        || !local(vb, *second_word)
        || *first != desc
        || *second != desc
        || offset(i, iv) != Some(0)
        || offset(j, iv) != Some(1)
        || !else_body.is_empty()
        || !matches!(&**sentinel, E::Int(0xffffffff, ..))
    {
        return Err(bad.into());
    }
    let (field, raw) = if local(marker, *b) {
        (0, *a)
    } else if local(marker, *a) {
        (1, *b)
    } else {
        return Err(bad.into());
    };
    let [
        S::Let {
            dst: row, value: v, ..
        },
        S::If {
            cond:
                E::Binary {
                    op: BinOp::Lt,
                    lhs,
                    rhs,
                    ..
                },
            then_body,
            else_body,
            ..
        },
    ] = then_body.as_slice()
    else {
        return Err(bad.into());
    };
    if !scalar(row)
        || lhs.ty() != U32
        || rhs.ty() != U32
        || !shifted(v, BinOp::Shr, raw)
        || !local(lhs, *row)
        || !else_body.is_empty()
        || !matches!(&**rhs,E::Binary{op:BinOp::Shr,lhs,rhs,..}
            if matches!(&**lhs,E::SliceLen{slice,..} if *slice==src) && matches!(&**rhs,E::Int(2,..)))
    {
        return Err(bad.into());
    }
    let [
        S::Let {
            dst: base,
            value: v,
            ..
        },
        inner @ ..,
    ] = then_body.as_slice()
    else {
        return Err(bad.into());
    };
    if !scalar(base) || !shifted(v, BinOp::Shl, *row) {
        return Err(bad.into());
    }
    if take {
        for s in inner {
            let (id, w) = match s {
                S::SliceLoad {
                    dst, slice, index, ..
                } if *slice == src => (*dst, INDEXED[offset(index, *base).ok_or(bad)?]),
                S::Let { dst, value: v, .. } => (*dst, value(v, env, terms)?),
                S::Assign { dst, value: v, .. } if state.contains(dst) => {
                    (*dst, value(v, env, terms)?)
                }
                _ => {
                    return Err(
                        "indexed branch permits only source reads and bitwise state updates".into(),
                    );
                }
            };
            if protected(&id) || f.locals[id.0 as usize].ty != Ty::Scalar(ScalarTy::U64) {
                return Err("indexed branch changes a cursor or parameter".into());
            }
            env[id.0 as usize] = Some(w);
        }
    }
    Ok((field, rest))
}
