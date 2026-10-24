//! [inferred] Draft executable specification surface, asserted rather than proved.
//! @ref LLP 0002.000#p3-the-specification-is-what-humans-already-review-it-is-short-and-it-can-say-what-a-proof-needs
use super::Checker;
use crate::DefId;
use crate::types::{Effect, Ty};
use laser_core::Span;
use laser_syntax::ast::{Expr, LoopSpec};

impl Checker<'_> {
    pub fn check_measure(&mut self, measure: &Expr) {
        let previous = std::mem::replace(&mut self.clause_context, true);
        let ty = self.spec_expression(measure, None);
        self.clause_context = previous;
        if !matches!(self.infer.resolve(&ty), Ty::Int(_)) {
            self.error("E_TYPE_MISMATCH", measure.span,
                "decreases requires an integer measure; Pilot checks nonnegativity and strict descent");
        }
        self.effect(Effect::Trap);
    }
    pub fn check_loop_spec(&mut self, spec: &LoopSpec) -> Vec<(DefId, Vec<String>, Span)> {
        let previous_context = std::mem::replace(&mut self.clause_context, true);
        let previous = self.loop_clause_reads.replace(vec![]);
        for invariant in &spec.invariants {
            self.predicate(invariant);
            self.effect(Effect::Trap);
        }
        if let Some(measure) = &spec.decreases {
            self.check_measure(measure);
        }
        let mut reads =
            std::mem::replace(&mut self.loop_clause_reads, previous).unwrap_or_default();
        reads.sort();
        reads.dedup();
        self.clause_context = previous_context;
        reads
    }

    pub fn check_loop_clause_exit(&mut self, reads: &[(DefId, Vec<String>, Span)]) {
        for (root, path, span) in reads {
            if self.flow.moved.contains(root)
                || self.flow.partial_moves.iter().any(|(d, moved)| {
                    d == root && (moved.starts_with(path) || path.starts_with(moved))
                })
            {
                if self
                    .diags
                    .items
                    .iter()
                    .any(|d| d.code == "E_USE_AFTER_MOVE" && d.span == *span)
                {
                    continue;
                }
                self.error(
                    "E_USE_AFTER_MOVE",
                    *span,
                    format!(
                        "loop clause reads {} after it is moved on an exit",
                        self.tables.def(*root).name
                    ),
                );
            }
        }
    }

    pub fn check_loop_jump_clauses(&mut self, target: usize) {
        let reads = self.loops[target..]
            .iter()
            .flat_map(|lp| lp.clause_reads.clone())
            .collect::<Vec<_>>();
        self.check_loop_clause_exit(&reads);
    }
}

pub(super) fn ghost_scalar(ty: &Ty) -> bool {
    match ty {
        Ty::Unit | Ty::Bool | Ty::Int(_) | Ty::Float(_) => true,
        Ty::Tuple(xs) => xs.iter().all(ghost_scalar),
        _ => false,
    }
}
impl Checker<'_> {
    pub fn finish_specification_effects(&mut self) {
        let calls = self
            .ghost_calls
            .iter()
            .map(|call| (*call, "ghost code"))
            .chain(
                self.clause_calls
                    .iter()
                    .map(|call| (*call, "specification clause")),
            )
            .collect::<Vec<_>>();
        for ((owner, def, span), context) in calls {
            if self.tables.fn_sigs.get(&def).is_none_or(|sig| {
                !sig.uses.is_empty()
                    || !sig.effects.vars.is_empty()
                    || sig.is_async
                    || sig
                        .effects
                        .effects
                        .iter()
                        .any(|e| !matches!(e, Effect::Alloc | Effect::Trap))
            }) {
                self.current = Some(owner);
                self.unsupported(
                    span,
                    &format!("effectful or authority-using call inside {context}"),
                );
                self.current = None;
            }
        }
    }
}
