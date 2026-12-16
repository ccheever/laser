//! Sliced Linear Fact Store + Goal-Directed Farkas Certificate Prover (`LLP 0011.000 §5`).
//!
//! Adapted directly from `ibex-ts`'s proven `verify_farkas.rs`: proves multi-variable linear
//! bounds (`off + len <= buf.len`, `pos + 4 <= filled`) that neither intervals nor octagons
//! alone express, while producing a self-checking positive-integer **Farkas certificate**
//! (`sum(mult * hyp.coeffs) == goal.coeffs` and `sum(mult * hyp.rhs) <= goal.rhs`) ready for
//! Phase-4 Lean 4 reflection checking (`LLP 0013.003`).
//!
//! @ref LLP 0011.000#5-verification-engine-spec-verify_t0-verify_t1-verify_t2--anti-reward-hacking — Farkas prover

use std::cell::LazyCell;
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

const PAIR_LIMIT: usize = 128;

// @ref LLP 0043.031.000#necessary-condition — equal coefficient maps have
// equal weighted sums modulo 2^64. A collision only costs an exact comparison.
// Disable screening when even one three-term sum could overflow in debug.
fn signature(h: &LinIneq) -> Option<u64> {
    const LIMIT: i128 = i128::MAX / 3;
    let mut sum = 0u64;
    for (&var, &coeff) in &h.coeffs {
        if !(-LIMIT..=LIMIT).contains(&coeff) {
            return None;
        }
        let x = (var as u64).wrapping_add(1);
        sum = sum.wrapping_add(x.wrapping_mul(x).wrapping_mul(coeff as u64));
    }
    Some(sum)
}

