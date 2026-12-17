//! @ref LLP 0046.044.006#review-revision — propose column checks
//! from a typed validator. Recognition alone never admits a load.
//! @ref LLP 0046.044.007#revision — share the resolved walk between
//! the test caller and the machine trial. No source spelling is a key.
use crate::{FnId, IrFunction, IrModule, IrStmt as S, LocalId as Id, PureExpr as E, ScalarTy, Ty};
use laser_syntax::BinOp as B;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Column {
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
struct Walk {
    loop_index: usize,
    slot: Id,
    cursor: Id,
    bits: u32,
    lanes: BTreeSet<u32>,
}

fn project(v: &IrFunction) -> Option<Walk> {
    let mut sizes = BTreeMap::new();
    let mut zero = BTreeSet::new();
    let mut grouped = BTreeSet::new();
    let mut loads = BTreeMap::new();
    let mut lanes = BTreeSet::new();
    for (loop_index, st) in v.body.iter().enumerate() {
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
            || v.locals[slot.0 as usize].is_mut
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
        return Some(Walk {
            loop_index,
            slot,
            cursor: i,
            bits: width.trailing_zeros(),
            lanes,
        });
    }
    None
}

pub fn discover(m: &IrModule, f: &IrFunction) -> Result<Vec<Column>, String> {
    let mut columns = BTreeSet::new();
    for validation in &f.validated {
        let v = m.func(validation.validator);
        if let Some(Walk {
            slot, bits, lanes, ..
        }) = project(v)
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

/// The typed walk and the ordered substitution for a private function.
/// Neither the K source nor a query can supply a plan to the backend.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub validator: FnId,
    pub slot: Id,
    pub cursor: Id,
    pub bits: u32,
    pub lanes: BTreeSet<u32>,
    loop_index: usize,
    consumer: FnId,
    arguments: Vec<Id>,
    input: usize,
}

impl Plan {
    // @ref LLP 0046.044.010#revision — compare only facts owned by
    // the validator. Both plans must be reconstructed in one module.
    pub fn same_walk(&self, other: &Self) -> bool {
        self.validator == other.validator
            && self.slot == other.slot
            && self.cursor == other.cursor
            && self.loop_index == other.loop_index
            && self.bits == other.bits
            && self.lanes == other.lanes
    }

    // A later pass can reuse the same cursor, even in the same
    // function. Match the unique statement in this resolved body.
    pub fn advances(&self, f: &IrFunction, stmt: &S) -> bool {
        if self.validator != f.id {
            return false;
        }
        let Some(S::While { body, .. }) = f.body.get(self.loop_index) else {
            return false;
        };
        body.last().is_some_and(|end| std::ptr::eq(end, stmt))
    }

    // Both C units require the same substitution. Until paired with
    // their particular trial and caller by the CLI, neither can link.
    pub fn link_header(&self) -> String {
        format!(
            "/* checked walk {self:?} */\n#ifndef LASER_ROW_INNER\n#error missing checked field caller\n#endif\n#define laser_inner LASER_ROW_INNER\n"
        )
    }
}

pub fn plan(m: &IrModule, f: &IrFunction) -> Result<Plan, String> {
    let fail = || "reuse fields needs one validated whole immutable table".to_string();
    if m.has_errors()
        || !m.externs.is_empty()
        || !m.imported_fns.is_empty()
        || f.is_pub
        || f.export_abi
    {
        return Err(fail());
    }
    let [validation] = f.validated.as_slice() else {
        return Err(fail());
    };
    let v = m.func(validation.validator);
    crate::validated::recheck(m)?;
    let Walk {
        loop_index,
        slot,
        cursor,
        bits,
        lanes,
    } = project(v).ok_or_else(fail)?;
    let param = v.params.iter().position(|&p| p == slot).ok_or_else(fail)?;
    let arg = validation.inputs.get(param).ok_or_else(fail)?;
    let input = f.params.iter().position(|p| p == arg).ok_or_else(fail)?;
    if lanes.is_empty()
        || !matches!(
            f.locals[arg.0 as usize].ty,
            Ty::Slice {
                elem: ScalarTy::U32,
                writable: false
            }
        )
        || v.params.len() != validation.inputs.len()
        || v.is_pub
        || v.export_abi
    {
        return Err(fail());
    }
    Ok(Plan {
        loop_index,
        validator: v.id,
        slot,
        cursor,
        bits,
        lanes,
        consumer: f.id,
        arguments: validation.inputs.clone(),
        input,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // @ref LLP 0046.044.007#revision — simulate a stale plan after
    // a change in the typed module, even if old diagnostics stay empty.
    #[test]
    fn recheck_the_whole_validator_and_formal_on_reuse() {
        let src = include_str!("../../../examples/direct/linked_pairs.lsrk");
        let beam = laser_syntax::compact::lower(src).unwrap();
        let m = crate::elaborate_k("pair", &beam, &[], None).0;
        let get = |m: &IrModule| plan(m, m.functions.iter().find(|f| f.name == "gather").unwrap());
        let p = get(&m).unwrap();
        let k = p.validator.0 as usize;
        let mut mutable = m.clone();
        mutable.functions[k].locals[p.slot.0 as usize].is_mut = true;
        assert!(get(&mutable).is_err());

        let mut replaced = m.clone();
        let v = &mut replaced.functions[k];
        v.body.insert(
            v.body.len() - 1,
            S::Assign {
                dst: p.slot,
                value: E::Local(p.slot, v.locals[p.slot.0 as usize].ty, v.span),
                span: v.span,
            },
        );
        assert!(
            get(&replaced)
                .unwrap_err()
                .contains("immutable field input changed")
        );

        let mut delegated = m.clone();
        let call = m
            .functions
            .iter()
            .find(|f| f.name == "digest")
            .unwrap()
            .body
            .iter()
            .find(|s| matches!(s, S::Call { .. }))
            .unwrap()
            .clone();
        let v = &mut delegated.functions[k];
        v.body.insert(v.body.len() - 1, call);
        assert!(get(&delegated).is_err());
    }
}
