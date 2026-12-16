//! @ref LLP 0046.041#revision — the exact portable domain is checked
//! in the typed program, including its behavior on a malformed range.
use super::{BinOp, ONES, ReverseLoop, Step, Terms, Word};
use laser_ir::{IrFunction, IrStmt as S, LocalId, PureExpr as E, ScalarTy, Ty};

pub(super) fn local(e: &E, id: LocalId) -> bool {
    matches!(e,E::Local(x,..) if *x==id)
}

fn result(s: &S, ids: &[LocalId]) -> bool {
    matches!(s,S::Return{value:Some(E::RecordLit{fields,..}),..}
        if fields.len()==ids.len() && fields.iter().zip(ids).all(|(e,id)|local(e,*id)))
}

fn guard(s: &S, j: usize, cols: &[LocalId], lo: LocalId, hi: LocalId, inputs: &[LocalId]) -> bool {
    let S::If {
        cond: E::Binary { op, lhs, rhs, .. },
        then_body,
        else_body,
        ..
    } = s
    else {
        return false;
    };
    if !else_body.is_empty() || !matches!(&then_body[..],[exit] if result(exit,inputs)) {
        return false;
    }
    if j == 0 {
        *op == BinOp::Gt && local(lhs, lo) && local(rhs, hi)
    } else if j <= cols.len() {
        *op == BinOp::Gt
            && local(lhs, hi)
            && matches!(&**rhs,E::SliceLen{slice,..} if *slice==cols[j-1])
    } else {
        let E::Binary {
            op: BinOp::BitAnd,
            lhs: delta,
            rhs: mask,
            ..
        } = &**lhs
        else {
            return false;
        };
        *op == BinOp::Ne
            && matches!(&**rhs, E::Int(0, ..))
            && matches!(&**mask, E::Int(3, ..))
            && matches!(&**delta,E::Binary{op:BinOp::Sub,lhs,rhs,..} if local(lhs,hi) && local(rhs,lo))
    }
}

pub(super) fn offset(index: &E, iv: LocalId) -> Option<usize> {
    match index {
        E::Local(x, ..) if *x == iv => Some(0),
        E::Binary {
            op: BinOp::Add,
            lhs,
            rhs,
            ..
        } if local(lhs, iv) => {
            if let E::Int(k @ 0..=3, ..) = &**rhs {
                Some(*k as usize)
            } else {
                None
            }
        }
        _ => None,
    }
}

pub(super) fn value(e: &E, env: &[Option<Word>], terms: &mut Terms) -> Result<Word, String> {
    match e {
        E::Local(x, Ty::Scalar(ScalarTy::U64), ..) => {
            env[x.0 as usize].ok_or("reverse step reads unbound state".into())
        }
        E::Int(n, Ty::Scalar(ScalarTy::U64), _) if *n == i128::from(u64::MAX) => Ok(ONES),
        E::Binary {
            op: op @ (BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor),
            lhs,
            rhs,
            ty: Ty::Scalar(ScalarTy::U64),
            ..
        } => {
            let x = value(lhs, env, terms)?;
            let y = value(rhs, env, terms)?;
            Ok(terms.op(*op, x, y))
        }
        _ => Err("expected total u64 bit operations in reverse step".into()),
    }
}

