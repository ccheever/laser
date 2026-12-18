//! @ref LLP 0049.019.000#revision — before the caller overwrites x,
//! certify r <= limit from r <= x and x <= limit (or the dual).
//! Lean checks every new goal against the same original afterCall.

use crate::cert_extract::ProofCert;
use crate::farkas::LinIneq;

fn difference(h: &LinIneq) -> Option<(usize, usize)> {
    if !h.cancelled.is_empty() || h.coeffs.len() != 2 {
        return None;
    }
    let end = |sign| {
        h.coeffs
            .iter()
            .find_map(|(&v, &k)| (k == sign).then_some(v))
    };
    Some((end(1)?, end(-1)?))
}

pub(crate) fn project(
    hyps: &[LinIneq],
    first_result_fact: usize,
    active: &[LinIneq],
    result: usize,
    is_input: impl Fn(usize) -> bool,
) -> Vec<(LinIneq, ProofCert)> {
    let mut extra = Vec::new();
    if active.is_empty() || active.len() > 8 || hyps.len() > 128 {
        return extra;
    }
    for inv in active {
        let Some((x, y)) = difference(inv) else {
            continue;
        };
        if x == result || y == result {
            continue;
        }
        let Some(i) = hyps[..first_result_fact].iter().position(|h| h == inv) else {
            continue;
        };
        for (j, bound) in hyps.iter().enumerate().skip(first_result_fact) {
            let (a, b) = match difference(bound) {
                Some((r, v)) if r == result && v == x && is_input(v) => (result, y),
                Some((v, r)) if r == result && v == y && is_input(v) => (x, result),
                _ => continue,
            };
            let Some(rhs) = inv.rhs.checked_add(bound.rhs) else {
                continue;
            };
            let goal = LinIneq::from_terms([(a, 1), (b, -1)], rhs);
            // Even a cancelled occurrence can disappear on assignment.
            let covered =
                |h: &LinIneq| h.cancelled.is_empty() && h.coeffs == goal.coeffs && h.rhs <= rhs;
            if hyps.iter().any(covered) || extra.iter().any(|(h, _)| covered(h)) {
                continue;
            }
            let proof = ProofCert::FarkasCG {
                mults: vec![(i, 1), (j, 1)],
                div: 1,
            };
            if proof.verify(hyps, &goal) {
                // A later, tighter postcondition must not consume another
                // slot or be lost when the fourth pair has already arrived.
                if let Some(pair) = extra.iter_mut().find(|(h, _)| h.coeffs == goal.coeffs) {
                    *pair = (goal, proof);
                } else if extra.len() < 4 {
                    extra.push((goal, proof));
                }
            }
        }
    }
    extra
}

#[cfg(test)]
mod tests {
    use super::*;

    fn le(a: usize, b: usize, rhs: i128) -> LinIneq {
        LinIneq::from_terms([(a, 1), (b, -1)], rhs)
    }

    #[test]
    fn project_only_from_exact_live_premises() {
        let inv = le(0, 1, 0);
        let h = [inv.clone(), le(1, 2, -1)];
        let derive = |h: &[LinIneq]| project(h, 1, &h[..1], 2, |v| v == 1);
        let ok = derive(&h);
        assert_eq!(ok.len(), 1);
        assert_eq!(ok[0].0, le(0, 2, -1));
        assert!(ok[0].1.verify(&h, &ok[0].0));
        assert!(project(&h, 1, &h[..1], 2, |_| false).is_empty());
        assert!(project(&h, 0, &h[..1], 2, |_| true).is_empty());
        assert!(derive(&[inv.clone(), le(1, 2, -1), le(0, 2, -2)]).is_empty());
        assert!(derive(&[le(0, 1, i128::MIN), le(1, 2, -1)]).is_empty());
        let stale = LinIneq::from_terms([(0, 1), (2, -1), (1, 1), (1, -1)], -1);
        assert_eq!(derive(&[inv.clone(), le(1, 2, -1), stale]), ok);
        let cancelled = LinIneq::from_terms([(1, 1), (2, -1), (3, 1), (3, -1)], -1);
        assert!(derive(&[inv, cancelled]).is_empty());
    }

    #[test]
    fn only_the_tightest_bound_counts_towards_the_limit() {
        for rhs in [[0, -1], [-1, 0]] {
            let mut h: Vec<_> = (1..=5).map(|i| le(0, i, 0)).collect();
            h.extend(rhs.map(|b| le(6, 0, b)));
            let goals = project(&h, 5, &h[..5], 6, |_| true);
            assert_eq!(goals.len(), 4);
            for (i, (g, pf)) in goals.iter().enumerate() {
                assert_eq!(*g, le(6, i + 1, -1));
                assert!(pf.verify(&h, g));
            }
        }
    }

    #[test]
    fn projection_is_bounded_and_never_cites_a_sibling() {
        let mut h: Vec<_> = (1..=8).map(|i| le(0, i, 0)).collect();
        h.resize(127, le(0, 1, 0));
        h.push(le(9, 0, -1));
        let derive = |n| project(&h, 127, &h[..n], 9, |_| true);
        let goals = derive(8);
        assert_eq!(goals.len(), 4);
        for (i, (g, pf)) in goals.iter().enumerate() {
            assert_eq!(*g, le(9, i + 1, -1));
            assert!(pf.verify(&h, g));
        }
        assert!(derive(9).is_empty());
        h.push(le(9, 0, 0));
        assert!(project(&h, 127, &h[..8], 9, |_| true).is_empty());
    }
}
