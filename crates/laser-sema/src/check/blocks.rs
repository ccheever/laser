use crate::{check::Checker, tables::*, types::*};
use laser_syntax::ast::*;
use std::collections::HashMap;
impl Checker<'_> {
    fn assignment_target(&mut self, target: &Expr) -> Ty {
        // A write may reinitialize this place, but its parents and index operands must be live.
        if let ExprKind::Path(p) = &target.kind {
            let d = self.resolve_value_path(p);
            if let Some(d) = d {
                self.capture_def(d);
            }
            let ty = d
                .and_then(|d| self.tables.def_types.get(&d).cloned())
                .unwrap_or(Ty::Error);
            self.record(target.id, &ty);
            return ty;
        }
        let ty = self.project_base(target);
        if let Some((d, path)) = self.field_place(target) {
            if self.flow.partial_moves.iter().any(|(root, moved)| {
                *root == d && moved.len() < path.len() && path.starts_with(moved)
            }) {
                self.error(
                    "E_USE_AFTER_MOVE",
                    target.span,
                    "assignment requires a live containing place",
                );
            }
        }
        if let ExprKind::Index { base, .. } = &target.kind {
            self.check_partial_use(base);
        }
        ty
    }
    fn replace_place(&mut self, target: &Expr, ty: &Ty) {
        let place = self.field_place(target).or_else(|| {
            if let ExprKind::Index { base, .. } = &target.kind {
                self.field_place(base).map(|(d, mut path)| {
                    path.push("[]".into());
                    (d, path)
                })
            } else {
                None
            }
        });
        let Some((d, path)) = place else {
            return;
        };
        if self.flow.resource_fields.iter().any(|(root, owned)| {
            *root == d && (owned.starts_with(&path) || path.starts_with(owned))
        }) {
            self.error(
                "E_RESOURCE_UNCLOSED",
                target.span,
                "assignment overwrites an unclosed resource",
            );
        }
        if path.is_empty() {
            self.flow.moved.remove(&d);
        }
        self.flow
            .partial_moves
            .retain(|(root, moved)| *root != d || !moved.starts_with(&path));
        self.move_resource_place(d, &path);
        self.register_resource_at(d, ty, path);
    }
    fn allow_statement_await(&mut self, e: &Expr) {
        let e = if let ExprKind::Try(inner) = &e.kind {
            inner
        } else {
            e
        };
        if self.await_barrier == 0 && matches!(e.kind, ExprKind::Await(_)) {
            self.allowed_awaits.insert(e.id);
        }
    }
    pub fn block(&mut self, b: &Block, expected: Option<&Ty>) -> Ty {
        self.block_context(b, expected, false)
    }
    pub fn discard_block(&mut self, b: &Block) -> Ty {
        self.block_context(b, None, true)
    }
    pub fn branch_block(&mut self, b: &Block, expected: Option<&Ty>, discard: bool) -> Ty {
        // @ref LLP 0007#summary — a standalone await in an unused arm is a suspension statement
        let await_statement = b.stmts.last().is_some_and(|s| {
            let StmtKind::Expr(e) = &s.kind else {
                return false;
            };
            let e = if let ExprKind::Try(inner) = &e.kind {
                inner
            } else {
                e
            };
            matches!(e.kind, ExprKind::Await(_))
        });
        if discard && await_statement {
            self.discard_block(b)
        } else {
            let ty = self.block(b, expected);
            if discard {
                if let Some(Stmt {
                    kind: StmtKind::Expr(e),
                    ..
                }) = b.stmts.last()
                {
                    self.discard_result(&ty, e.span);
                }
            }
            ty
        }
    }
    pub fn branch_expr(&mut self, e: &Expr, expected: Option<&Ty>, discard: bool) -> Ty {
        if let ExprKind::Block(b) = &e.kind {
            if discard {
                let ty = self.branch_block(b, expected, true);
                self.record(e.id, &ty);
                self.record_closure_sources(e);
                self.record_callable_sources(e);
                return ty;
            }
        }
        let ty = self.expr(e, expected);
        if discard
            && matches!(
                self.adt_name(&self.infer.resolve(&ty)),
                Some("Option" | "Result")
            )
        {
            self.discard_result(&ty, e.span);
            // Match arms are expressions: a let statement needs an enclosing block.
            if let Some(rewrite) = self.diags.items.last_mut().and_then(|d| d.rewrite.as_mut()) {
                rewrite.edits[0].text = "{ let _ = ".into();
                rewrite.edits.push(laser_core::RewriteEdit {
                    span: laser_core::Span::new(e.span.file, e.span.end, e.span.end),
                    text: " }".into(),
                });
            }
        }
        ty
    }
    fn block_context(&mut self, b: &Block, expected: Option<&Ty>, discard: bool) -> Ty {
        self.scopes.push(HashMap::new());
        let old_block = self.current_block;
        self.current_block = b.id;
        let mut result = Ty::Unit;
        let mut diverged = self.flow.terminated;
        for (n, s) in b.stmts.iter().enumerate() {
            let last = n + 1 == b.stmts.len();
            let retained = self.flow.temporaries.keys().copied().collect();
            result = self.stmt(s, if last { expected } else { None }, last && !discard);
            self.discard_temporaries(&retained, s.span);
            if self.flow.terminated {
                diverged = true;
            }
            self.record(s.id, &result);
            self.record_view_lifetimes(s);
        }
        let scope = self.scopes.pop().unwrap_or_default();
        let cleanups = self.tables.cleanups.get(&b.id).cloned().unwrap_or_default();
        for d in cleanups {
            self.move_resource_place(d, &[]);
        }
        let mut locals = scope.values().copied().collect::<Vec<_>>();
        locals.sort();
        for d in &locals {
            if self.flow.resources.remove(d) {
                self.move_resource_place(*d, &[]);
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
        self.record_block_integer_range(b, &result);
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
                ghost,
                mutable,
                pat,
                ty,
                init,
            } => {
                let want = ty.as_ref().map(|t| self.type_node(t));
                self.allow_statement_await(init);
                let old_ghost = self.ghost_context;
                self.ghost_context |= *ghost;
                let got = if *ghost {
                    self.spec_expression(init, want.as_ref())
                } else {
                    self.expr(init, want.as_ref())
                };
                self.ghost_context = old_ghost;
                if *ghost && !super::specification::ghost_scalar(&got) {
                    self.unsupported(
                        init.span,
                        "ghost let currently requires scalar snapshot data",
                    );
                }
                if !*ghost {
                    self.consume(init, &got);
                }
                let first = self.tables.defs.len();
                self.pattern(pat, &got, *mutable);
                if *ghost {
                    for index in first..self.tables.defs.len() {
                        self.tables.ghost_bindings.insert(DefId(index as u32));
                    }
                }
                self.pattern_access(pat, init);
                self.require_irrefutable(pat, &got);
                let destination = self
                    .tables
                    .res(pat.id)
                    .and_then(|r| if let Res::Def(d) = r { Some(d) } else { None });
                self.check_capture_regions(init, destination);
                if let Some(d) = destination {
                    self.bind_callable(d, init);
                    self.bind_integer_range(d, init.id);
                } else {
                    self.check_callable_erasure(init);
                }
                if let Some(d) = destination {
                    self.bind_closure(d, init);
                }
                Ty::Unit
            }
            StmtKind::Using { name, init } => {
                let ty = self.expr(init, None);
                self.consume(init, &ty);
                if self.must_discharge(&ty) {
                    self.error(
                        "E_RESOURCE_UNCLOSED",
                        init.span,
                        "Unresolved must be resolved, transferred, or accepted",
                    );
                }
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
                        if let Some(caller) = self.current {
                            if !self.async_ok {
                                self.cleanup_checks
                                    .push((caller, close, s.span, self.show(&ty)));
                            }
                            self.calls.entry(caller).or_default().push(super::CallEdge {
                                callee: close,
                                span: s.span,
                                provided: self.provided.clone(),
                                effect_args: HashMap::new(),
                                specification: None,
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
                if self.ghost_context {
                    self.unsupported(s.span, "mutation inside ghost code");
                } else if self.clause_context {
                    self.unsupported(s.span, "mutation inside specification clause");
                }
                let ty = if op.is_none() {
                    self.assignment_target(target)
                } else {
                    self.expr(target, None)
                };
                let rebind = matches!(target.kind, ExprKind::Path(_))
                    && self.place_def(target).is_some_and(|d| {
                        self.tables.def(d).kind == DefKind::Local && self.tables.def(d).mutable
                    });
                // Rebinding changes an alias's permissions, but still conflicts
                // with a record update borrowing the destination's storage.
                self.check_update_place(target);
                if !rebind {
                    self.check_mutable_access(target, &ty);
                }
                let t = self.expr(value, Some(&ty));
                self.consume(value, &t);
                let destination = self.place_def(target);
                self.escape_region(&t, destination, value.span);
                self.check_capture_regions(value, destination);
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
                    self.replace_place(target, &t);
                    if matches!(target.kind, ExprKind::Path(_)) {
                        self.bind_callable(d, value);
                        self.bind_access(d, value);
                    }
                    if matches!(target.kind, ExprKind::Path(_)) {
                        self.bind_closure(d, value);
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
                    self.bind_access(d, &b.value);
                    self.tables.resolutions.insert(b.id, Res::Def(d));
                    self.provided.push(b.name.name.clone());
                }
                let ty = if value_used {
                    self.block(body, expected)
                } else {
                    self.discard_block(body)
                };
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
                let t = if value_used {
                    self.block(body, expected)
                } else {
                    self.discard_block(body)
                };
                if self.contains_region(&t, d) {
                    self.error(
                        "E_REGION_ESCAPE",
                        body.span,
                        format!("value escapes region {} through block result", name.name),
                    );
                }
                if value_used {
                    self.check_region_result(body);
                }
                self.regions.pop();
                self.scopes.pop();
                t
            }
        }
    }
}