pub(super) fn step(
    f: &IrFunction,
    spec: &ReverseLoop,
    terms: &mut Terms,
    take: bool,
) -> Result<Step, String> {
    let n = spec.edits().len();
    let (views, args) = f.params.split_at(spec.count_reg());
    let cols = &views[..n];
    let [lo, hi, inputs @ ..] = args else {
        unreachable!()
    };
    let mut step = Step::initial(spec);
    let mut env = vec![None; f.locals.len()];
    let mut state = vec![];
    let Some((guards, tail)) = f.body.split_at_checked(views.len() + 2) else {
        return Err("missing reverse guards".into());
    };
    for (j, s) in guards.iter().enumerate() {
        if !guard(s, j, views, *lo, *hi, inputs) {
            return Err(format!(
                "expected reverse range guard {} returning initial state",
                j + 1
            ));
        }
    }
    let Some((init, tail)) = tail.split_at_checked(inputs.len()) else {
        return Err("missing reverse state".into());
    };
    for ((s, &arg), &word) in init.iter().zip(inputs).zip(&step.state) {
        let S::Let { dst, value, .. } = s else {
            return Err("expected reverse state initialization".into());
        };
        if !local(value, arg) {
            return Err("initialize reverse state in argument order".into());
        }
        state.push(*dst);
        env[dst.0 as usize] = Some(word);
    }
    let [
        S::Let {
            dst: iv,
            value: start,
            ..
        },
        S::While {
            cond:
                E::Binary {
                    op: BinOp::Gt,
                    lhs,
                    rhs,
                    ..
                },
            guard_len: 0,
            invariants,
            decreases: None,
            body,
            ..
        },
        exit,
    ] = tail
    else {
        return Err("expected reverse cursor, while and record return".into());
    };
    if !local(start, *hi)
        || !local(lhs, *iv)
        || !local(rhs, *lo)
        || !invariants.is_empty()
        || !result(exit, &state)
    {
        return Err("expected hi down to lo, returning the reverse state in order".into());
    }
    let [
        S::Assign {
            dst,
            value:
                E::Binary {
                    op: BinOp::Sub,
                    lhs,
                    rhs,
                    ..
                },
            ..
        },
        body @ ..,
    ] = body.as_slice()
    else {
        return Err("missing reverse cursor decrement".into());
    };
    if dst != iv || !local(lhs, *iv) || !matches!(&**rhs, E::Int(4, ..)) {
        return Err("reverse must advance four words per iteration".into());
    }
    let body = if let Some(c) = spec.source() {
        let (field, rest) = super::indexed::prefix(
            f, body, *iv, views[n], cols[c], &state, &mut env, terms, take,
        )?;
        step.field = Some(field);
        rest
    } else {
        body
    };
    let address = |base: &LocalId, index: &E| -> Result<(usize, usize), String> {
        let c = cols
            .iter()
            .position(|x| x == base)
            .ok_or("unknown reverse column")?;
        Ok((
            c,
            offset(index, *iv).ok_or("reverse access outside current row")?,
        ))
    };
    let mut written = vec![[false; 4]; n];
    for s in body {
        // @ref LLP 0046.042#revision — after the decrement no
        // instruction can change the bounds or redirect a column.
        if let S::Let { dst, .. } | S::Assign { dst, .. } | S::SliceLoad { dst, .. } = s
            && (*dst == *iv || f.params.contains(dst))
        {
            return Err("reverse step changes a cursor or parameter".into());
        }
        match s {
            S::SliceLoad {
                dst, slice, index, ..
            } => {
                let (c, j) = address(slice, index)?;
                env[dst.0 as usize] = Some(step.columns[c][j]);
            }
            S::Let { dst, value: v, .. } | S::Assign { dst, value: v, .. } => {
                env[dst.0 as usize] = Some(value(v, &env, terms)?);
            }
            S::SliceStore {
                slice,
                index,
                value: v,
                ..
            } => {
                let (c, j) = address(slice, index)?;
                if !spec.edits()[c] || written[c][j] {
                    return Err("duplicate or unauthorized reverse store".into());
                }
                written[c][j] = true;
                step.columns[c][j] = value(v, &env, terms)?;
            }
            _ => return Err("unsupported statement in reverse step".into()),
        }
    }
    if written
        .iter()
        .zip(spec.edits())
        .any(|(row, &edit)| *row != [edit; 4])
    {
        return Err("expected one full row per edited column".into());
    }
    for (i, id) in state.iter().enumerate() {
        step.state[i] = env[id.0 as usize].ok_or("lost reverse state")?;
    }
    Ok(step)
}
