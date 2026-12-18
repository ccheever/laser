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

fn finish(hyps: &[LinIneq], goal: &LinIneq, mults: Vec<(usize, u64)>) -> Option<ProofCert> {
    let pf = ProofCert::FarkasCG { mults, div: 1 };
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

        // The expression may itself be bounded by a named value, e.g.
        // 3*n = words and words <= MAX. Try that pair even when the
        // output variable did not occur in the goal.
        if rest.len() == 1 {
            let (&x, &c) = rest.first_key_value()?;
            for &(i, v, _) in &definitions {
                if hyps[i].coeffs.len() != 2 {
                    continue;
                }
                for j in [i, i + 1] {
                    if hyps[j].coeffs.get(&x) == Some(&c)
                        && v != x
                        && let Some(bound) = bounds[v][usize::from(hyps[j].coeffs[&v] > 0)]
                    {
                        let mut pair = mults.clone();
                        pair.extend([(j, 1), (bound, 1)]);
                        if let Some(pf) = finish(hyps, goal, pair) {
                            return Some(pf);
                        }
                    }
                }
            }
        }
        for (v, c) in rest {
            let index = bounds[v][usize::from(c < 0)]?;
            mults.push((index, u64::try_from(c.unsigned_abs()).ok()?));
        }
        finish(hyps, goal, mults)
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