/// Goal-directed small-multiplier Farkas prover over linear hypotheses
/// (unit, pair and triple combinations).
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
    rel.truncate(PAIR_LIMIT);
    if rel.is_empty() {
        return None;
    }
    let mut keys = [0; PAIR_LIMIT];
    let target = signature(goal).and_then(|target| {
        for (key, &i) in keys.iter_mut().zip(&rel) {
            *key = signature(&hyps[i])?;
        }
        Some(target)
    });
    // On fallback, make every comparison collide, including earlier rows.
    let target = target.unwrap_or_else(|| {
        keys.fill(0);
        0
    });
    for a in 0..rel.len() {
        let i = rel[a];
        let need = target.wrapping_sub(keys[a]);
        for b in a..rel.len() {
            if keys[b] != need {
                continue;
            }
            let j = rel[b];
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
            // @ref LLP 0043.031.001#when-a-prefix-is-needed — a bound search
            // always sees the pair first. Otherwise only a surviving triple
            // needs it. On fallback, every triple survives screening.
            let ij = LazyCell::new(|| add_ineq(&hyps[i], &hyps[j]));
            if bound_searches > 0 && i != j && goal.coeffs.len() == 2 {
                if let Some(cert) = close_with_bound(hyps, goal, &ij, &mut bound_searches, i, j) {
                    return Some(cert);
                }
            }
            let need = target.wrapping_sub(keys[a]).wrapping_sub(keys[b]);
            for c in b..rel3.len() {
                if keys[c] != need {
                    continue;
                }
                let k = rel3[c];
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
    fn witness(hyps: &[LinIneq], goal: LinIneq) -> Option<Vec<(usize, u64)>> {
        prove_farkas(hyps, &goal).map(|cert| {
            assert_eq!(cert.hyps, hyps);
            assert_eq!(cert.goal, goal);
            assert!(verify_farkas_cert(&cert));
            cert.multipliers
        })
    }

    fn x(c: i128, rhs: i128) -> LinIneq {
        LinIneq::from_terms([(0, c)], rhs)
    }

    #[test]
    fn a_collision_never_approves_a_sum() {
        let impostor = LinIneq::from_terms([(0, -3), (1, 1)], 0);
        let actual = LinIneq::from_terms([(0, 1), (2, 1), (2, -1)], 0);
        assert_eq!(signature(&impostor), signature(&actual));
        assert_eq!(witness(&[impostor.clone()], x(2, 0)), None);
        assert_eq!(witness(&[impostor, actual], x(2, 0)), Some(vec![(1, 2)]));
    }

    #[test]
    fn triple_collisions_continue_with_the_same_prefix() {
        let other = LinIneq::from_terms([(1, 1)], 0);
        assert_eq!(witness(&[other], x(3, 0)), None);
        let impostor = LinIneq::from_terms([(0, -3), (1, 1)], 0);
        // In the first prefix x + x, both the impostor and the last x
        // pass screening. Only the last x has a strong enough RHS.
        let rows = [x(1, 1), impostor, x(1, -2)];
        assert_eq!(witness(&rows, x(3, 0)), Some(vec![(0, 2), (2, 1)]));
    }

    #[test]
    fn exact_replay_and_negative_last_terms_still_matter() {
        // Saturation makes 2 * MAX look good, but replay rejects it.
        let rows = [x(1, i128::MAX), x(1, -1), x(1, -2)];
        assert_eq!(witness(&rows, x(2, i128::MAX)), Some(vec![(0, 1), (1, 1)]));
        let rows = [x(1, 5), LinIneq::from_terms([(1, 1)], -10)];
        let goal = LinIneq::from_terms([(0, 2), (1, 1)], 0);
        assert_eq!(witness(&rows, goal), Some(vec![(0, 2), (1, 1)]));
    }

    #[test]
    fn extreme_coefficients_turn_off_screening_for_the_entire_query() {
        let limit = i128::MAX / 3;
        for c in [i128::MIN, -limit - 1, limit + 1, i128::MAX] {
            assert_eq!(signature(&x(c, 0)), None);
            // The first key must also fall back when the second is too large.
            assert_eq!(witness(&[x(1, 0), x(c, 0)], x(2, 0)), Some(vec![(0, 2)]));
        }
        // At the boundary the triple stays screened. The positive row
        // alone misses the RHS and its double needs a negative final term.
        assert!(signature(&x(-limit, 0)).is_some());
        let rows = [x(limit, 1), x(-limit, -2)];
        assert_eq!(witness(&rows, x(limit, 0)), Some(vec![(0, 2), (1, 1)]));
        // Exercise both reasons for fallback with nonzero variable weight.
        assert_eq!(witness(&[x(-limit, 0)], x(-3 * limit, 0)), Some(vec![(0, 3)]));
        let rows = [x(1, 0), x(limit + 1, 0)];
        assert_eq!(witness(&rows, x(3, 0)), Some(vec![(0, 3)]));
        let last = |c| LinIneq::from_terms([(usize::MAX, c)], 0);
        assert_eq!(witness(&[last(-1)], last(-3)), Some(vec![(0, 3)]));
        assert_eq!(witness(&[last(-limit)], last(-3 * limit)), Some(vec![(0, 3)]));
    }

    #[test]
    fn repeated_indices_keep_both_relevance_cutoffs() {
        for (limit, n) in [(128, 2), (64, 3)] {
            let mut rows = vec![x(8, 0); limit - 1];
            rows.push(x(1, 0));
            assert_eq!(witness(&rows, x(n, 0)), Some(vec![(limit - 1, n as u64)]));
            rows.insert(0, x(8, 0));
            assert_eq!(witness(&rows, x(n, 0)), None);
        }
    }

    #[test]
    fn missing_unary_facts_consume_the_original_attempts() {
        for (n, k, found) in [(16, 255, true), (17, 255, false), (16, 256, false)] {
            let mut rows = vec![x(1, 0)];
            // Each x + (y + z) needs a different bound. Only the last exists.
            for j in 1..=n {
                rows.push(LinIneq::from_terms([(1, 1), (j + 1, 1)], 0));
            }
            rows.resize(k, LinIneq::from_terms([(100, 1)], 0));
            rows.push(LinIneq::from_terms([(n + 1, -1)], 0));
            let goal = LinIneq::from_terms([(0, 1), (1, 1)], 0);
            let expected = found.then_some(vec![(0, 1), (n, 1), (k, 1)]);
            assert_eq!(witness(&rows, goal), expected);
        }
    }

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
