//! [inferred] Draft executable specification surface, asserted rather than proved.
//! @ref LLP 0002.000#p3-the-specification-is-what-humans-already-review-it-is-short-and-it-can-say-what-a-proof-needs
use super::Checker;
use crate::types::{Effect, Ty};
use crate::{
    DefId,
    tables::{DefKind, Res},
};
use laser_core::{NodeId, Span};
use laser_syntax::ast::{Expr, LoopSpec};
use std::collections::{BTreeMap, HashSet};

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

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Target {
    Functions(Vec<DefId>),
    Parameter(DefId),
    Unknown,
}
#[derive(Clone)]
pub(crate) struct SpecificationCall {
    pub target: Target,
    pub arguments: Vec<Target>,
    pub unconditional: bool,
    pub context: Option<(&'static str, bool)>,
}
type Bindings = BTreeMap<DefId, Target>;

impl Target {
    fn resolve(&self, bindings: &Bindings) -> Self {
        match self {
            Self::Parameter(def) => bindings.get(def).cloned().unwrap_or(Self::Unknown),
            target => target.clone(),
        }
    }
}
impl Checker<'_> {
    pub(super) fn specification_target(&self, node: NodeId) -> Target {
        if let Some(callables) = self.tables.callables.get(&node).filter(|cs| !cs.is_empty()) {
            let mut defs = callables.iter().map(|c| c.sig.def).collect::<Vec<_>>();
            defs.sort();
            defs.dedup();
            return Target::Functions(defs);
        }
        if let Some(Res::Def(def)) = self.tables.res(node)
            && self.tables.def(def).kind == DefKind::Param
        {
            return Target::Parameter(def);
        }
        if let Some(sources) = self.closure_sources.get(&node).filter(|cs| !cs.is_empty()) {
            return sources
                .iter()
                .map(|n| self.closure_functions.get(n).copied())
                .collect::<Option<Vec<_>>>()
                .map(Target::Functions)
                .unwrap_or(Target::Unknown);
        }
        self.closure_functions
            .get(&node)
            .map(|def| Target::Functions(vec![*def]))
            .unwrap_or(Target::Unknown)
    }
    pub(super) fn specification_call(
        &self,
        e: &Expr,
        callee: DefId,
        args: &[Expr],
    ) -> SpecificationCall {
        SpecificationCall {
            target: Target::Functions(vec![callee]),
            arguments: args
                .iter()
                .map(|a| {
                    if let Some(def) = self
                        .place_def(a)
                        .filter(|def| self.tables.def(*def).kind == DefKind::Param)
                    {
                        Target::Parameter(def)
                    } else {
                        self.specification_target(a.id)
                    }
                })
                .collect(),
            unconditional: self.specification_entry_nodes.contains(&e.id)
                || self.function_clause_context,
            context: if self.ghost_context {
                Some(("ghost code", self.function_clause_context))
            } else if self.clause_context || self.function_clause_context {
                Some(("specification clause", self.function_clause_context))
            } else {
                None
            },
        }
    }
    // @ref LLP 0007#specification-follow-up--2026-10-24 — P63 follows actual invocations with bindings specific to each call edge
    fn specification_reentry(
        &self,
        owner: DefId,
        root: &SpecificationCall,
        every_call: bool,
    ) -> (bool, bool) {
        let mut pending = vec![(root.clone(), Bindings::new())];
        let mut visited = HashSet::new();
        let mut indirect = false;
        while let Some((call, bindings)) = pending.pop() {
            let target = call.target.resolve(&bindings);
            let Target::Functions(targets) = target else {
                indirect = true;
                continue;
            };
            // A joined function value need not choose the recursive alternative.
            if !every_call && targets.len() != 1 {
                continue;
            }
            for callee in targets {
                if callee == owner {
                    return (true, indirect);
                }
                let mut incoming = bindings.clone();
                let parameters = self
                    .tables
                    .fn_sigs
                    .get(&callee)
                    .map(|s| s.params.iter().map(|(p, _, _)| *p).collect::<Vec<_>>())
                    .unwrap_or_default();
                // Closure signatures omit their source parameters; definitions preserve their order.
                let parameters = if parameters.is_empty() {
                    self.tables
                        .defs
                        .iter()
                        .enumerate()
                        .filter(|(_, d)| d.parent == Some(callee) && d.kind == DefKind::Param)
                        .map(|(i, _)| DefId(i as u32))
                        .collect()
                } else {
                    parameters
                };
                for (parameter, argument) in parameters.iter().zip(&call.arguments) {
                    incoming.insert(*parameter, argument.resolve(&bindings));
                }
                if !visited.insert((callee, incoming.clone())) {
                    continue;
                }
                let builtin = self.tables.def(callee).builtin.as_deref().unwrap_or("");
                // Collection callbacks depend on the collection's contents, so they are not unconditional.
                if every_call
                    && matches!(
                        builtin,
                        "list.map"
                            | "list.filter"
                            | "list.fold"
                            | "list.each"
                            | "list.find"
                            | "list.sort_by"
                    )
                {
                    if let Some(sig) = self.tables.fn_sigs.get(&callee) {
                        for (n, (_, _, ty)) in sig.params.iter().enumerate() {
                            if let Ty::Fn { params, .. } = ty {
                                pending.push((
                                    SpecificationCall {
                                        target: call
                                            .arguments
                                            .get(n)
                                            .cloned()
                                            .unwrap_or(Target::Unknown)
                                            .resolve(&bindings),
                                        arguments: vec![Target::Unknown; params.len()],
                                        unconditional: false,
                                        context: None,
                                    },
                                    incoming.clone(),
                                ));
                            }
                        }
                    }
                }
                // This includes the callee's own function/loop clauses and ghost
                // initializers, not just calls made by its runtime body.
                for edge in self.calls.get(&callee).into_iter().flatten() {
                    if let Some(next) = &edge.specification
                        && (every_call || next.unconditional)
                    {
                        pending.push((next.clone(), incoming.clone()));
                    }
                }
            }
        }
        (false, indirect)
    }
    pub fn finish_specification_effects(&mut self) {
        let mut calls = self
            .calls
            .iter()
            .flat_map(|(owner, edges)| {
                edges.iter().filter_map(|edge| {
                    let call = edge.specification.as_ref()?;
                    call.context.map(|context| (*owner, edge.clone(), context))
                })
            })
            .collect::<Vec<_>>();
        calls.sort_by_key(|(owner, edge, _)| (*owner, edge.span));
        for (owner, edge, (context, every_call)) in calls {
            let call = edge.specification.as_ref().unwrap();
            // A direct parameter/value invocation has no incoming binding at its
            // own clause root, even when guarded or inside a test/property.
            let unresolved = !matches!(call.target, Target::Functions(_));
            if unresolved {
                self.current = Some(owner);
                self.unsupported(edge.span, &format!(
                    "unresolved indirect call inside {context}; cannot rule out re-entry into its owning function `{}`", self.tables.def(owner).name
                ));
                self.current = None;
            }
            // Tests and properties have no callable entry; guarded body clauses may terminate.
            if !unresolved
                && self.tables.def(owner).kind != DefKind::Test
                && (every_call || call.unconditional)
            {
                let (recursive, indirect) = self.specification_reentry(owner, call, every_call);
                self.current = Some(owner);
                if recursive {
                    self.error("E_SPEC_RECURSION", edge.span, format!(
                        "{context} re-enters its owning function `{}` directly or transitively{}",
                        self.tables.def(owner).name,
                        if every_call { " through a function-level clause evaluated on every call" } else { " on an unconditional invocation path" }
                    ));
                } else if indirect {
                    self.unsupported(edge.span, &format!(
                        "unresolved indirect call reachable from {context}; cannot rule out re-entry into its owning function `{}`", self.tables.def(owner).name
                    ));
                }
                self.current = None;
            }
            if self.tables.fn_sigs.get(&edge.callee).is_none_or(|sig| {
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
                    edge.span,
                    &format!("effectful or authority-using call inside {context}"),
                );
                self.current = None;
            }
        }
    }
}
