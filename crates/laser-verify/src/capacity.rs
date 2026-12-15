//! @ref LLP 0043.025.008#revised-limits — guarded sums need a third
//! variable. Offer them at cuts without changing the octagon or checker.
use crate::cert_extract::ProofCert;
use crate::cert_extract::Prover;
use crate::farkas::LinIneq;
use crate::witness::FnWitnessBuilder;
use laser_ir::{IrStmt, PureExpr, ScalarTy, Ty};
use laser_syntax::BinOp;
use std::collections::BTreeSet;

const LIMIT: usize = 256;
const MAX: i128 = u32::MAX as i128;

// x + y <= z, or x + y <= constant. Keep canonical variable order.
fn capacity(h: &LinIneq) -> Option<(usize, usize, Option<usize>)> {
    if !h.cancelled.is_empty() || !(2..=3).contains(&h.coeffs.len()) {
        return None;
    }
    let mut terms = h.coeffs.iter().filter(|&(_, &c)| c == 1);
    let x = *terms.next()?.0;
    let y = *terms.next()?.0;
    match h.coeffs.len() {
        2 if (0..=MAX).contains(&h.rhs) => Some((x, y, None)),
        3 if h.rhs == 0 => {
            let (&z, _) = h.coeffs.iter().find(|&(_, &c)| c == -1)?;
            Some((x, y, Some(z)))
        }
        _ => None,
    }
}

impl FnWitnessBuilder<'_> {
    pub(crate) fn propose_capacity(&self, facts: &mut Vec<LinIneq>, source: &[LinIneq]) {
        let mut ceiling = None;
        let mut bound = None;
        for h in source.iter().take(LIMIT) {
            let Some((x, y, dst)) = capacity(h) else {
                continue;
            };
            let tracked = |v| {
                self.vmap.len_var.iter().any(|(id, &u)| {
                    u == v
                        && matches!(
                            self.f.locals[id.0 as usize].ty,
                            Ty::Slice { .. } | Ty::SlabView(_) | Ty::RowEdit(_)
                        )
                })
            };
            if !tracked(x) || !tracked(y) || dst.is_some_and(|v| !tracked(v)) {
                continue;
            }
            if let Some(z) = dst {
                bound = Some((h, x, y, z));
                break;
            }
            ceiling.get_or_insert(h);
        }
        let mut offer = |h: LinIneq| {
            if !facts.contains(&h) {
                facts.push(h);
            }
        };
        if let Some((h, x, y, z)) = bound {
            offer(h.clone());
            offer(LinIneq::from_terms([(x, 1), (z, -1)], 0));
            offer(LinIneq::from_terms([(y, 1), (z, -1)], 0));
            if let Some(limit) = source
                .iter()
                .take(LIMIT)
                .find(|h| capacity(h) == Some((x, y, None)))
            {
                offer(limit.clone());
            } else {
                offer(LinIneq::from_terms([(x, 1), (y, 1)], MAX));
            }
        } else if let Some(h) = ceiling {
            offer(h.clone());
        }
    }
}

