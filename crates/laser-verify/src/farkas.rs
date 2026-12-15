//! Sliced Linear Fact Store + Goal-Directed Farkas Certificate Prover (`LLP 0011.000 §5`).
//!
//! Adapted directly from `ibex-ts`'s proven `verify_farkas.rs`: proves multi-variable linear
//! bounds (`off + len <= buf.len`, `pos + 4 <= filled`) that neither intervals nor octagons
//! alone express, while producing a self-checking positive-integer **Farkas certificate**
//! (`sum(mult * hyp.coeffs) == goal.coeffs` and `sum(mult * hyp.rhs) <= goal.rhs`) ready for
//! Phase-4 Lean 4 reflection checking (`LLP 0013.003`).
//!
//! @ref LLP 0011.000#5-verification-engine-spec-verify_t0-verify_t1-verify_t2--anti-reward-hacking — Farkas prover

use std::collections::BTreeMap;

/// Linear inequality `sum(c_i * x_i) <= rhs` (zero coefficients always omitted).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LinIneq {
    pub coeffs: BTreeMap<usize, i128>,
    pub rhs: i128,
    // @ref LLP 0041#counted-loop-expressions — Lean drops a hypothesis
    // on any occurrence of the assigned variable, even when its terms
    // sum to zero. Keep these out of the solver's coefficient map.
    pub(crate) cancelled: Box<[usize]>,
}

impl LinIneq {
    pub fn from_terms(terms: impl IntoIterator<Item = (usize, i128)>, rhs: i128) -> Self {
        let mut coeffs = BTreeMap::new();
        let mut cancelled = Vec::new();
        for (v, c) in terms {
            if c == 0 {
                continue;
            }
            let e = coeffs.entry(v).or_insert(0);
            *e += c;
            if *e == 0 {
                coeffs.remove(&v);
                cancelled.push(v);
            }
        }
        if !cancelled.is_empty() {
            cancelled.sort_unstable();
            cancelled.dedup();
            cancelled.retain(|v| !coeffs.contains_key(v));
        }
        Self { coeffs, rhs, cancelled: cancelled.into_boxed_slice() }
    }
}

/// Replayable positive-integer Farkas proof certificate.
#[derive(Clone, Debug)]
pub struct FarkasCert {
    pub hyps: Vec<LinIneq>,
    pub goal: LinIneq,
    pub multipliers: Vec<(usize, u64)>,
}

/// Independent certificate checker (the exact algorithm replicated in Lean 4 for Phase 4).
pub fn verify_farkas_cert(cert: &FarkasCert) -> bool {
    let mut acc: BTreeMap<usize, i128> = BTreeMap::new();
    let mut rhs_sum: i128 = 0;
    for &(idx, mult) in &cert.multipliers {
        if mult == 0 || idx >= cert.hyps.len() {
            return false;
        }
        let m = mult as i128;
        let h = &cert.hyps[idx];
        for (&v, &c) in &h.coeffs {
            let e = acc.entry(v).or_insert(0);
            let prod = match m.checked_mul(c) {
                Some(v) => v,
                None => return false,
            };
            *e = match e.checked_add(prod) {
                Some(v) => v,
                None => return false,
            };
            if *e == 0 {
                acc.remove(&v);
            }
        }
        let rhs_prod = match m.checked_mul(h.rhs) {
            Some(v) => v,
            None => return false,
        };
        rhs_sum = match rhs_sum.checked_add(rhs_prod) {
            Some(v) => v,
            None => return false,
        };
    }
    acc == cert.goal.coeffs && rhs_sum <= cert.goal.rhs
}

