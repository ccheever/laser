//! @ref LLP 0049.015.001#revision — eliminate exact definitions to
//! propose a flat Farkas certificate. Only original premise indices leave
//! this search. The independent checker knows nothing about pivots.
use crate::{LinIneq, ProofCert, domain_ops::MAX_PACK};

const PREMISES: usize = 256;
const ATTEMPTS: usize = 64;

#[derive(Clone, Default)]
pub(crate) struct Budget(usize);

fn usable(h: &LinIneq) -> bool {
    h.cancelled.is_empty() && h.coeffs.keys().all(|&id| id < MAX_PACK)
}

fn opposite(a: &LinIneq, b: &LinIneq) -> bool {
    a.coeffs.len() == b.coeffs.len()
        && a.rhs.checked_neg() == Some(b.rhs)
        && a.coeffs
            .iter()
            .all(|(v, k)| k.checked_neg().is_some_and(|n| b.coeffs.get(v) == Some(&n)))
}

fn finish(hyps: &[LinIneq], goal: &LinIneq, mults: &[(usize, u64)]) -> Option<ProofCert> {
    // Reject weak rows before allocating coefficient maps for exact replay.
    let rhs = mults.iter().try_fold(0i128, |sum, &(i, m)| {
        sum.checked_add(hyps[i].rhs.checked_mul(i128::from(m))?)
    })?;
    if rhs > goal.rhs {
        return None;
    }
    let pf = ProofCert::FarkasCG {
        mults: mults.to_vec(),
        div: 1,
    };
    pf.verify(hyps, goal).then_some(pf)
}