// Existing goal-directed search skips premises disjoint from the goal.
// A length bound projects a capacity, or i < y bridges the capacity
// x+y <= z and a temporary t <= x+i. Verify the full coefficient sum
// against the original indices, including all constants.
pub(crate) fn prove(hyps: &[LinIneq], goal: &LinIneq) -> Option<ProofCert> {
    if goal.coeffs.len() != 2 || goal.coeffs.values().any(|&c| c != 1 && c != -1) {
        return None;
    }
    let seen = || hyps.iter().take(LIMIT).enumerate();
    let caps = seen().filter_map(|(i, h)| {
        let (x, y, z) = capacity(h)?;
        Some((i, x, y, z?))
    });
    for (i, x, y, z) in caps.take(4) {
        let has = |v, sign| goal.coeffs.get(&v) == Some(&sign);
        let cancel = if has(x, 1) && has(y, 1) {
            Some((z, 1))
        } else if has(z, -1) && has(x, 1) {
            Some((y, -1))
        } else if has(z, -1) && has(y, 1) {
            Some((x, -1))
        } else {
            None
        };
        if let Some((var, sign)) = cancel {
            for (k, h) in seen() {
                if h.coeffs.len() == 1 && h.coeffs.get(&var) == Some(&sign) && h.rhs <= goal.rhs {
                    let cert = ProofCert::FarkasCG {
                        mults: vec![(i, 1), (k, 1)],
                        div: 1,
                    };
                    if cert.verify(hyps, goal) {
                        return Some(cert);
                    }
                }
            }
        }
        if !has(z, -1) {
            continue;
        }
        let (&t, _) = goal.coeffs.iter().find(|&(_, &c)| c == 1)?;
        for (j, h) in seen()
            .filter(|(_, h)| {
                h.coeffs.len() == 3
                    && h.coeffs.get(&t) == Some(&1)
                    && h.coeffs.values().filter(|&&c| c == -1).count() == 2
                    && (h.coeffs.get(&x) == Some(&-1) || h.coeffs.get(&y) == Some(&-1))
            })
            .take(4)
        {
            let Some(rhs) = goal.rhs.checked_sub(h.rhs) else {
                continue;
            };
            let (shared, rest) = if h.coeffs.get(&x) == Some(&-1) {
                (x, y)
            } else {
                (y, x)
            };
            let Some((&index, _)) = h.coeffs.iter().find(|&(&v, &c)| v != shared && c == -1) else {
                continue;
            };
            for (k, diff) in seen() {
                if diff.coeffs.len() == 2
                    && diff.rhs <= rhs
                    && diff.coeffs.get(&index) == Some(&1)
                    && diff.coeffs.get(&rest) == Some(&-1)
                {
                    let cert = ProofCert::FarkasCG {
                        mults: vec![(i, 1), (j, 1), (k, 1)],
                        div: 1,
                    };
                    if cert.verify(hyps, goal) {
                        return Some(cert);
                    }
                }
            }
        }
    }
    None
}

// @ref LLP 0043.025.009#suggest-a-bound — the shape of a filter only
// suggests a candidate. Writes, calls and jumps are checked by induction.
#[derive(Default)]
struct Filter {
    stores: BTreeSet<usize>,
    increments: BTreeSet<usize>,
}

impl Filter {
    fn visit(&mut self, body: &[IrStmt], output: usize, map: &crate::domain_ops::VarMap) {
        for stmt in body {
            match stmt {
                IrStmt::SliceStore {
                    slice,
                    index: PureExpr::Local(id, ..),
                    ..
                } if map.len_var.get(slice) == Some(&output) => {
                    if let Some(&v) = map.local_var.get(id) {
                        self.stores.insert(v);
                    }
                }
                IrStmt::Assign {
                    dst,
                    value:
                        PureExpr::Binary {
                            op: BinOp::Add,
                            lhs,
                            rhs,
                            ty: Ty::Scalar(ScalarTy::U32),
                            ..
                        },
                    ..
                } if matches!(**lhs, PureExpr::Local(v, ..) if v == *dst)
                    && matches!(**rhs, PureExpr::Int(1, ..)) =>
                {
                    if let Some(&v) = map.local_var.get(dst) {
                        self.increments.insert(v);
                    }
                }
                IrStmt::If {
                    then_body,
                    else_body,
                    ..
                } => {
                    self.visit(then_body, output, map);
                    self.visit(else_body, output, map);
                }
                _ => {}
            }
        }
    }
}

impl FnWitnessBuilder<'_> {
    pub(crate) fn output_bound(
        &self,
        iv: usize,
        start: &PureExpr,
        end: &PureExpr,
        body: &[IrStmt],
        caps: &[LinIneq],
        entry: &mut Prover<'_>,
    ) -> Option<(LinIneq, Option<LinIneq>)> {
        let PureExpr::Int(0, Ty::Scalar(ScalarTy::U32), _) = start else {
            return None;
        };
        let PureExpr::SliceLen { slice, .. } = end else {
            return None;
        };
        let &len = self.vmap.len_var.get(slice)?;
        let (x, y, Some(dst)) = capacity(caps.first()?)? else {
            return None;
        };
        let other = if len == x {
            y
        } else if len == y {
            x
        } else {
            return None;
        };
        let mut filter = Filter::default();
        filter.visit(body, dst, &self.vmap);
        let &n = filter.increments.intersection(&filter.stores).next()?;
        let first = LinIneq::from_terms([(n, 1), (iv, -1)], 0);
        if entry.prove(&first).is_some() {
            let exit = LinIneq::from_terms([(n, 1), (len, -1)], 0);
            return Some((first, Some(exit)));
        }
        let next = LinIneq::from_terms([(n, 1), (other, -1), (iv, -1)], 0);
        entry.prove(&next).map(|_| (next, None))
    }
}
