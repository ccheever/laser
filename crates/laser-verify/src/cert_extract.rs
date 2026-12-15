//! Compositional `ProofCert` (`FarkasCG`, `Have` chained CG cuts, `Contradiction`, `trivial`)
//! + Shortest-Path / Bellman-Ford Constraint-Graph Certificate Extractor (`LLP 0018.000 §1.3`).
//!
//! Synthesizes replayable positive-integer Farkas + Chvátal-Gomory certificates directly from an
//! unclosed cutpoint hypothesis list `hyps: &[LinIneq]` without trusting `ClosedOctagon`!
//!
//! Covers:
//! 1. Direct / trivial inequalities (`0 <= c`, `h_i <= goal`).
//! 2. Arbitrary-length difference/sum chains via shortest-path BFS/Bellman-Ford on the `2N`-node
//!    potential graph (`v+ = 2v`, `v- = 2v+1`), emitting exact `FarkasCG` multipliers!
//! 3. Chvátal-Gomory integer tightening (`2x <= 2k+1 => x <= k`, `div = 2`) and chained
//!    strengthening (`Have(x <= a) + Have(-y <= b) => x - y <= a + b`)!
//! 4. Dead/contradictory contexts (`0 <= -1` negative cycle -> `ProofCert::Contradiction`)!
//!
//! @ref LLP 0018.000#13-step-42--narrow-mechanized-lean-4-vertical-slice--provenance-producer-leanlasercheck — provenance extractor

use std::collections::BTreeMap;

use crate::farkas::LinIneq;

/// Compositional proof certificate matching `LaserCheck.ProofCert` 1-to-1!
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProofCert {
    FarkasCG {
        mults: Vec<(usize, u64)>,
        div: u64,
    },
    HaveCut {
        lemma: LinIneq,
        pf: Box<ProofCert>,
        rest: Box<ProofCert>,
    },
    Contradiction(Box<ProofCert>),
    Trivial,
}

impl ProofCert {
    /// Independent Rust verifier mirroring `LaserCheck.checkCert` identically (used as a
    /// fast self-check before emitting `.lsrw` to `laser-lean-check`).
    pub fn verify(&self, hyps: &[LinIneq], goal: &LinIneq) -> bool {
        match self {
            Self::Trivial => goal.coeffs.values().all(|&c| c == 0) && goal.rhs >= 0,
            Self::Contradiction(pf) => {
                let bot = LinIneq::from_terms([], -1);
                pf.verify(hyps, &bot)
            }
            Self::HaveCut { lemma, pf, rest } => {
                if !pf.verify(hyps, lemma) {
                    return false;
                }
                let mut ext = hyps.to_vec();
                ext.push(lemma.clone());
                rest.verify(&ext, goal)
            }
            Self::FarkasCG { mults, div } => {
                if *div == 0 {
                    return false;
                }
                let d = *div as i128;
                let mut acc: BTreeMap<usize, i128> = BTreeMap::new();
                let mut rhs_sum: i128 = 0;
                for &(idx, mult) in mults {
                    if mult == 0 || idx >= hyps.len() {
                        return false;
                    }
                    let m = mult as i128;
                    let h = &hyps[idx];
                    for (&v, &c) in &h.coeffs {
                        let prod = match m.checked_mul(c) {
                            Some(x) => x,
                            None => return false,
                        };
                        let e = acc.entry(v).or_insert(0);
                        *e = match e.checked_add(prod) {
                            Some(x) => x,
                            None => return false,
                        };
                        if *e == 0 {
                            acc.remove(&v);
                        }
                    }
                    let rprod = match m.checked_mul(h.rhs) {
                        Some(x) => x,
                        None => return false,
                    };
                    rhs_sum = match rhs_sum.checked_add(rprod) {
                        Some(x) => x,
                        None => return false,
                    };
                }
                let mut expected: BTreeMap<usize, i128> = BTreeMap::new();
                for (&v, &c) in &goal.coeffs {
                    if c != 0 {
                        let sc = match d.checked_mul(c) {
                            Some(x) => x,
                            None => return false,
                        };
                        expected.insert(v, sc);
                    }
                }
                acc == expected && rhs_sum.div_euclid(d) <= goal.rhs
            }
        }
    }
}