/// Goal-directed small-multiplier Farkas prover over linear hypotheses (unit + 2-step + 3-step
/// Fourier-Motzkin combination, fast `< 10 µs` per query).
pub fn prove_farkas(hyps: &[LinIneq], goal: &LinIneq) -> Option<FarkasCert> {
    // 1. Direct single-hypothesis match (`1 * h <= goal`).
    for (i, h) in hyps.iter().enumerate() {
        if h.coeffs == goal.coeffs && h.rhs <= goal.rhs {
            let cert = FarkasCert {
                hyps: hyps.to_vec(),
                goal: goal.clone(),
                multipliers: vec![(i, 1)],
            };
            if verify_farkas_cert(&cert) {
                return Some(cert);
            }
        }
    }
    // 2. Focused pairwise & 3-hypothesis combinations (`h_i + h_j (+ h_k) <= goal`) over
    //    hypotheses sharing at least one variable with `goal` (including extra multi-var facts!).
    let mut rel: Vec<usize> = Vec::new();
    // Prioritize multi-var (>2) hypotheses first (from `extra_lin_invs`), then remaining relevant hyps!
    for (idx, h) in hyps.iter().enumerate() {
        if h.coeffs.len() > 2 && h.coeffs.keys().any(|v| goal.coeffs.contains_key(v)) {
            rel.push(idx);
        }
    }
    for (idx, h) in hyps.iter().enumerate() {
        if h.coeffs.len() <= 2 && h.coeffs.keys().any(|v| goal.coeffs.contains_key(v)) {
            rel.push(idx);
        }
    }
    rel.truncate(128);
    for a in 0..rel.len() {
        let i = rel[a];
        for &j in &rel[a..] {
            let sum = add_ineq(&hyps[i], &hyps[j]);
            if sum.coeffs == goal.coeffs && sum.rhs <= goal.rhs {
                let mults = if i == j { vec![(i, 2)] } else { vec![(i, 1), (j, 1)] };
                let cert = FarkasCert {
                    hyps: hyps.to_vec(),
                    goal: goal.clone(),
                    multipliers: mults,
                };
                if verify_farkas_cert(&cert) {
                    return Some(cert);
                }
            }
        }
    }
    let mut bound_searches = 16;
    let rel3 = &rel[..rel.len().min(64)];
    for a in 0..rel3.len() {
        let i = rel3[a];
        for b in a..rel3.len() {
            let j = rel3[b];
            let ij = add_ineq(&hyps[i], &hyps[j]);
            if bound_searches > 0 && i != j && goal.coeffs.len() == 2 {
                if let Some(cert) = close_with_bound(hyps, goal, &ij, &mut bound_searches, i, j) {
                    return Some(cert);
                }
            }
            for &k in &rel3[b..] {
                let ijk = add_ineq(&ij, &hyps[k]);
                if ijk.coeffs == goal.coeffs && ijk.rhs <= goal.rhs {
                    let mut counts: BTreeMap<usize, u64> = BTreeMap::new();
                    *counts.entry(i).or_insert(0) += 1;
                    *counts.entry(j).or_insert(0) += 1;
                    *counts.entry(k).or_insert(0) += 1;
                    let cert = FarkasCert {
                        hyps: hyps.to_vec(),
                        goal: goal.clone(),
                        multipliers: counts.into_iter().collect(),
                    };
                    if verify_farkas_cert(&cert) {
                        return Some(cert);
                    }
                }
            }
        }
    }
    None
}

fn add_ineq(a: &LinIneq, b: &LinIneq) -> LinIneq {
    let mut coeffs = a.coeffs.clone();
    for (&v, &c) in &b.coeffs {
        let e = coeffs.entry(v).or_insert(0);
        *e += c;
        if *e == 0 {
            coeffs.remove(&v);
        }
    }
    LinIneq {
        coeffs,
        rhs: a.rhs.saturating_add(b.rhs),
        // An internal solver candidate is never a replay hypothesis.
        cancelled: Box::default(),
    }
}

// @ref LLP 0035.003#bounded-search — a pair can leave one variable
// outside the goal. Its unary bound cannot be in the one-hop slice.
// Reuse only original hypotheses, and replay every proposed certificate.
fn close_with_bound(
    hyps: &[LinIneq],
    goal: &LinIneq,
    pair: &LinIneq,
    remaining: &mut usize,
    i: usize,
    j: usize,
) -> Option<FarkasCert> {
    if pair.coeffs.len() != goal.coeffs.len() + 1
        || !goal
            .coeffs
            .iter()
            .all(|(v, c)| pair.coeffs.get(v) == Some(c))
    {
        return None;
    }
    *remaining -= 1;
    let (&v, &c) = pair
        .coeffs
        .iter()
        .find(|(v, _)| !goal.coeffs.contains_key(v))?;
    let needed = c.checked_neg()?;
    let (k, bound) = hyps
        .iter()
        .take(256)
        .enumerate()
        .filter(|(_, h)| h.coeffs.len() == 1 && h.coeffs.get(&v) == Some(&needed))
        .min_by_key(|(_, h)| h.rhs)?;
    if pair.rhs.checked_add(bound.rhs)? > goal.rhs {
        return None;
    }
    let cert = FarkasCert {
        hyps: hyps.to_vec(),
        goal: goal.clone(),
        multipliers: vec![(i, 1), (j, 1), (k, 1)],
    };
    verify_farkas_cert(&cert).then_some(cert)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn close_a_two_variable_goal_with_a_nonlocal_bound() {
        // a + remaining <= limit, n < remaining, limit <= max.
        let max = i128::from(u64::MAX);
        let goal = LinIneq::from_terms([(0, 1), (1, 1)], max);
        let balance = LinIneq::from_terms([(0, 1), (2, 1), (3, -1)], 0);
        let fits = LinIneq::from_terms([(1, 1), (2, -1)], -1);
        let cap = |c, rhs| LinIneq::from_terms([(3, c)], rhs);
        for (a, b) in [(balance.clone(), fits.clone()), (fits, balance)] {
            let inputs = [a, b, cap(1, max + 2), cap(-1, 0), cap(1, max)];
            for n in 2..=4 {
                assert!(prove_farkas(&inputs[..n], &goal).is_none());
            }
            let cert = prove_farkas(&inputs, &goal).unwrap();
            assert!(verify_farkas_cert(&cert));
            assert!(cert.multipliers.contains(&(4, 1)));
            let mut bad = cert;
            bad.hyps[4].rhs = max + 2;
            assert!(!verify_farkas_cert(&bad));
        }
    }
}
