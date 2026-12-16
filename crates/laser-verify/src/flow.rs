//! @ref LLP 0043.012.002#path-rule — a branch owns every fact it can use.
use crate::domain_ops::VarMap;
use crate::farkas::LinIneq;
use crate::octagon::ClosedOctagon;
use crate::verify_t1::FnVerifier;
use laser_ir::{IrStmt, LocalId, PureExpr, visit_operand_writes};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

#[derive(Clone)]
pub(crate) struct Flow {
    pub oct: ClosedOctagon,
    pub facts: Facts,
}

#[derive(Clone, Default)]
pub(crate) struct Facts {
    pub linear: Vec<LinIneq>,
    pub bounds: BTreeMap<LocalId, (i128, i128)>,
    pub defs: BTreeMap<LocalId, Rc<PureExpr>>,
    dependents: BTreeMap<LocalId, BTreeSet<LocalId>>,
}

impl Facts {
    pub fn bind(&mut self, dst: LocalId, value: &PureExpr) {
        self.invalidate_binding(dst);
        if matches!(value, PureExpr::RecordLit { .. } | PureExpr::SumLit { .. }) {
            let reads = value.read_locals();
            if !reads.contains(&dst) {
                self.defs.insert(dst, Rc::new(value.clone()));
                for id in reads {
                    self.dependents.entry(id).or_default().insert(dst);
                }
            }
        }
    }

    fn invalidate_binding(&mut self, dst: LocalId) {
        self.bounds.remove(&dst);
        if self.defs.is_empty() {
            return;
        }
        // Follow reverse edges only. Independent declarations should never
        // trigger a scan of all previous constructors.
        let mut pending = Vec::new();
        let mut current = dst;
        loop {
            if let Some(def) = self.defs.remove(&current) {
                for id in def.read_locals() {
                    if let Some(users) = self.dependents.get_mut(&id) {
                        users.remove(&current);
                        if users.is_empty() {
                            self.dependents.remove(&id);
                        }
                    }
                }
            }
            if let Some(users) = self.dependents.remove(&current) {
                pending.extend(users);
            }
            let Some(next) = pending.pop() else { break };
            current = next;
        }
    }

    pub fn forget(&mut self, id: LocalId, map: &VarMap) {
        self.invalidate_binding(id);
        if let Some(v) = map.local_var.get(&id).or_else(|| map.len_var.get(&id)) {
            self.linear.retain(|h| !h.coeffs.contains_key(v));
        }
    }

    pub fn forget_writes(&mut self, stmts: &[IrStmt], map: &VarMap) {
        if !self.linear.is_empty() || !self.bounds.is_empty() || !self.defs.is_empty() {
            visit_operand_writes(stmts, &mut |id| self.forget(id, map));
        }
    }

    pub fn shift(&mut self, v: usize, delta: i128) {
        self.linear.retain_mut(|h| {
            let Some(c) = h.coeffs.get(&v) else {
                return true;
            };
            let Some(rhs) = c.checked_mul(delta).and_then(|d| h.rhs.checked_add(d)) else {
                return false;
            };
            h.rhs = rhs;
            true
        });
    }
}

impl Flow {
    pub fn new(oct: ClosedOctagon) -> Self {
        Self {
            oct,
            facts: Facts::default(),
        }
    }

