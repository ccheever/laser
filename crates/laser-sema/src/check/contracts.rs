//! Nominal wrappers and runtime contract facts shared with Pilot.
use super::Checker;
use crate::{builtins, tables::*, types::*};
use laser_core::Diagnostic;
use laser_syntax::ast::*;
use std::collections::HashSet;

impl Checker<'_> {
    pub fn postcondition_read(&mut self, root: DefId, path: Vec<String>, span: laser_core::Span) {
        if let Some(reads) = &mut self.loop_clause_reads {
            reads.push((root, path.clone(), span));
        }
        if self.contract_context == Some(true)
            && !self.contract_old
            && self.predicate_owner == self.current
        {
            if let Some(owner) = self.current {
                self.postcondition_reads
                    .entry(owner)
                    .or_default()
                    .push((root, path, span));
            }
        }
    }

    pub fn contract_exit(&mut self) {
        if self.contract_context.is_none() && !self.flow.terminated {
            if let Some(owner) = self
                .current
                .filter(|d| self.tables.contracts.contains_key(d))
            {
                self.contract_exits
                    .entry(owner)
                    .or_default()
                    .push(self.flow.clone());
            }
        }
    }

    // @ref LLP 0001.002#12-tests-contracts-and-examples — ensures observes every completed exit; old observes entry
    pub fn check_postcondition_exits(&mut self, owner: DefId) {
        let exits = self.contract_exits.remove(&owner).unwrap_or_default();
        for (root, path, span) in self.postcondition_reads.remove(&owner).unwrap_or_default() {
            if exits.iter().any(|flow| {
                flow.moved.contains(&root)
                    || flow.partial_moves.iter().any(|(d, moved)| {
                        *d == root && (moved.starts_with(&path) || path.starts_with(moved))
                    })
            }) {
                self.error("E_USE_AFTER_MOVE", span, format!("postcondition reads {} after it is moved on an exit; use old(...) for an entry observation", self.tables.def(root).name));
            }
        }
    }

    // @ref LLP 0001.002#12-tests-contracts-and-examples — an assertion produces a Boolean, never a function exit
    pub fn predicate(&mut self, pred: &Expr) {
        self.spec_expression(pred, Some(&Ty::Bool));
    }

    pub fn spec_expression(&mut self, pred: &Expr, expected: Option<&Ty>) -> Ty {
        let ret = std::mem::replace(&mut self.ret, expected.cloned().unwrap_or(Ty::Unit));
        let loops = std::mem::take(&mut self.loops);
        let flow = self.flow.clone();
        let owner = self.predicate_owner;
        self.predicate_owner = self.current;
        let async_ok = std::mem::replace(&mut self.async_ok, false);
        let ty = self.expr(pred, expected);
        self.async_ok = async_ok;
        self.predicate_owner = owner;
        self.flow = flow;
        self.loops = loops;
        self.ret = ret;
        ty
    }

    // @ref LLP 0001.002#44-refinements — wrappers remain nominal; construction checks the predicate
    pub fn nominal_signature(&mut self, d: DefId, inner: &Type, pred: Option<&Expr>) {
        let inner = self.type_node(inner);
        self.tables.defs[d.0 as usize].kind = if pred.is_some() {
            DefKind::Refinement
        } else {
            DefKind::Newtype
        };
        self.tables.defs[d.0 as usize].form = Some(Form::Value);
        self.tables.newtype_inners.insert(d, inner.clone());
        if let Some(pred) = pred {
            self.tables.refinements.insert(d, pred.id);
        }
        let nominal = self.tables.def_types[&d].clone();
        let generics = self.tables.generics.get(&d).cloned().unwrap_or_default();
        for (name, mode, ret, effects) in [
            (
                "new",
                None,
                nominal.clone(),
                if pred.is_some() {
                    vec![Effect::Trap]
                } else {
                    vec![]
                },
            ),
            (
                "try_new",
                None,
                self.builtin_ty("Option", vec![nominal.clone()]),
                vec![],
            ),
            ("inner", Some(ParamMode::Default), inner.clone(), vec![]),
        ] {
            let mut info = builtins::info(DefKind::Fn, name, Some(d));
            info.builtin = Some(format!("newtype.{name}"));
            info.state = Some(ItemState::Complete);
            let method = self.tables.add_def(info);
            if let Some(pred) = pred.filter(|_| mode.is_none()) {
                // @ref LLP 0007#second-iteration--folding-in-the-2026-10-21-amendments — P17 includes the predicate invoked by synthesized constructors
                self.calls.entry(method).or_default().push(super::CallEdge {
                    callee: d,
                    span: pred.span,
                    provided: vec![],
                    effect_args: Default::default(),
                    specification: None,
                });
            }
            self.members
                .entry(d)
                .or_default()
                .insert(name.into(), method);
            let params = if mode.is_none() {
                let mut info = builtins::info(DefKind::Param, "value", Some(method));
                info.param_mode = Some(ParamMode::Default);
                let p = self.tables.add_def(info);
                self.tables.def_types.insert(p, inner.clone());
                vec![(p, ParamMode::Default, inner.clone())]
            } else {
                vec![]
            };
            self.tables.fn_sigs.insert(
                method,
                FnSig {
                    def: method,
                    is_async: false,
                    generics: generics.clone(),
                    self_mode: mode,
                    params,
                    ret,
                    effects: EffectSet {
                        effects,
                        vars: vec![],
                    },
                    effects_declared: true,
                    uses: vec![],
                    uses_declared: true,
                },
            );
            self.tables.generics.insert(method, generics.clone());
            self.tables.method_receivers.insert(method, nominal.clone());
            self.state(method, ItemState::Complete);
        }
    }

    // @ref LLP 0001.002#81-sharing-discipline — nominal wrappers preserve the inner value's unique owner
    pub fn finish_nominal_modes(&mut self) {
        let mut wrappers = self
            .tables
            .newtype_inners
            .keys()
            .copied()
            .collect::<Vec<_>>();
        wrappers.sort();
        for d in wrappers {
            if self.copyable(&self.tables.newtype_inners[&d]) {
                continue;
            }
            for name in ["new", "try_new", "inner"] {
                let method = self.members[&d][name];
                let sig = self.tables.fn_sigs.get_mut(&method).unwrap();
                if name == "inner" {
                    sig.self_mode = Some(ParamMode::Own);
                } else {
                    sig.params[0].1 = ParamMode::Own;
                    let param = sig.params[0].0;
                    self.tables.defs[param.0 as usize].param_mode = Some(ParamMode::Own);
                }
            }
        }
    }

    pub fn refinement_body(&mut self, d: DefId, pred: &Expr) {
        let inner = self.tables.newtype_inners[&d].clone();
        let mut info = builtins::info(DefKind::Param, "self", Some(d));
        info.param_mode = Some(ParamMode::Default);
        let param = self.tables.add_def(info);
        if !self.immutable_refinement_input(&inner, &mut HashSet::new()) {
            self.error("E_TYPE_MISMATCH", pred.span, "refinement predicate must read immutable value/frozen input and use no mutable object state or capabilities");
        }
        self.tables.def_types.insert(param, inner);
        self.scopes.last_mut().unwrap().insert("self".into(), param);
        self.predicate(pred);
        self.refinement_checks.push((d, pred.span));
    }

    pub fn finish_refinements(&mut self) {
        for (d, span) in self.refinement_checks.clone() {
            let direct = self.direct.get(&d).cloned().unwrap_or_default();
            let mut bad = !direct.effects.is_empty()
                || !direct.vars.is_empty()
                || !self.required.get(&d).is_none_or(Vec::is_empty);
            let mut stack = vec![(d, vec![])];
            let mut seen = HashSet::new();
            while let Some((item, mut ancestors)) = stack.pop() {
                if ancestors.contains(&item) {
                    bad = true;
                    continue;
                }
                if !seen.insert(item) {
                    continue;
                }
                ancestors.push(item);
                bad |= self.non_total.contains(&item);
                for edge in self.calls.get(&item).into_iter().flatten() {
                    if let Some(sig) = self.tables.fn_sigs.get(&edge.callee) {
                        bad |= !sig.effects.effects.is_empty()
                            || !sig.effects.vars.is_empty()
                            || !sig.uses.is_empty()
                            || sig.ret == Ty::Never;
                    }
                    stack.push((edge.callee, ancestors.clone()));
                }
            }
            if bad {
                self.current = Some(d);
                self.error(
                    "E_TYPE_MISMATCH",
                    span,
                    "refinement predicate must be total, effect-free, and use no capabilities",
                );
            }
        }
        self.current = None;
    }

    // @ref LLP 0001.002#12-tests-contracts-and-examples — contracts are asserted, never proved
    pub fn check_contracts(&mut self, d: DefId, f: &FnDecl) {
        if f.requires.is_empty() && f.ensures.is_empty() {
            return;
        }
        self.tables.contracts.insert(
            d,
            Contract {
                requires: f.requires.iter().map(|e| e.id).collect(),
                ensures: f.ensures.iter().map(|e| e.id).collect(),
                olds: vec![],
            },
        );
        self.diags.push(Diagnostic::warning(
            "W_CONTRACT_ASSERTED_NOT_PROVED",
            f.name.span,
            "contract evidence: asserted (runtime checks), not proved",
        ));
        let flow = self.flow.clone();
        // Assertions observe entry/exit bindings; consuming one would invalidate the body or return.
        self.contract_entry_scopes = Some(self.scopes.clone());
        let parameters = self
            .tables
            .defs
            .iter()
            .enumerate()
            .filter(|(_, info)| info.parent == Some(d) && info.kind == DefKind::Param)
            .map(|(index, info)| (index, info.param_mode, info.mutable))
            .collect::<Vec<_>>();
        for (index, _, _) in &parameters {
            self.tables.defs[*index].param_mode = Some(ParamMode::Default);
            self.tables.defs[*index].mutable = false;
        }
        self.contract_context = Some(false);
        for e in &f.requires {
            self.predicate(e);
        }
        self.scopes.push(Default::default());
        let mut info = builtins::info(DefKind::Param, "result", Some(d));
        info.param_mode = Some(ParamMode::Default);
        let result = self.tables.add_def(info);
        self.tables.def_types.insert(result, self.ret.clone());
        self.scopes
            .last_mut()
            .unwrap()
            .insert("result".into(), result);
        self.contract_context = Some(true);
        for e in &f.ensures {
            self.predicate(e);
        }
        self.scopes.pop();
        for (index, mode, mutable) in parameters {
            self.tables.defs[index].param_mode = mode;
            self.tables.defs[index].mutable = mutable;
        }
        self.contract_context = None;
        self.contract_entry_scopes = None;
        self.flow = flow;
        self.effect(Effect::Trap);
    }

    pub fn contract_snapshot(&mut self, e: &Expr, args: &[Expr]) -> Ty {
        if self.contract_context != Some(true) || self.contract_old {
            self.error(
                "E_TYPE_MISMATCH",
                e.span,
                "old(e) is an entry snapshot allowed only in ensures, without nested old",
            );
        }
        self.arity(1, args.len(), e.span);
        let Some(arg) = args.first() else {
            return Ty::Error;
        };
        let previous = self.contract_old;
        self.contract_old = true;
        // @ref LLP 0001.002#12-tests-contracts-and-examples — snapshots run before postcondition locals or result exist
        let exit_scopes = self
            .contract_entry_scopes
            .clone()
            .map(|entry| std::mem::replace(&mut self.scopes, entry));
        let ty = self.expr(arg, None);
        if let Some(scopes) = exit_scopes {
            self.scopes = scopes;
        }
        self.contract_old = previous;
        if !self.copyable(&ty) {
            self.require_trait(&ty, "Clone", arg.span);
            self.effect(Effect::Alloc);
        }
        if matches!(ty, Ty::View { .. }) {
            self.error(
                "E_TYPE_MISMATCH",
                arg.span,
                "old(e) snapshots require owned copyable or Clone data, not a view",
            );
        }
        if let Some(d) = self.current {
            if let Some(contract) = self.tables.contracts.get_mut(&d) {
                contract.olds.push(e.id);
            }
        }
        // Pilot identifies snapshots by Contract.olds; no unresolved callable is left behind.
        self.record(e.id, &ty);
        ty
    }
}