/// Directed edge in the `2N`-node Octagon potential graph (`u -> v` of weight `w` encodes
/// `pot(v) - pot(u) <= w`, backed by hypothesis index `hyp_idx` with multiplicity `scale`!).
#[derive(Clone, Debug)]
struct OctEdge {
    from: usize,
    to: usize,
    weight: i128,
    hyp_idx: usize,
}

/// Convert any 1- or 2-variable octagonal inequality `h` into directed edges in the `2N`-node graph
/// (`2*x` = `+x`, `2*x + 1` = `-x`, where edge `u -> v` of weight `w` means `v - u <= w`).
fn ineq_to_oct_edges(h: &LinIneq, hyp_idx: usize, out: &mut Vec<OctEdge>) {
    let nz: Vec<(usize, i128)> = h
        .coeffs
        .iter()
        .filter(|&(_, &c)| c != 0)
        .map(|(&v, &c)| (v, c))
        .collect();
    match nz.as_slice() {
        // `x <= c`  <=>  `(+x) - (-x) <= 2c`
        [(x, 1)] => {
            if let Some(w) = h.rhs.checked_mul(2) {
                out.push(OctEdge {
                    from: 2 * x + 1,
                    to: 2 * x,
                    weight: w,
                    hyp_idx,
                });
            }
        }
        // `-x <= c` <=> `(-x) - (+x) <= 2c`
        [(x, -1)] => {
            if let Some(w) = h.rhs.checked_mul(2) {
                out.push(OctEdge {
                    from: 2 * x,
                    to: 2 * x + 1,
                    weight: w,
                    hyp_idx,
                });
            }
        }
        // `2x <= c` <=> `(+x) - (-x) <= c`
        [(x, 2)] => {
            out.push(OctEdge {
                from: 2 * x + 1,
                to: 2 * x,
                weight: h.rhs,
                hyp_idx,
            });
        }
        // `-2x <= c` <=> `(-x) - (+x) <= c`
        [(x, -2)] => {
            out.push(OctEdge {
                from: 2 * x,
                to: 2 * x + 1,
                weight: h.rhs,
                hyp_idx,
            });
        }
        // `sx*x + sy*y <= c` (`sx, sy ∈ {-1, +1}`): emits BOTH coherent bar-dual edges!
        [(x, sx), (y, sy)] if sx.abs() == 1 && sy.abs() == 1 => {
            // `sx*x + sy*y <= c` <=> `(sy*y) - (-sx*x) <= c` AND `(sx*x) - (-sy*y) <= c`!
            let from1 = if *sx == 1 { 2 * x + 1 } else { 2 * x };
            let to1 = if *sy == 1 { 2 * y } else { 2 * y + 1 };
            out.push(OctEdge {
                from: from1,
                to: to1,
                weight: h.rhs,
                hyp_idx,
            });
            let from2 = if *sy == 1 { 2 * y + 1 } else { 2 * y };
            let to2 = if *sx == 1 { 2 * x } else { 2 * x + 1 };
            out.push(OctEdge {
                from: from2,
                to: to2,
                weight: h.rhs,
                hyp_idx,
            });
        }
        _ => {}
    }
}