    pub fn join(mut self, other: Self, verifier: &FnVerifier<'_>) -> Self {
        if self.oct.is_bottom() {
            return other;
        }
        if other.oct.is_bottom() {
            return self;
        }
        let left = &mut self.facts;
        let right = &other.facts;
        left.bounds.retain(|k, v| right.bounds.get(k) == Some(v));
        // Only the very same dominating binding survives both paths.
        let changed = left
            .defs
            .iter()
            .filter_map(|(&k, v)| {
                (!right.defs.get(&k).is_some_and(|r| Rc::ptr_eq(v, r))).then_some(k)
            })
            .collect::<Vec<_>>();
        for id in changed {
            left.invalidate_binding(id);
        }
        if left.linear != right.linear {
            let mut candidates = Vec::new();
            for inv in left.linear.iter().chain(&right.linear) {
                if !candidates.contains(inv) {
                    candidates.push(inv.clone());
                }
                if let Some(rhs) = inv.rhs.checked_add(1) {
                    let mut relaxed = inv.clone();
                    relaxed.rhs = rhs;
                    if !candidates.contains(&relaxed) {
                        candidates.push(relaxed);
                    }
                }
            }
            // Try the strongest bound first. One proved RHS subsumes
            // every larger RHS with the same coefficients.
            candidates.sort_by_key(|inv| inv.rhs);
            let mut joined: Vec<LinIneq> = Vec::new();
            for inv in candidates {
                if !joined.iter().any(|h| h.coeffs == inv.coeffs)
                    && verifier.entails_lin_ineq(&self.oct, &left.linear, &inv)
                    && verifier.entails_lin_ineq(&other.oct, &right.linear, &inv)
                {
                    joined.push(inv);
                }
            }
            left.linear = joined;
        }
        self.oct = self.oct.join(&other.oct);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacing_a_leaf_invalidates_only_dependent_expansions() {
        let mut f = Facts::default();
        for (dst, src) in [(1, 0), (2, 1), (3, 2), (5, 4)] {
            let lit = PureExpr::RecordLit {
                record: laser_ir::RecordId(dst),
                fields: vec![PureExpr::Local(
                    LocalId(src),
                    laser_ir::Ty::Hole,
                    Default::default(),
                )],
                span: Default::default(),
            };
            f.bind(LocalId(dst), &lit);
        }
        f.bounds.insert(LocalId(0), (0, 32));
        let saved = f.clone();
        f.invalidate_binding(LocalId(0));
        assert!(f.bounds.is_empty());
        assert_eq!(f.defs.keys().copied().collect::<Vec<_>>(), [LocalId(5)]);
        assert_eq!(f.dependents.len(), 1);
        assert_eq!(saved.defs.len(), 4);
        assert_eq!(saved.bounds.get(&LocalId(0)), Some(&(0, 32)));
    }

    #[test]
    fn padded_counted_loop_really_runs_out_of_slots() {
        // Lengths and index operands have priority over ordinary scalar
        // names. Leave two slots for the start and end, none for i.
        let padding: String = (0..30).map(|i| format!(", in s{i}:Slice[u8]")).collect();
        for exit in ["", "break", "continue"] {
            let mut m = laser_ir::elaborate_source(
                "pad",
                &format!(
                    "pub fn read(in a:u32{padding}) -> u32
  ensures: result==1
{{
  var x:u32=0
  for i in x..a {{
    x=1
    {exit}
  }}
  return x
}}"
                ),
            );
            assert!(!m.has_errors(), "{:?}", m.diagnostics);
            let f = &m.functions[0];
            let id = |name| f.locals.iter().find(|l| l.name == name).unwrap().id;
            let map = VarMap::build(f);
            assert_eq!(map.n(), crate::domain_ops::MAX_PACK);
            assert!(map.local_var.contains_key(&id("x")));
            assert!(!map.local_var.contains_key(&id("i")));
            let report = crate::verify_module(&mut m);
            assert!(
                report
                    .repair_queue
                    .iter()
                    .any(|r| r.kind == "postcondition"),
                "{exit}: {report:?}"
            );
        }
    }

    #[test]
    fn unrepresentable_shifts_drop_the_fact() {
        let mut f = Facts::default();
        f.linear.push(LinIneq::from_terms([(0, i128::MAX)], -10));
        f.linear.push(LinIneq::from_terms([(0, 1)], i128::MAX));
        f.linear.push(LinIneq::from_terms([(1, 1)], 2));
        f.shift(0, 2);
        assert_eq!(f.linear, [LinIneq::from_terms([(1, 1)], 2)]);
    }
}