impl Budget {
    pub(crate) fn prove(&mut self, hyps: &[LinIneq], goal: &LinIneq) -> Option<ProofCert> {
        if self.0 >= ATTEMPTS || hyps.len() > PREMISES || !usable(goal) {
            return None;
        }
        self.0 += 1;
        let mut seen = [false; MAX_PACK];
        let mut bounds = [[None::<usize>; 2]; MAX_PACK];
        let mut definitions = Vec::new();
        for (i, h) in hyps.iter().enumerate() {
            if !usable(h) {
                continue;
            }
            if h.coeffs.len() == 1 {
                let (&v, &k) = h.coeffs.first_key_value()?;
                let slot = &mut bounds[v][usize::from(k < 0)];
                if k.unsigned_abs() == 1 && slot.is_none_or(|j| h.rhs < hyps[j].rhs) {
                    *slot = Some(i);
                }
                continue;
            }
            // Assignments and slices emit adjacent opposite rows. Prefer
            // the fresh positive unit term. Earlier variables are inputs.
            if let Some(next) = hyps.get(i + 1)
                && usable(next)
                && opposite(h, next)
                && let Some((&v, &sign)) = h
                    .coeffs
                    .iter()
                    .filter(|&(&v, &k)| !seen[v] && k.unsigned_abs() == 1)
                    .max_by_key(|&(_, &k)| k)
            {
                definitions.push((i, v, sign));
            }
            for &v in h.coeffs.keys() {
                seen[v] = true;
            }
        }

        // Subtract the correctly oriented row from the remaining goal.
        // Each pivot occurs once, and can only introduce earlier inputs.
        let mut rest = goal.coeffs.clone();
        let mut mults = Vec::new();
        for &(i, v, sign) in definitions.iter().rev() {
            let Some(&c) = rest.get(&v) else { continue };
            let index = i + usize::from(c.signum() != sign);
            let m = u64::try_from(c.unsigned_abs()).ok()?;
            mults.push((index, m));
            for (&id, &k) in &hyps[index].coeffs {
                let value = rest.entry(id).or_default();
                *value = value.checked_sub(k.checked_mul(i128::from(m))?)?;
                if *value == 0 {
                    rest.remove(&id);
                }
            }
        }

        // Try the direct bounds first. Reuse the prefix and allocation
        // for each candidate, even when a row fails halfway through.
        let prefix = mults.len();
        let direct = rest.iter().try_for_each(|(&v, &c)| {
            let index = bounds[v][usize::from(c < 0)]?;
            mults.push((index, u64::try_from(c.unsigned_abs()).ok()?));
            Some(())
        });
        if direct.is_some()
            && let Some(pf) = finish(hyps, goal, &mults)
        {
            return Some(pf);
        }

        // @ref LLP 0049.015.001#independent-bounds — a remaining term
        // need not be the pivot of an assignment. Select a row with its
        // exact coefficient, then cancel *every* other term with a bound.
        if rest.len() == 1 {
            let (&x, &c) = rest.first_key_value()?;
            'row: for (i, h) in hyps.iter().enumerate() {
                if h.coeffs.len() < 2 || h.coeffs.get(&x) != Some(&c) || !usable(h) {
                    continue;
                }
                mults.truncate(prefix);
                mults.push((i, 1));
                for (&v, &k) in &h.coeffs {
                    if v == x {
                        continue;
                    }
                    // Positive k needs a lower bound on v and vice versa.
                    let Some(index) = bounds[v][usize::from(k > 0)] else {
                        continue 'row;
                    };
                    let Ok(weight) = u64::try_from(k.unsigned_abs()) else {
                        continue 'row;
                    };
                    mults.push((index, weight));
                }
                if let Some(pf) = finish(hyps, goal, &mults) {
                    return Some(pf);
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(v: usize, x: usize, k: i128, c: i128) -> [LinIneq; 2] {
        [
            LinIneq::from_terms([(v, 1), (x, -k)], c),
            LinIneq::from_terms([(v, -1), (x, k)], -c),
        ]
    }

    #[test]
    fn signed_substitution_keeps_offsets_and_original_indices() {
        let mut h = pair(2, 1, 5, 3).to_vec();
        h.extend(pair(3, 1, 7, -2));
        h.extend(pair(0, 3, 1, 0));
        h.push(LinIneq::from_terms([(1, -1)], -3));
        let goal = LinIneq::from_terms([(2, 1), (0, -1)], -1);
        let pf = Budget::default().prove(&h, &goal).unwrap();
        assert!(pf.verify(&h, &goal));
        h[6].rhs += 1;
        assert!(!pf.verify(&h, &goal));
        assert!(Budget::default().prove(&h, &goal).is_none());
        h[6].rhs -= 1;
        h[1].rhs += 1;
        assert!(Budget::default().prove(&h, &goal).is_none());
    }

    #[test]
    fn bounds_survive_numbering_order_and_reversed_definitions() {
        // len = end - start with end >= 512 and start <= 510.
        for end in 0..3 {
            for start in 0..3 {
                if start == end {
                    continue;
                }
                let len = 3 - end - start;
                let mut equality = [
                    LinIneq::from_terms([(len, 1), (start, 1), (end, -1)], 0),
                    LinIneq::from_terms([(len, -1), (start, -1), (end, 1)], 0),
                ];
                for _ in 0..2 {
                    let mut rows = equality.to_vec();
                    rows.push(LinIneq::from_terms([(end, -1)], -512));
                    rows.push(LinIneq::from_terms([(start, 1)], 510));
                    let goal = LinIneq::from_terms([(len, -1)], -2);
                    let proof = Budget::default()
                        .prove(&rows, &goal)
                        .unwrap_or_else(|| panic!("unproved {rows:?}"));
                    assert!(proof.verify(&rows, &goal));
                    rows[3].rhs = 511;
                    assert!(!proof.verify(&rows, &goal));
                    assert!(Budget::default().prove(&rows, &goal).is_none());
                    equality.reverse();
                }
            }
        }
    }

    #[test]
    fn one_sided_fact_uses_both_signs_and_checks_every_term() {
        let goal = LinIneq::from_terms([(0, 1)], 18);
        // x + 2*a - 3*b + c <= 12, a >= 4, b <= 5, c >= 1.
        let mut h = vec![
            LinIneq::from_terms([(0, 1), (1, 2), (2, -3), (3, 1)], 12),
            LinIneq::from_terms([(1, -1)], -4),
            LinIneq::from_terms([(2, 1)], 5),
            LinIneq::from_terms([(3, -1)], -1),
        ];
        let pf = Budget::default().prove(&h, &goal).unwrap();
        assert!(pf.verify(&h, &goal));
        for i in 0..h.len() {
            let mut weak = h.clone();
            weak[i].rhs += 1;
            assert!(!pf.verify(&weak, &goal));
            assert!(Budget::default().prove(&weak, &goal).is_none());
            weak.remove(i);
            assert!(Budget::default().prove(&weak, &goal).is_none());
        }
        h[3] = LinIneq::from_terms([(3, 1)], 1);
        h[0].coeffs.insert(3, i128::MIN);
        assert!(Budget::default().prove(&h, &goal).is_none());
        h[3] = LinIneq::from_terms([(3, -1)], -1);
        h[0].coeffs.insert(3, 1);
        h[2].rhs = i128::MAX;
        assert!(Budget::default().prove(&h, &goal).is_none());
        h[2].rhs = 5;
        h[0].cancelled = Box::new([4]);
        assert!(Budget::default().prove(&h, &goal).is_none());
    }

    #[test]
    fn skip_incomplete_overflowing_and_weak_rows_then_try_the_last_variable() {
        let last = MAX_PACK - 1;
        let goal = LinIneq::from_terms([(0, 1)], 1);
        let mut rows = vec![
            LinIneq::from_terms([(0, 1)], 2),
            LinIneq::from_terms([(0, 1), (1, -1), (2, 1)], 0),
            LinIneq::from_terms([(0, 1), (1, -1)], i128::MAX),
            LinIneq::from_terms([(0, 1), (1, -1)], 1),
            LinIneq::from_terms([(1, 1)], 1),
            LinIneq::from_terms([(0, 1), (MAX_PACK, -1)], 0),
            LinIneq::from_terms([(MAX_PACK, 1)], 1),
        ];
        assert!(Budget::default().prove(&rows, &goal).is_none());
        rows.push(LinIneq::from_terms([(0, 1), (last, -1)], 0));
        rows.push(LinIneq::from_terms([(last, 1)], 1));
        let proof = Budget::default().prove(&rows, &goal).unwrap();
        assert!(proof.verify(&rows, &goal));
        rows[0].rhs = 1;
        assert_eq!(
            Budget::default().prove(&rows, &goal),
            Some(ProofCert::FarkasCG {
                mults: vec![(0, 1)],
                div: 1
            })
        );
    }

    #[test]
    fn refusal_on_overflow_cancelled_input_and_exhaustion() {
        let h = pair(2, 1, 3, 0);
        let goal = LinIneq::from_terms([(2, 1), (1, -3)], 0);
        let mut b = Budget::default();
        for _ in 0..ATTEMPTS {
            assert!(b.prove(&h, &goal).is_some());
        }
        assert!(b.prove(&h, &goal).is_none());
        let mut many = h.to_vec();
        many.resize(PREMISES + 1, h[1].clone());
        assert!(Budget::default().prove(&many, &goal).is_none());
        let cancelled = LinIneq::from_terms([(1, 1), (1, -1)], 0);
        assert!(Budget::default().prove(&h, &cancelled).is_none());
        let huge = pair(2, 1, i128::MAX, 0);
        let twice = LinIneq::from_terms([(2, 2)], 0);
        assert!(Budget::default().prove(&huge, &twice).is_none());
        let min = LinIneq::from_terms([(1, i128::MIN)], 0);
        assert!(!opposite(&min, &twice));
        assert!(Budget::default().prove(&h, &min).is_none());
    }
}
