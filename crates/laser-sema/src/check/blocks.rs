use crate::{check::Checker, tables::*, types::*};
use laser_syntax::ast::*;
use std::collections::HashMap;
impl Checker<'_> {
    fn allow_statement_await(&mut self, e: &Expr) {
        let e = if let ExprKind::Try(inner) = &e.kind {
            inner
        } else {
            e
        };
        if matches!(e.kind, ExprKind::Await(_)) {
            self.allowed_awaits.insert(e.id);
        }
    }
    pub fn block(&mut self, b: &Block, expected: Option<&Ty>) -> Ty {
        let discard = expected == Some(&Ty::Unit);
        self.scopes.push(HashMap::new());
        let old_block = self.current_block;
        self.current_block = b.id;
        let mut result = Ty::Unit;
        let mut diverged = self.flow.terminated;
        for (n, s) in b.stmts.iter().enumerate() {
            let last = n + 1 == b.stmts.len();
            result = self.stmt(s, if last { expected } else { None }, last && !discard);
            if self.flow.terminated {
                diverged = true;
            }
            self.record(s.id, &result);
        }
        let scope = self.scopes.pop().unwrap_or_default();
        let cleanups = self.tables.cleanups.get(&b.id).cloned().unwrap_or_default();
        for d in cleanups {
            self.flow.resources.remove(&d);
        }
        let mut locals = scope.values().copied().collect::<Vec<_>>();
        locals.sort();
        for d in &locals {
            if self.flow.resources.remove(d) {
                self.error("E_RESOURCE_UNCLOSED",b.span,format!("resource {} must be closed, returned, consumed by own, or bound with using",self.tables.def(*d).name));
            }
        }
        self.current_block = old_block;
        if diverged {
            result = Ty::Never;
        } else if discard {
            result = Ty::Unit;
        }
        self.record(b.id, &result);
        result
    }
    fn stmt(&mut self, s: &Stmt, expected: Option<&Ty>, value_used: bool) -> Ty {
        match &s.kind {
            StmtKind::Expr(e) => {
                self.allow_statement_await(e);
                let t = if value_used {
                    self.expr(e, expected)
                } else {
                    self.discard_expr(e)
                };
                if value_used {
                    self.consume(e, &t);
                }
                t
            }
            StmtKind::Let {
                mutable,
                pat,
                ty,
                init,
            } => {
                let want = ty.as_ref().map(|t| self.type_node(t));
                self.allow_statement_await(init);
                let got = self.expr(init, want.as_ref());
                self.consume(init, &got);
                self.pattern(pat, &got, *mutable);
                if let (Some(n), Some(Res::Def(d))) =
                    (self.closure_origin(init), self.tables.res(pat.id))
                {
                    self.closure_origins.insert(d, n);
                }
                Ty::Unit
            }
            StmtKind::Using { name, init } => {
                let ty = self.expr(init, None);
                self.consume(init, &ty);
                if !self.resource(&ty) && !ty.is_error() {
                    self.error(
                        "E_TYPE_MISMATCH",
                        init.span,
                        format!("using requires a resource, found {}", self.show(&ty)),
                    );
                }
                if let Ty::Adt { def, .. } = &ty {
                    if let Some(close) = self.members.get(def).and_then(|m| m.get("close")).copied()
                    {
                        if !self.async_ok
                            && self
                                .tables
                                .fn_sigs
                                .get(&close)
                                .is_some_and(|s| s.is_async || s.effects.contains(Effect::Async))
                        {
                            self.error(
                                "E_AWAIT_OUTSIDE_ASYNC",
                                s.span,
                                format!(
                                    "using {} requires async cleanup for resource {}",
                                    name.name,
                                    self.show(&ty)
                                ),
                            );
                        }
                        if let Some(caller) = self.current {
                            self.calls.entry(caller).or_default().push(super::CallEdge {
                                callee: close,
                                span: s.span,
                                provided: self.provided.clone(),
                                effect_args: HashMap::new(),
                            });
                        }
                    }
                }
                let d = self.bind(name, DefKind::Local, ty, false, None);
                self.tables
                    .cleanups
                    .entry(self.current_block)
                    .or_default()
                    .push(d);
                Ty::Unit
            }
            StmtKind::Assign { target, op, value } => {
                if op.is_none() {
                    if let ExprKind::Path(p) = &target.kind {
                        if p.segments.len() == 1 {
                            if let Some(d) = self.lookup(&p.segments[0].name.name) {
                                self.flow.moved.remove(&d);
                            }
                        }
                    }
                }
                let ty = self.expr(target, None);
                self.mutable_place(target, &ty);
                let t = self.expr(value, Some(&ty));
                self.consume(value, &t);
                let destination = self.place_def(target);
                self.escape_region(&t, destination, value.span);
                if matches!(target.kind, ExprKind::Field { .. } | ExprKind::Index { .. }) {
                    self.storable(&t, value.span, false);
                    self.escape_closure(value);
                }
                if op.is_some() {
                    if !super::numeric(&ty) && !ty.is_error() {
                        self.error(
                            "E_TYPE_MISMATCH",
                            s.span,
                            format!(
                                "compound assignment requires numeric primitive, found {}",
                                self.show(&ty)
                            ),
                        );
                    }
                    self.effect(Effect::Trap);
                }
                if let Some(d) = destination {
                    if matches!(target.kind, ExprKind::Path(_)) && self.flow.resources.contains(&d)
                    {
                        self.error(
                            "E_RESOURCE_UNCLOSED",
                            target.span,
                            "assignment overwrites an unclosed resource",
                        );
                    }
                    self.flow.moved.remove(&d);
                    if self.accountable(&t) {
                        self.flow.resources.insert(d);
                    }
                    if let Some(origin) = self.closure_origin(value) {
                        self.closure_origins.insert(d, origin);
                    }
                }
                Ty::Unit
            }
            StmtKind::Assert { cond, message } => {
                self.expr(cond, Some(&Ty::Bool));
                if let Some(e) = message {
                    self.expr(e, Some(&Ty::Str));
                }
                self.effect(Effect::Trap);
                Ty::Unit
            }
            StmtKind::Provide { bindings, body } => {
                self.scopes.push(HashMap::new());
                let old = self.provided.len();
                for b in bindings {
                    let ty = self.expr(&b.value, None);
                    if !self.capability(&ty) && !ty.is_error() {
                        self.error(
                            "E_TYPE_MISMATCH",
                            b.span,
                            format!("provide expects a capability, found {}", self.show(&ty)),
                        );
                    }
                    if let Some(want) = self.capability_name(&b.name.name) {
                        self.expect(&ty, &want, b.span);
                    }
                    let d = self.bind(&b.name, DefKind::Provided, ty, false, None);
                    self.tables.resolutions.insert(b.id, Res::Def(d));
                    self.provided.push(b.name.name.clone());
                }
                let ty = self.block(
                    body,
                    if value_used {
                        expected
                    } else {
                        Some(&Ty::Unit)
                    },
                );
                self.provided.truncate(old);
                self.scopes.pop();
                ty
            }
            StmtKind::Region { name, body } => {
                self.scopes.push(HashMap::new());
                let d = self.bind(
                    name,
                    DefKind::Region,
                    self.builtin_ty("Region", vec![]),
                    false,
                    None,
                );
                self.regions.push(d);
                let t = self.block(
                    body,
                    if value_used {
                        expected
                    } else {
                        Some(&Ty::Unit)
                    },
                );
                if self.contains_region(&t, d) {
                    self.error(
                        "E_REGION_ESCAPE",
                        body.span,
                        format!("value escapes region {} through block result", name.name),
                    );
                }
                self.regions.pop();
                self.scopes.pop();
                t
            }
        }
    }
}
