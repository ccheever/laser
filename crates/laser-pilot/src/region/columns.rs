//! @ref LLP 0046.044.006#review-revision — propose column checks
//! from a typed validator. The adapter must check them independently
//! on each actual loan. Recognition alone is never an admission test.
use super::{IrFunction, IrModule, Result, ScalarTy, Ty};
use laser_ir::{IrStmt as S, LocalId as Id, PureExpr as E};
use laser_syntax::BinOp as B;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Column {
    pub arg: usize,
    pub bits: u32,
    pub lane: u32,
}

fn binary(e: &E, want: B) -> Option<(&E, &E)> {
    match e {
        E::Binary { op, lhs, rhs, .. } if *op == want => Some((lhs, rhs)),
        _ => None,
    }
}

fn word(e: &E) -> Option<u32> {
    match e {
        E::Int(n, Ty::Scalar(ScalarTy::U32), _) => u32::try_from(*n).ok(),
        _ => None,
    }
}

fn local(e: &E) -> Option<Id> {
    match e {
        E::Local(id, ..) => Some(*id),
        _ => None,
    }
}

fn rejects(st: &S) -> Option<&E> {
    if let S::If {
        cond,
        then_body,
        else_body,
        ..
    } = st
        && else_body.is_empty()
        && matches!(
            then_body.as_slice(),
            [S::Return {
                value: Some(E::Bool(false, _)),
                ..
            }]
        )
    {
        return Some(cond);
    }
    None
}

fn length(e: &E, sizes: &BTreeMap<Id, Id>) -> Option<Id> {
    match e {
        E::SliceLen { slice, .. } => Some(*slice),
        _ => sizes.get(&local(e)?).copied(),
    }
}

// All successful paths must finish the first whole-column traversal.
// A rejection may leave earlier. No break, continue, nested conditional
// or other write to the induction variable can skip a record.
fn project(v: &IrFunction) -> Option<(Id, u32, BTreeSet<u32>)> {
    let mut sizes = BTreeMap::new();
    let mut zero = BTreeSet::new();
    let mut grouped = BTreeSet::new();
    let mut loads = BTreeMap::new();
    let mut lanes = BTreeSet::new();
    for st in &v.body {
        if let S::Let { dst, value, .. } = st {
            if word(value) == Some(0) {
                zero.insert(*dst);
            }
            if let Some(id) = length(value, &sizes)
                && !v.locals[dst.0 as usize].is_mut
            {
                sizes.insert(*dst, id);
            }
            continue;
        }
        if let Some(cond) = rejects(st) {
            let mut tests = vec![cond];
            while let Some(test) = tests.pop() {
                if let Some((a, b)) = binary(test, B::Or) {
                    tests.extend([a, b]);
                } else if let Some((lhs, z)) = binary(test, B::Ne)
                    && word(z) == Some(0)
                    && let Some((len, mask)) = binary(lhs, B::BitAnd)
                    && let (Some(id), Some(n)) = (length(len, &sizes), word(mask))
                {
                    grouped.insert((id, n));
                }
            }
            continue;
        }
        let S::While {
            cond,
            body,
            guard_len: 0,
            ..
        } = st
        else {
            return None;
        };
        let (remaining, group) = binary(cond, B::Ge)?;
        let (len, cursor) = binary(remaining, B::Sub)?;
        let slot = length(len, &sizes)?;
        let i = local(cursor)?;
        let width = word(group)?;
        if !matches!(width, 2 | 4)
            || !grouped.contains(&(slot, width - 1))
            || !zero.contains(&i)
            || !matches!(
                v.locals[slot.0 as usize].ty,
                Ty::Slice {
                    elem: ScalarTy::U32,
                    writable: false
                }
            )
        {
            return None;
        }
        let (S::Assign { dst, value, .. }, body) = body.split_last()? else {
            return None;
        };
        let (lhs, step) = binary(value, B::Add).or_else(|| binary(value, B::WrapAdd))?;
        if *dst != i || local(lhs) != Some(i) || word(step) != Some(width) {
            return None;
        }
        for stmt in body {
            // Reject a destination which could replace a tracked value,
            // even if a producer supplies something other than fresh ANF.
            if let S::SliceLoad { dst, .. } | S::Let { dst, .. } = stmt
                && (*dst == i
                    || sizes.contains_key(dst)
                    || loads.contains_key(dst)
                    || v.locals[dst.0 as usize].is_param)
            {
                return None;
            }
            match stmt {
                S::SliceLoad {
                    dst, slice, index, ..
                } if *slice == slot => {
                    let lane = if local(index) == Some(i) {
                        0
                    } else {
                        let (a, b) = binary(index, B::Add)?;
                        if local(a) != Some(i) {
                            return None;
                        }
                        word(b)?
                    };
                    if lane >= width {
                        return None;
                    }
                    loads.insert(*dst, lane);
                }
                S::Let { dst, value, .. } => {
                    if let Some(lane) = local(value).and_then(|id| loads.get(&id)).copied()
                        && !v.locals[dst.0 as usize].is_mut
                    {
                        loads.insert(*dst, lane);
                    }
                }
                S::Assign { dst, .. }
                    if *dst != i && !loads.contains_key(dst) && !sizes.contains_key(dst) => {}
                _ => {
                    let cond = rejects(stmt)?;
                    if let Some((test, bad)) = binary(cond, B::And)
                        && let Some((x, none)) = binary(test, B::Ne)
                        && word(none) == Some(u32::MAX)
                        && let Some(id) = local(x)
                        && let Some(lane) = loads.get(&id)
                        && let Some((bound, alignment)) = binary(bad, B::Or)
                        && let Some((offset, n)) = binary(bound, B::Ge)
                        && local(offset) == Some(id)
                        && length(n, &sizes) == Some(slot)
                        && let Some((masked, z)) = binary(alignment, B::Ne)
                        && word(z) == Some(0)
                        && let Some((offset, mask)) = binary(masked, B::BitAnd)
                        && local(offset) == Some(id)
                        && word(mask) == Some(width - 1)
                    {
                        lanes.insert(*lane);
                    }
                }
            }
        }
        return Some((slot, width.trailing_zeros(), lanes));
    }
    None
}

pub(super) fn discover(m: &IrModule, f: &IrFunction) -> Result<Vec<Column>> {
    let mut columns = BTreeSet::new();
    for validation in &f.validated {
        let v = m.func(validation.validator);
        if let Some((slot, bits, lanes)) = project(v)
            && let Some(param) = v.params.iter().position(|&p| p == slot)
            && let Some(&id) = validation.inputs.get(param)
            && let Some(arg) = f.params.iter().position(|&p| p == id)
        {
            columns.extend(lanes.into_iter().map(|lane| Column { arg, bits, lane }));
        }
    }
    if columns.is_empty() || columns.len() > 8 {
        return Err(
            "check fields needs 1–8 optional row offsets in a validated immutable u32 input".into(),
        );
    }
    Ok(columns.into_iter().collect())
}
