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
}

impl LinIneq {
    pub fn from_terms(terms: impl IntoIterator<Item = (usize, i128)>, rhs: i128) -> Self {
        let mut coeffs = BTreeMap::new();
        for (v, c) in terms {
            if c == 0 {
                continue;
            }
            let e = coeffs.entry(v).or_insert(0);
            *e += c;
            if *e == 0 {
                coeffs.remove(&v);
            }
        }
        Self { coeffs, rhs }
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
    let rel3 = &rel[..rel.len().min(64)];
    for a in 0..rel3.len() {
        let i = rel3[a];
        for b in a..rel3.len() {
            let j = rel3[b];
            let ij = add_ineq(&hyps[i], &hyps[j]);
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
    }
}