/// Run Bellman-Ford from `src` to collect shortest-path edges (`node -> (dist, Option<OctEdge>)`),
/// AND detect any negative cycle reachable from `src` (yielding an exact contradiction certificate!).
fn bellman_ford_path(
    n_nodes: usize,
    edges: &[OctEdge],
    src: usize,
    dst: usize,
) -> Result<Option<(i128, Vec<usize>)>, Vec<usize>> {
    const BIG: i128 = 1i128 << 95;
    let mut dist = vec![BIG; n_nodes];
    let mut parent: Vec<Option<(usize, usize)>> = vec![None; n_nodes];
    dist[src] = 0;

    let mut changed = true;
    for _ in 0..n_nodes.saturating_sub(1) {
        changed = false;
        for e in edges {
            if dist[e.from] < BIG / 2 {
                let cand = dist[e.from] + e.weight;
                if cand < dist[e.to] {
                    dist[e.to] = cand;
                    parent[e.to] = Some((e.from, e.hyp_idx));
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    // Check for negative cycle reachable from `src` ONLY if the final pass changed distances
    // (or zero passes executed, e.g. `n_nodes == 1` with a negative self-loop — LLP 0025.000 Step 10.0).
    if changed {
        for e in edges {
            if dist[e.from] < BIG / 2 && dist[e.from] + e.weight < dist[e.to] {
                if e.from == e.to {
                    return Err(vec![e.hyp_idx]);
                }
                // Walk back `n_nodes` times to enter the cycle cleanly, then trace the cycle edges!
                let mut cur = e.from;
                for _ in 0..n_nodes {
                    if let Some((p, _)) = parent[cur] {
                        cur = p;
                    }
                }
                let start = cur;
                let mut cyc = Vec::new();
                for _ in 0..=n_nodes {
                    if let Some((p, hi)) = parent[cur] {
                        cyc.push(hi);
                        cur = p;
                        if cur == start {
                            return Err(cyc);
                        }
                    } else {
                        break;
                    }
                }
            }
        }
    }
    if dist[dst] >= BIG / 2 {
        return Ok(None);
    }
    // Reconstruct path from `src` to `dst`!
    let mut path_hyps = Vec::new();
    let mut cur = dst;
    for _ in 0..=n_nodes {
        if cur == src {
            return Ok(Some((dist[dst], path_hyps)));
        }
        let Some((p, hi)) = parent[cur] else {
            return Ok(None);
        };
        path_hyps.push(hi);
        cur = p;
    }
    Ok(None)
}

fn tally_mults(hyp_indices: &[usize], hyps: &[LinIneq]) -> Vec<(usize, u64)> {
    let mut counts: BTreeMap<usize, u64> = BTreeMap::new();
    for &idx in hyp_indices {
        // Unary `x <= c` / `-x <= c` was scaled by 2 in `ineq_to_oct_edges`, so each use
        // contributes multiplicity 2 to the `2x` edge!
        let nz_count = hyps[idx].coeffs.values().filter(|&&c| c != 0).count();
        let weight = if nz_count == 1 && hyps[idx].coeffs.values().all(|&c| c.abs() == 1) {
            2u64
        } else {
            1u64
        };
        *counts.entry(idx).or_insert(0) += weight;
    }
    counts.into_iter().collect()
}

/// Synthesize a machine-checked `ProofCert` proving `goal` from unclosed `hyps`!
/// Handles:
/// - Trivial `0 <= c` (`c >= 0`),
/// - Direct 1-step & pairwise combinations,
/// - Arbitrary-length shortest-path Octagon chains + Chvátal-Gomory div-2 tightening (`2x <= 2k+1 => x <= k`),
/// - Chained strengthening (`HaveCut(x <= a)` + `HaveCut(-y <= b)` -> `x - y <= a + b`),
/// - Contradictory/dead contexts (`0 <= -1` -> `ProofCert::Contradiction`)!
pub fn extract_proof_cert(hyps: &[LinIneq], goal: &LinIneq) -> Option<ProofCert> {
    Prover::new(hyps).prove(goal)
}

// @ref LLP 0028.000#summary — Step 13.0 shared-graph `Prover` borrowing one incoming cutpoint's
// hypothesis slice so the 2N-node Octagon graph and failed negative-cycle contradiction sweep are
// built/run at most once per edge rather than per candidate invariant (exact proof identity!).
pub(crate) struct Prover<'a> {
    hyps: &'a [LinIneq],
    graph: Option<OctGraph>,
}

impl<'a> Prover<'a> {
    pub(crate) fn new(hyps: &'a [LinIneq]) -> Self {
        Self { hyps, graph: None }
    }

    pub(crate) fn prove(&mut self, goal: &LinIneq) -> Option<ProofCert> {
        prove_with_graph(self.hyps, goal, &mut self.graph)
    }
}

struct OctGraph {
    vars: usize,
    edges: Vec<OctEdge>,
    checked_vars: Option<usize>,
    has_triples: bool,
}

fn prove_with_graph(
    hyps: &[LinIneq],
    goal: &LinIneq,
    graph: &mut Option<OctGraph>,
) -> Option<ProofCert> {
    // 0. Trivial `0 <= c` (`c >= 0`)! Emit `(fcg () 1)` instead of `triv` so Lean `checkFarkasCG`
    //    accepts un-cancelled zero-sum pairs like `[(0, 1), (0, -1)]` (`bytes.len - 16 + 16 <= bytes.len`)!
    if goal.coeffs.values().all(|&c| c == 0) && goal.rhs >= 0 {
        return Some(ProofCert::FarkasCG {
            mults: vec![],
            div: 1,
        });
    }
    // 0b. Explicit contradiction hypothesis `0 <= -k` (`k > 0`)!
    for (i, h) in hyps.iter().enumerate() {
        if h.coeffs.values().all(|&c| c == 0) && h.rhs < 0 {
            let pf = ProofCert::FarkasCG {
                mults: vec![(i, 1)],
                div: 1,
            };
            let cert = ProofCert::Contradiction(Box::new(pf));
            if cert.verify(hyps, goal) {
                return Some(cert);
            }
        }
    }
    // 1. Direct single-hypothesis match (including CG division `k * goal`)!
    for (i, h) in hyps.iter().enumerate() {
        if h.coeffs == goal.coeffs && h.rhs <= goal.rhs {
            let cert = ProofCert::FarkasCG {
                mults: vec![(i, 1)],
                div: 1,
            };
            if cert.verify(hyps, goal) {
                return Some(cert);
            }
        }
        // Check integer division `h = d * goal` (`d = 2` covers `2x <= 2k+1 => x <= k`)!
        if h.coeffs.len() == goal.coeffs.len() && !goal.coeffs.is_empty() {
            if let Some((&v0, &g0)) = goal.coeffs.iter().next() {
                if let Some(&h0) = h.coeffs.get(&v0) {
                    if g0 != 0 && h0 % g0 == 0 {
                        let d = h0 / g0;
                        if d > 1 {
                            let cert = ProofCert::FarkasCG {
                                mults: vec![(i, 1)],
                                div: d as u64,
                            };
                            if cert.verify(hyps, goal) {
                                return Some(cert);
                            }
                        }
                    }
                }
            }
        }
    }

    // 2. Build `2N`-node Octagon constraint graph from `hyps` and extract shortest-path + CG certs!
    let graph = graph.get_or_insert_with(|| {
        let mut edges = Vec::new();
        let mut vars = 0usize;
        for (i, h) in hyps.iter().enumerate() {
            vars = vars.max(h.coeffs.keys().next_back().map_or(0, |v| v + 1));
            ineq_to_oct_edges(h, i, &mut edges);
        }
        OctGraph {
            vars,
            edges,
            checked_vars: None,
            has_triples: hyps.iter().any(|h| h.coeffs.len() == 3),
        }
    });
    let max_v = graph
        .vars
        .max(goal.coeffs.keys().next_back().map_or(0, |v| v + 1));
    let n_nodes = (2 * max_v).max(2);
    let edges = graph.edges.as_slice();

    let nz: Vec<(usize, i128)> = goal
        .coeffs
        .iter()
        .filter(|&(_, &c)| c != 0)
        .map(|(&v, &c)| (v, c))
        .collect();

    // Helper: derive unary bound `s*x <= r` (as `FarkasCG` with `div = 2`) from path `src -> dst`!
    let derive_unary = |x: usize, sign: i128| -> Result<Option<(i128, ProofCert)>, ProofCert> {
        let (src, dst) = if sign == 1 {
            (2 * x + 1, 2 * x)
        } else {
            (2 * x, 2 * x + 1)
        };
        match bellman_ford_path(n_nodes, edges, src, dst) {
            Err(cyc) => {
                let bot_pf = ProofCert::FarkasCG {
                    mults: tally_mults(&cyc, hyps),
                    div: 1,
                };
                Err(ProofCert::Contradiction(Box::new(bot_pf)))
            }
            Ok(Some((w, path))) => {
                let bound = w.div_euclid(2);
                let pf = ProofCert::FarkasCG {
                    mults: tally_mults(&path, hyps),
                    div: 2,
                };
                Ok(Some((bound, pf)))
            }
            Ok(None) => Ok(None),
        }
    };

    match nz.as_slice() {
        [(x, sx)] if sx.abs() == 1 => match derive_unary(*x, *sx) {
            Err(contra) => {
                if contra.verify(hyps, goal) {
                    return Some(contra);
                }
            }
            Ok(Some((bound, pf))) => {
                if bound <= goal.rhs && pf.verify(hyps, goal) {
                    return Some(pf);
                }
            }
            Ok(None) => {}
        },
        // @ref LLP 0035.002#checked-strides — first establish a unit
        // bound, including any integer tightening, then multiply the lemma.
        [(x, sx)] if (2..=u32::MAX as u128).contains(&sx.unsigned_abs()) => {
            let sign = sx.signum();
            let scale = sx.unsigned_abs() as u64;
            if let Ok(Some((bound, pf))) = derive_unary(*x, sign) {
                if bound <= goal.rhs.div_euclid(i128::from(scale)) {
                    let cert = ProofCert::HaveCut {
                        lemma: LinIneq::from_terms([(*x, sign)], bound),
                        pf: Box::new(pf),
                        rest: Box::new(ProofCert::FarkasCG {
                            mults: vec![(hyps.len(), scale)],
                            div: 1,
                        }),
                    };
                    if cert.verify(hyps, goal) {
                        return Some(cert);
                    }
                }
            }
        }
        [(x, sx), (y, sy)] if sx.abs() == 1 && sy.abs() == 1 => {
            // Try direct shortest path in potential graph (`(-sx*x) -> (sy*y)`)!
            let from = if *sx == 1 { 2 * x + 1 } else { 2 * x };
            let to = if *sy == 1 { 2 * y } else { 2 * y + 1 };
            match bellman_ford_path(n_nodes, edges, from, to) {
                Err(cyc) => {
                    let contra = ProofCert::Contradiction(Box::new(ProofCert::FarkasCG {
                        mults: tally_mults(&cyc, hyps),
                        div: 1,
                    }));
                    if contra.verify(hyps, goal) {
                        return Some(contra);
                    }
                }
                Ok(Some((w, path))) if w <= goal.rhs => {
                    let pf = ProofCert::FarkasCG {
                        mults: tally_mults(&path, hyps),
                        div: 1,
                    };
                    if pf.verify(hyps, goal) {
                        return Some(pf);
                    }
                }
                _ => {}
            }
            // Try Octagon `S+` strengthening via chained `HaveCut` CG cuts:
            // derive `sx*x <= bx` (div 2) AND `sy*y <= by` (div 2), then sum (`bx + by <= goal.rhs`)!
            if let (Ok(Some((bx, pfx))), Ok(Some((by, pfy)))) =
                (derive_unary(*x, *sx), derive_unary(*y, *sy))
            {
                if bx.saturating_add(by) <= goal.rhs {
                    let lx = LinIneq::from_terms([(*x, *sx)], bx);
                    let ly = LinIneq::from_terms([(*y, *sy)], by);
                    let n0 = hyps.len();
                    let sum_pf = ProofCert::FarkasCG {
                        mults: vec![(n0, 1), (n0 + 1, 1)],
                        div: 1,
                    };
                    let chained = ProofCert::HaveCut {
                        lemma: lx,
                        pf: Box::new(pfx),
                        rest: Box::new(ProofCert::HaveCut {
                            lemma: ly,
                            pf: Box::new(pfy),
                            rest: Box::new(sum_pf),
                        }),
                    };
                    if chained.verify(hyps, goal) {
                        return Some(chained);
                    }
                }
            }
        }
        _ => {}
    }

    if let Some(pf) = crate::stride::prove(hyps, goal) {
        return Some(pf);
    }

    // 3. Pairwise & 3-step general Farkas fallback (for multi-variable goals like `a + b <= c`)!
    if let Some(fc) = crate::farkas::prove_farkas(hyps, goal) {
        let cert = ProofCert::FarkasCG {
            mults: fc.multipliers,
            div: 1,
        };
        if cert.verify(hyps, goal) {
            return Some(cert);
        }
    }

    if graph.has_triples && let Some(cert) = crate::capacity::prove(hyps, goal) {
        return Some(cert);
    }

    // 4. General contradiction check: check if ANY variable has conflicting unary bounds (`x <= hi` & `-x <= -lo` with `hi < lo`)!
    // Once a full sweep over `0..max_v` proves no contradiction on this immutable graph, skip repeat sweeps!
    if graph.checked_vars == Some(max_v) {
        return None;
    }
    for v in 0..max_v {
        match (derive_unary(v, 1), derive_unary(v, -1)) {
            (Err(c), _) | (_, Err(c)) => {
                if c.verify(hyps, goal) {
                    return Some(c);
                }
            }
            (Ok(Some((hi, pf_hi))), Ok(Some((neg_lo, pf_lo)))) if hi.saturating_add(neg_lo) < 0 => {
                let l1 = LinIneq::from_terms([(v, 1)], hi);
                let l2 = LinIneq::from_terms([(v, -1)], neg_lo);
                let n0 = hyps.len();
                let bot = ProofCert::HaveCut {
                    lemma: l1,
                    pf: Box::new(pf_hi),
                    rest: Box::new(ProofCert::HaveCut {
                        lemma: l2,
                        pf: Box::new(pf_lo),
                        rest: Box::new(ProofCert::FarkasCG {
                            mults: vec![(n0, 1), (n0 + 1, 1)],
                            div: 1,
                        }),
                    }),
                };
                let contra = ProofCert::Contradiction(Box::new(bot));
                if contra.verify(hyps, goal) {
                    return Some(contra);
                }
            }
            _ => {}
        }
    }

    graph.checked_vars = Some(max_v);
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_100_bellman_ford_conditional_cycle_scan_edges() {
        // 1. V == 1 negative self-loop (0 relaxation passes execute; MUST still detect negative cycle!).
        let self_loop = [OctEdge { from: 0, to: 0, weight: -1, hyp_idx: 7 }];
        let r1 = bellman_ford_path(1, &self_loop, 0, 0);
        assert_eq!(r1, Err(vec![7]), "V=1 negative self-loop must return Err");

        // 2. Unchanged early exit on acyclic shortest path (2 nodes, 1 edge -> pass 1 relaxes, no cycle).
        let dag = [
            OctEdge { from: 0, to: 1, weight: 3, hyp_idx: 1 },
            OctEdge { from: 1, to: 2, weight: 4, hyp_idx: 2 },
        ];
        let r2 = bellman_ford_path(3, &dag, 0, 2).expect("no negative cycle");
        assert_eq!(r2, Some((7, vec![2, 1])));

        // 3. Last-pass change leading into negative 3-cycle (V=3, 2 passes, both change -> scan catches cycle).
        let neg3 = [
            OctEdge { from: 0, to: 1, weight: 1, hyp_idx: 10 },
            OctEdge { from: 1, to: 2, weight: 1, hyp_idx: 11 },
            OctEdge { from: 2, to: 0, weight: -3, hyp_idx: 12 },
        ];
        let r3 = bellman_ford_path(3, &neg3, 0, 2);
        assert!(r3.is_err(), "reachable negative 3-cycle must return Err");
    }

    #[test]
    fn shared_graph_agrees_with_independent_search_including_dead_edges() {
        let edge = |i, j, c| LinIneq::from_terms([(i, 1), (j, -1)], c);
        let mut hyps = vec![edge(0, 1, 2), edge(1, 2, 3), edge(2, 3, 4)];
        for dead in [false, true] {
            if dead {
                hyps.push(edge(3, 0, -10));
            }
            let mut shared = Prover::new(&hyps);
            for (goal, valid) in [
                (edge(0, 3, 8), false),
                (edge(0, 3, 9), true),
                (edge(0, 6, 9), false),
                (edge(2, 0, 0), false),
                (edge(0, 2, 5), true),
            ] {
                let proof = shared.prove(&goal);
                assert_eq!(proof, extract_proof_cert(&hyps, &goal));
                assert_eq!(proof.is_some(), valid || dead);
                if let Some(cert) = proof {
                    assert!(cert.verify(&hyps, &goal));
                }
            }
        }
    }

    #[test]
    fn scaled_unit_bounds_round_down_even_for_negative_limits() {
        for sign in [1, -1] {
            for bound in [-5, 5] {
                let hyp = LinIneq::from_terms([(0, sign)], bound);
                let hyps = [hyp];
                let goal = |rhs| LinIneq::from_terms([(0, sign * 3)], rhs);
                let proof = extract_proof_cert(&hyps, &goal(bound * 3)).unwrap();
                assert!(proof.verify(&hyps, &goal(bound * 3)));
                assert!(!proof.verify(&hyps, &goal(bound * 3 - 1)));
                assert!(extract_proof_cert(&hyps, &goal(bound * 3 - 1)).is_none());
            }
        }
    }
}
