//! Callable identities retain contracts that plain source function types cannot spell.
//! @ref LLP 0001.002#45-functions-closures-and-effects — function handles retain their calling convention
use super::{CallEdge, Checker};
use crate::{builtins, tables::*, types::*};
use laser_core::{NodeId, Span};
use laser_syntax::ast::*;
use std::collections::HashMap;

impl Checker<'_> {
    pub fn function_value(
        &mut self,
        node: NodeId,
        span: Span,
        sig: &FnSig,
        vars: &HashMap<DefId, Ty>,
    ) {
        self.read_capability_transfer(sig.def, span);
        self.record(node, &self.sig_ty(sig));
        let builtin = self.tables.def(sig.def).builtin.as_deref();
        let test_only = builtin
            .filter(|n| *n == "caps.fake" || n.starts_with("trace."))
            .map(str::to_owned);
        if let Some(name) = &test_only {
            self.check_test_callable(name, span);
        }
        if let Some(owner) = self.current {
            self.callable_checks
                .push((owner, sig.def, self.provided.clone(), span));
        }
        let mut type_args = vars
            .iter()
            .map(|(d, t)| (*d, t.clone()))
            .collect::<Vec<_>>();
        type_args.sort_by_key(|(d, _)| *d);
        self.tables.callables.insert(
            node,
            vec![Callable {
                sig: sig.clone(),
                type_args,
                test_only,
            }],
        );
    }
    fn check_test_callable(&mut self, name: &str, span: Span) {
        if self.test {
            return;
        }
        if name == "caps.fake" {
            self.error(
                "E_FORGED_CAPABILITY",
                span,
                "Caps.fake is legal only in a test body",
            );
        } else if let Some(owner) = self.current {
            self.test_probes.push((owner, span, name.into()));
        }
    }
    pub(super) fn function_value_call(
        &mut self,
        e: &Expr,
        callee: NodeId,
        ty: &Ty,
        args: &[Expr],
        expected: Option<&Ty>,
    ) -> Ty {
        let Ty::Fn {
            is_async,
            params,
            ret,
            effects,
            param_modes,
            uses: _,
        } = ty
        else {
            for arg in args {
                self.expr(arg, None);
            }
            if !ty.is_error() {
                self.error(
                    "E_NOT_CALLABLE",
                    e.span,
                    format!("{} is not callable", self.show(ty)),
                );
            }
            return Ty::Error;
        };
        let contracts = self
            .tables
            .callables
            .get(&callee)
            .cloned()
            .unwrap_or_default();
        let first = if let Some(first) = contracts.first() {
            first.clone()
        } else {
            let d =
                self.tables
                    .add_def(builtins::info(DefKind::Fn, "function value", self.current));
            let sig = FnSig {
                def: d,
                is_async: *is_async,
                generics: vec![],
                self_mode: None,
                params: params
                    .iter()
                    .enumerate()
                    .map(|(i, t)| {
                        (
                            d,
                            param_modes.get(i).copied().unwrap_or(ParamMode::Default),
                            t.clone(),
                        )
                    })
                    .collect(),
                ret: *ret.clone(),
                effects: effects.clone(),
                effects_declared: true,
                uses: vec![],
                uses_declared: true,
            };
            self.tables.fn_sigs.insert(d, sig.clone());
            Callable {
                sig,
                type_args: vec![],
                test_only: None,
            }
        };
        for c in contracts.iter().skip(1) {
            if let Some(name) = &c.test_only {
                self.check_test_callable(name, e.span);
            }
            if let Some(owner) = self.current {
                self.calls.entry(owner).or_default().push(CallEdge {
                    callee: c.sig.def,
                    span: e.span,
                    provided: self.provided.clone(),
                    effect_args: HashMap::new(),
                    specification: None,
                });
            }
        }
        // Contracts retain modes and bounds; the joined type governs what every alternative accepts and returns.
        let mut signature = first.sig;
        for ((_, _, ty), joined) in signature.params.iter_mut().zip(params) {
            *ty = joined.clone();
        }
        signature.ret = *ret.clone();
        signature.effects = effects.clone();
        let ty = self.apply_call(
            e,
            &signature,
            &first.type_args.into_iter().collect(),
            None,
            args,
            expected,
        );
        let target = self.specification_target(callee);
        if let Some(edge) = self
            .current
            .and_then(|owner| self.calls.get_mut(&owner))
            .and_then(|edges| {
                edges
                    .iter_mut()
                    .rev()
                    .find(|edge| edge.span == e.span && edge.specification.is_some())
            })
            && let Some(call) = &mut edge.specification
        {
            call.target = target;
        }
        for c in contracts.iter().skip(1) {
            for (generic, ty) in &c.type_args {
                for bound in self.tables.bounds.get(generic).cloned().unwrap_or_default() {
                    self.require_trait(ty, &bound, e.span);
                }
            }
        }
        // Pilot must evaluate the actual handle, especially after a branch join.
        self.tables.resolutions.remove(&e.id);
        ty
    }
    pub fn bind_callable(&mut self, d: DefId, e: &Expr) {
        let contracts = self
            .tables
            .callables
            .get(&e.id)
            .cloned()
            .unwrap_or_default();
        let mut existing = self.callable_bindings.get(&d).cloned().unwrap_or_default();
        // Union at assignments preserves both alternatives of control-flow joins.
        existing.extend(contracts);
        self.validate_callable_join(&existing, e.span);
        existing.dedup_by(|a, b| a.sig.def == b.sig.def && a.type_args == b.type_args);
        if !existing.is_empty() {
            self.callable_bindings.insert(d, existing);
        }
    }
    fn validate_callable_join(&mut self, contracts: &[Callable], span: Span) {
        let Some(first) = contracts.first() else {
            return;
        };
        if contracts.iter().any(|c| {
            c.sig
                .params
                .iter()
                .map(|(_, m, _)| m)
                .ne(first.sig.params.iter().map(|(_, m, _)| m))
        }) {
            self.error(
                "E_TYPE_MISMATCH",
                span,
                "function values have incompatible own/inout parameter modes",
            );
        }
    }
    pub fn record_callable_sources(&mut self, e: &Expr) {
        fn tail(b: &Block) -> Option<NodeId> {
            match &b.stmts.last()?.kind {
                StmtKind::Expr(e) => Some(e.id),
                StmtKind::Region { body, .. } | StmtKind::Provide { body, .. } => tail(body),
                _ => None,
            }
        }
        let nodes = match &e.kind {
            ExprKind::Path(p) => vec![p.id],
            ExprKind::Block(b) => tail(b).into_iter().collect(),
            ExprKind::If { then, else_, .. } => tail(then)
                .into_iter()
                .chain(else_.iter().map(|e| e.id))
                .collect(),
            ExprKind::Match { arms, .. } => arms.iter().map(|a| a.body.id).collect(),
            ExprKind::MethodCall {
                receiver, method, ..
            } if method.name == "clone" => vec![receiver.id],
            _ => vec![],
        };
        let mut contracts = nodes
            .iter()
            .flat_map(|n| self.tables.callables.get(n).cloned().unwrap_or_default())
            .collect::<Vec<_>>();
        if let ExprKind::Path(_) = &e.kind {
            if let Some(d) = self.place_def(e) {
                contracts.extend(self.callable_bindings.get(&d).cloned().unwrap_or_default());
            }
        }
        if !contracts.is_empty() {
            self.validate_callable_join(&contracts, e.span);
            self.tables.callables.insert(e.id, contracts);
        }
    }
    pub fn check_callable_erasure(&mut self, e: &Expr) {
        for c in self
            .tables
            .callables
            .get(&e.id)
            .cloned()
            .unwrap_or_default()
        {
            if let Some(owner) = self.current {
                self.callable_erasures.push((owner, c.sig.def, e.span));
                if !self
                    .callable_bound_checks
                    .iter()
                    .any(|(_, node, other, _)| {
                        *node == e.id
                            && other.sig.def == c.sig.def
                            && other.type_args == c.type_args
                    })
                {
                    self.callable_bound_checks.push((owner, e.id, c, e.span));
                }
            }
        }
    }
    pub fn finish_callable_bounds(&mut self) {
        let current = self.current;
        for (owner, _, contract, span) in std::mem::take(&mut self.callable_bound_checks) {
            self.current = Some(owner);
            for (generic, ty) in contract.type_args {
                for bound in self
                    .tables
                    .bounds
                    .get(&generic)
                    .cloned()
                    .unwrap_or_default()
                {
                    self.require_trait(&ty, &bound, span);
                }
            }
        }
        self.current = current;
    }
    pub fn finish_callable_contracts(&mut self) {
        for (owner, callee, provided, span) in self.callable_checks.clone() {
            self.current = Some(owner);
            let uses = self
                .tables
                .fn_sigs
                .get(&callee)
                .map(|s| s.uses.clone())
                .unwrap_or_default();
            for cap in uses {
                if !provided.contains(&cap) {
                    self.error("E_CAPABILITY_NOT_PROVIDED", span, format!("function value requires capability {cap}; provide it lexically or declare uses {cap}"));
                }
            }
        }
        self.callable_erasures
            .sort_by_key(|(a, b, s)| (*a, *b, s.file.0, s.start, s.end));
        self.callable_erasures.dedup();
        for (owner, callee, span) in self.callable_erasures.clone() {
            if self
                .tables
                .fn_sigs
                .get(&callee)
                .is_some_and(|s| !s.uses.is_empty())
            {
                self.current = Some(owner);
                self.error("E_TYPE_MISMATCH", span, "plain fn type cannot erase a uses contract; wrap the call in a closure capturing the provided capability");
            }
        }
        for contracts in self.tables.callables.values_mut() {
            for c in contracts {
                if let Some(sig) = self.tables.fn_sigs.get(&c.sig.def) {
                    c.sig.effects = sig.effects.clone();
                    c.sig.uses = sig.uses.clone();
                }
            }
        }
    }
}
