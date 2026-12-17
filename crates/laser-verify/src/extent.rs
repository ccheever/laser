//! @ref LLP 0046.040.002.003#review-revision — recover a lower
//! bound through copies of a difference. This is witness search only.
//! No path or variable name can set a check bit.

use crate::{LinIneq, ProofCert, domain_ops::MAX_PACK};

const PREMISES: usize = 256;
const ROUNDS: usize = 8;
const CANDIDATES: usize = 8;

#[derive(Clone, Copy, Default)]
struct Path {
    weight: i128,
    via: [u8; ROUNDS],
    len: usize,
}

impl Path {
    fn append(mut self, index: usize, rhs: i128) -> Option<Self> {
        self.weight = self.weight.checked_add(rhs)?;
        *self.via.get_mut(self.len)? = u8::try_from(index).ok()?;
        self.len += 1;
        Some(self)
    }

    fn indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.via[..self.len].iter().copied().map(usize::from)
    }
}

struct Edge {
    from: usize,
    to: usize,
    weight: i128,
    premise: usize,
}

// A path from x to y proves y - x <= weight. Keep the actual path
// with its weight. We never follow mutable parent links through a cycle.
fn paths(from: usize, edges: &[Edge]) -> [Option<Path>; MAX_PACK] {
    let mut best = [None; MAX_PACK];
    best[from] = Some(Path::default());
    for _ in 0..ROUNDS {
        let mut changed = false;
        let before = best;
        for e in edges {
            if let Some(p) = before[e.from].and_then(|p| p.append(e.premise, e.weight))
                && best[e.to].is_none_or(|old| p.weight < old.weight)
            {
                best[e.to] = Some(p);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    best
}

// src - a - b <= k. Either negative term may be the copy of
// interest. All three are distinct in the normalized premise.
fn difference(h: &LinIneq) -> Option<(usize, usize, usize)> {
    if h.coeffs.len() != 3 || !h.cancelled.is_empty() || h.coeffs.keys().any(|&id| id >= MAX_PACK) {
        return None;
    }
    let src = *h.coeffs.iter().find(|&(_, &c)| c == 1)?.0;
    let mut neg = h.coeffs.iter().filter(|&(_, &c)| c == -1);
    Some((src, *neg.next()?.0, *neg.next()?.0))
}

pub(crate) fn prove(hyps: &[LinIneq], goal: &LinIneq) -> Option<ProofCert> {
    if goal.rhs >= 0 || goal.coeffs.len() != 1 || !goal.cancelled.is_empty() {
        return None;
    }
    let (&target, &sign) = goal.coeffs.first_key_value()?;
    if sign != -1 || target >= MAX_PACK {
        return None;
    }
    let prefix = &hyps[..hyps.len().min(PREMISES)];
    let mut triples = prefix
        .iter()
        .enumerate()
        .filter_map(|(i, h)| Some((i, difference(h)?)))
        .peekable();
    triples.peek()?;
    let mut edges = Vec::new();
    for (premise, h) in prefix.iter().enumerate() {
        if h.coeffs.len() != 2 || !h.cancelled.is_empty() {
            continue;
        }
        let Some((&to, _)) = h.coeffs.iter().find(|&(_, &c)| c == 1) else {
            continue;
        };
        let Some((&from, _)) = h.coeffs.iter().find(|&(_, &c)| c == -1) else {
            continue;
        };
        if from < MAX_PACK && to < MAX_PACK {
            edges.push(Edge {
                from,
                to,
                weight: h.rhs,
                premise,
            });
        }
    }
    let aliases = paths(target, &edges);
    // Spend the candidate budget on reachable tails. Several tails
    // may share a source. Reuse paths only for this exact proof context.
    let mut paths_by_src = Vec::new();
    for (i, (src, a, b)) in triples
        .filter(|&(_, (_, a, b))| aliases[a].is_some() || aliases[b].is_some())
        .take(CANDIDATES)
    {
        let bounds = if let Some(pos) = paths_by_src.iter().position(|&(id, _)| id == src) {
            &paths_by_src[pos].1
        } else {
            paths_by_src.push((src, paths(src, &edges)));
            &paths_by_src.last()?.1
        };
        for (copy, off) in [(a, b), (b, a)] {
            let (Some(p), Some(q)) = (aliases[copy], bounds[off]) else {
                continue;
            };
            let Some(rhs) = hyps[i]
                .rhs
                .checked_add(p.weight)
                .and_then(|v| v.checked_add(q.weight))
            else {
                continue;
            };
            if rhs > goal.rhs {
                continue;
            }
            let mut counts = std::collections::BTreeMap::<usize, u64>::new();
            for index in p.indices().chain(q.indices()).chain([i]) {
                *counts.entry(index).or_default() += 1;
            }
            let cert = ProofCert::FarkasCG {
                mults: counts.into_iter().collect(),
                div: 1,
            };
            if cert.verify(hyps, goal) {
                return Some(cert);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edge(x: usize, y: usize, c: i128) -> LinIneq {
        LinIneq::from_terms([(x, -1), (y, 1)], c)
    }

    fn tail(src: usize, off: usize, view: usize) -> LinIneq {
        LinIneq::from_terms([(src, 1), (view, -1), (off, -1)], 0)
    }

    fn goal(x: usize) -> LinIneq {
        LinIneq::from_terms([(x, -1)], -4)
    }

    #[test]
    fn replay_uses_original_bounds_and_live_copies() {
        for (view, off) in [(1, 2), (2, 1)] {
            let mut h = [edge(0, off, -4), tail(0, off, view), edge(3, view, 0)];
            let g = goal(3);
            let mut cert = prove(&h, &g).unwrap();
            assert!(cert.verify(&h, &g));
            assert!(prove(&h[..2], &g).is_none());
            h[0].rhs = -3;
            assert!(!cert.verify(&h, &g));
            assert!(prove(&h, &g).is_none());
            h[0].rhs = -4;
            let ProofCert::FarkasCG { mults, .. } = &mut cert else {
                panic!()
            };
            mults[0].1 += 1;
            assert!(!cert.verify(&h, &g));
            h[2] = edge(view, 3, 0);
            assert!(prove(&h, &g).is_none());
            h[2] = LinIneq::from_terms([(3, -1), (view, 1), (6, 1), (6, -1)], 0);
            assert!(prove(&h, &g).is_none());
        }
    }

    #[test]
    fn budgets_count_reachable_differences_and_actual_edges() {
        let mut h = vec![tail(10, 11, 12); CANDIDATES];
        h.extend([edge(0, 1, -4), tail(0, 1, 2)]);
        assert!(prove(&h, &goal(2)).is_some());
        h.splice(0..0, vec![tail(0, 12, 2); CANDIDATES]);
        assert!(prove(&h, &goal(2)).is_none());
        let mut h = vec![edge(0, 1, -4), tail(0, 1, 2)];
        h.extend((3..=3 + ROUNDS).map(|x| edge(x, x - 1, 0)));
        assert!(prove(&h, &goal(2 + ROUNDS)).is_some());
        assert!(prove(&h, &goal(3 + ROUNDS)).is_none());
        let mut h = vec![LinIneq::from_terms([], 0); PREMISES - 2];
        h.extend([tail(0, 1, 2), edge(0, 1, -4)]);
        assert!(prove(&h, &goal(2)).is_some());
        h.insert(0, edge(0, 1, -3));
        assert!(prove(&h, &goal(2)).is_none());
        assert!(prove(&[tail(0, 1, MAX_PACK), edge(0, 1, -4)], &goal(MAX_PACK)).is_none());
    }

    #[test]
    fn repeated_indices_survive_cycles_and_overflow_fails_closed() {
        let h = [tail(0, 1, 2), edge(0, 1, -1), edge(1, 0, 0)];
        let cert = prove(&h, &goal(2)).unwrap();
        assert!(cert.verify(&h, &goal(2)));
        assert!(matches!(cert, ProofCert::FarkasCG { mults, .. } if mults.contains(&(1,4))));
        let h = [tail(0, 1, 2), edge(0, 1, i128::MIN), edge(3, 2, -1)];
        assert!(prove(&h, &goal(3)).is_none());
    }
}
