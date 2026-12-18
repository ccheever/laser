//! @ref LLP 0035.002#complete-rows — bound a quotient or retain
//! an exact checked product, then propose ordinary Farkas certificates.

use crate::cert_extract::ProofCert;
use crate::domain_ops::expr_as_var;
use crate::farkas::LinIneq;
use crate::witness::FnWitnessBuilder;
use laser_ir::{PureExpr, ScalarTy, Ty};
use laser_syntax::BinOp;

impl FnWitnessBuilder<'_> {
    // Mirror strideHyps in Checker.lean. A tag on a variable is insufficient
    // evidence of nonnegativity for truncated division in the Lean semantics.
    pub(crate) fn stride_bounds(
        &self,
        hyps: &[LinIneq],
        dst: usize,
        ty: ScalarTy,
        rhs: &PureExpr,
    ) -> Option<(LinIneq, Option<LinIneq>)> {
        let PureExpr::Binary {
            op,
            lhs,
            rhs,
            ty: Ty::Scalar(ScalarTy::U32),
            ..
        } = rhs
        else {
            return None;
        };
        let PureExpr::Int(d, Ty::Scalar(ScalarTy::U32), _) = **rhs else {
            return None;
        };
        if ty != ScalarTy::U32
            || lhs.ty() != Ty::Scalar(ScalarTy::U32)
            || !(2..=i128::from(u32::MAX)).contains(&d)
        {
            return None;
        }
        let src = expr_as_var(lhs, &self.vmap)?;
        if src == dst || !self.expr_value_fits_ty(hyps, ty, lhs) {
            return None;
        }
        let one = |h| Some((h, None));
        match op {
            // @ref LLP 0043.015.003#after-a-successful-assignment — truncated
            // remainder of a bounded unsigned source lies below the divisor.
            BinOp::Rem => one(LinIneq::from_terms([(dst, 1)], d - 1)),
            BinOp::Div => one(LinIneq::from_terms([(dst, d), (src, -1)], 0)),
            // @ref LLP 0049.015.001#revision — only after successful checked Mul.
            BinOp::Mul => Some((
                LinIneq::from_terms([(dst, 1), (src, -d)], 0),
                Some(LinIneq::from_terms([(dst, -1), (src, d)], 0)),
            )),
            _ => None,
        }
    }
}

// Octagons cannot express d*n <= len or at <= d*i. As with user
// invariants, both incoming edges still need proofs at each join.
pub(crate) fn propose_bounds(invs: &mut Vec<LinIneq>, hyps: &[LinIneq]) {
    for h in hyps {
        if h.rhs == 0
            && h.coeffs.len() == 2
            && h.coeffs.values().any(|&k| k.unsigned_abs() > 1)
            && !invs.contains(h)
        {
            invs.push(h.clone());
        }
    }
}

// Extract the two distinct variables in a*x - b*y <= rhs.
fn difference(h: &LinIneq, a: i128, b: i128) -> Option<(usize, usize)> {
    if h.coeffs.len() != 2 {
        return None;
    }
    let (&x, _) = h.coeffs.iter().find(|&(_, &k)| k == a)?;
    let (&y, _) = h.coeffs.iter().find(|&(_, &k)| k == -b)?;
    Some((x, y))
}

fn strongest(hyps: &[LinIneq], var: usize, sign: i128) -> Option<usize> {
    hyps.iter()
        .enumerate()
        .filter(|(_, h)| h.coeffs.len() == 1 && h.coeffs.get(&var) == Some(&sign))
        .min_by_key(|(_, h)| h.rhs)
        .map(|(index, _)| index)
}

// d*(i-n <= -1) plus d*n <= len gives d*i - len <= -d. A final
// coefficient check is essential. Neither names nor loop shapes are proof.
pub(crate) fn prove(hyps: &[LinIneq], goal: &LinIneq) -> Option<ProofCert> {
    let (&x, &scale) = goal.coeffs.iter().find(|&(_, &c)| c > 0)?;
    let target = match goal.coeffs.len() {
        1 => None,
        2 => Some(difference(goal, scale, 1)?.1),
        _ => return None,
    };
    for (q, quotient) in hyps.iter().enumerate() {
        if quotient.rhs != 0 || quotient.coeffs.len() != 2 {
            continue;
        }
        let Some(&d) = quotient
            .coeffs
            .values()
            .find(|&&c| c > 1 && c <= i128::from(u32::MAX))
        else {
            continue;
        };
        let Some((n, len)) = difference(quotient, d, 1) else {
            continue;
        };
        if scale != 1 && scale != d {
            continue;
        }
        let mut base = vec![(q, 1)];
        if target != Some(len) {
            let Some(upper) = strongest(hyps, len, 1) else {
                continue;
            };
            base.push((upper, 1));
        }
        for (g, guard) in hyps.iter().enumerate() {
            if guard.rhs >= 0 || guard.coeffs.get(&n) != Some(&-1) {
                continue;
            }
            let Some((i, _)) = difference(guard, 1, 1) else {
                continue;
            };
            let mut mults = base.clone();
            mults.push((g, d as u64));
            let mut div = 1;
            if x == i && scale == 1 {
                // The row ordinal indexes a separate array. Its capacity
                // needs its own lower bound, e.g. 18 words fit six slots.
                div = d as u64;
                if let Some(slots) = target {
                    let Some(lower) = strongest(hyps, slots, -1) else {
                        continue;
                    };
                    mults.push((lower, div));
                }
            } else if scale == 1 {
                let Some(p) = hyps
                    .iter()
                    .position(|h| h.rhs == 0 && difference(h, 1, d) == Some((x, i)))
                else {
                    continue;
                };
                mults.push((p, 1));
            } else if x != i {
                continue;
            }
            let pf = ProofCert::FarkasCG { mults, div };
            if pf.verify(hyps, goal) {
                return Some(pf);
            }
        }
    }
    None
}

#[test]
fn complete_rows_need_the_right_length_and_independent_capacity() {
    let [n, len, i, at, slots] = [0, 1, 2, 3, 4];
    let hyps = [
        LinIneq::from_terms([(n, 3), (len, -1)], 0),
        LinIneq::from_terms([(i, 1), (n, -1)], -1),
        LinIneq::from_terms([(at, 1), (i, -3)], 0),
        LinIneq::from_terms([(len, 1)], 18),
        LinIneq::from_terms([(slots, -1)], -6),
    ];
    for (goal, needed) in [
        (
            LinIneq::from_terms([(at, 1), (len, -1)], -3),
            &[0, 1, 2][..],
        ),
        (
            LinIneq::from_terms([(i, 1), (slots, -1)], -1),
            &[0, 1, 3, 4],
        ),
        (
            LinIneq::from_terms([(at, 1)], i128::from(u32::MAX) - 2),
            &[0, 1, 2, 3],
        ),
    ] {
        assert!(prove(&hyps, &goal).unwrap().verify(&hyps, &goal));
        for &index in needed {
            let mut missing = hyps.to_vec();
            missing.remove(index);
            assert!(prove(&missing, &goal).is_none());
        }
    }
    assert!(prove(&hyps, &LinIneq::from_terms([(at, 1), (len, -1)], -4)).is_none());
    let mut wider = hyps;
    wider[3].rhs = 21;
    assert!(prove(&wider, &LinIneq::from_terms([(i, 1), (slots, -1)], -1)).is_none());
}
