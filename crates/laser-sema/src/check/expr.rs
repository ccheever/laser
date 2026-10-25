use crate::{
    check::{Checker, Loop, numeric},
    infer::substitute,
    tables::*,
    types::*,
};
use laser_core::{NodeId, Span};
use laser_syntax::ast::*;
use std::collections::HashMap;
impl Checker<'_> {
    pub fn expr(&mut self, e: &Expr, expected: Option<&Ty>) -> Ty {
        self.expr_context(e, expected, false)
    }
    pub fn discard_expr(&mut self, e: &Expr) -> Ty {
        self.expr_context(e, None, true)
    }
    fn expr_context(&mut self, e: &Expr, expected: Option<&Ty>, discard: bool) -> Ty {
        if !self.infer.work() {
            return Ty::Error;
        }
        if self.predicate_owner.is_some() && self.predicate_owner == self.current {
            match &e.kind {
                ExprKind::Return(_) => self.error(
                    "E_TYPE_MISMATCH",
                    e.span,
                    "return cannot exit a predicate; produce a Boolean value",
                ),
                ExprKind::Try(_) => self.error(
                    "E_INVALID_TRY",
                    e.span,
                    "? cannot propagate out of a predicate",
                ),
                _ => {}
            }
        }
        if matches!(
            e.kind,
            ExprKind::For { .. } | ExprKind::While { .. } | ExprKind::Loop { .. }
        ) {
            if let Some(d) = self.current {
                self.non_total.insert(d);
            }
        }
        let projecting = std::mem::take(&mut self.projecting);
        let barrier = self.await_barrier;
        // A nested statement cannot suspend while its enclosing expression retains operands.
        if !matches!(
            e.kind,
            ExprKind::Block(_)
                | ExprKind::If { .. }
                | ExprKind::Match { .. }
                | ExprKind::For { .. }
                | ExprKind::While { .. }
                | ExprKind::Loop { .. }
                | ExprKind::Try(_)
                | ExprKind::Await(_)
                | ExprKind::Async(_)
                | ExprKind::Closure { .. }
        ) {
            self.await_barrier += 1;
        }
        let expected = expected.map(|t| self.infer.resolve(t));
        let ty = match &e.kind {
            ExprKind::RecordUpdate { base, fields } => {
                self.record_update(e, base, fields, expected.as_ref())
            }
            ExprKind::Lit(l) => self.literal(l, expected.as_ref(), e.span),
            ExprKind::Path(p) => {
                self.projecting = projecting;
                let ty = self.path_value(p);
                self.projecting = false;
                ty
            }
            ExprKind::Template(parts) => {
                for p in parts {
                    if let TemplatePart::Expr(e) = p {
                        let t = self.expr(e, None);
                        self.require_trait(&t, "Display", e.span);
                    }
                }
                self.effect(Effect::Alloc);
                Ty::Str
            }
            ExprKind::Tuple(es) => {
                let ts = if let Some(Ty::Tuple(ts)) = &expected {
                    ts.clone()
                } else {
                    vec![]
                };
                let ts = es
                    .iter()
                    .enumerate()
                    .map(|(i, e)| {
                        let t = self.expr(e, ts.get(i));
                        self.consume(e, &t);
                        self.storable(&super::calls::strip_region(&t), e.span, false);
                        self.escape_closure(e);
                        t
                    })
                    .collect::<Vec<_>>();
                if ts.is_empty() {
                    Ty::Unit
                } else {
                    Ty::Tuple(ts)
                }
            }
            ExprKind::List(es) => {
                let elem = match &expected {
                    Some(Ty::Adt { args, .. })
                        if self.adt_name(expected.as_ref().unwrap_or(&Ty::Error))
                            == Some("List") =>
                    {
                        args.first().cloned().unwrap_or_else(|| self.infer.fresh())
                    }
                    Some(Ty::View { elem, .. }) => (*elem.clone()).clone(),
                    _ => self.infer.fresh(),
                };
                for e in es {
                    let t = self.expr(e, Some(&elem));
                    self.consume(e, &t);
                    self.storable(&t, e.span, false);
                    self.escape_closure(e);
                }
                self.effect(Effect::Alloc);
                self.builtin_ty("List", vec![self.infer.resolve(&elem)])
            }
            ExprKind::Field { base, name } => {
                let t = self.project_base(base);
                if !projecting {
                    self.check_partial_use(e);
                }
                self.field(&t, &name.name, name.span)
            }
            ExprKind::Index { base, index } => {
                let t = self.project_base(base);
                if !projecting {
                    self.check_partial_use(e);
                }
                let (key, value) = match &t {
                    Ty::Adt { args, .. }
                        if matches!(self.adt_name(&t), Some("Map" | "HashMap")) =>
                    {
                        let key = args.first().cloned().unwrap_or(Ty::Error);
                        if self.adt_name(&t) == Some("Map") {
                            self.require_trait(&key, "Ord", index.span);
                        } else {
                            self.require_trait(&key, "Hash", index.span);
                            self.require_trait(&key, "Eq", index.span);
                        }
                        (key, args.get(1).cloned().unwrap_or(Ty::Error))
                    }
                    Ty::Adt { args, .. } if self.adt_name(&t) == Some("List") => (
                        Ty::Int(IntKind::Size),
                        args.first().cloned().unwrap_or(Ty::Error),
                    ),
                    Ty::View { elem, .. } => (Ty::Int(IntKind::Size), *elem.clone()),
                    Ty::Bytes => (Ty::Int(IntKind::Size), Ty::Int(IntKind::U8)),
                    Ty::Error => (Ty::Error, Ty::Error),
                    _ => {
                        self.error(
                            "E_TYPE_MISMATCH",
                            base.span,
                            format!(
                                "expected indexable List, Map, HashMap, bytes, or view; found {}",
                                self.show(&t)
                            ),
                        );
                        (Ty::Error, Ty::Error)
                    }
                };
                self.effect(Effect::Trap);
                if matches!(index.kind, ExprKind::Range { .. })
                    && !matches!(self.adt_name(&t), Some("Map" | "HashMap"))
                {
                    let range = self.builtin_ty("Range", vec![key]);
                    self.expr(index, Some(&range));
                    let requested_mutable =
                        matches!(expected, Some(Ty::View { mutable: true, .. }));
                    // LANE-STUB: Pilot must evaluate range initializers as slices;
                    // G7's List range currently traps E_TYPE_MISMATCH before push.
                    let writable_buffer = self.adt_name(&t) == Some("List")
                        || matches!(t, Ty::View { mutable: true, .. });
                    let mutable = requested_mutable && writable_buffer;
                    if requested_mutable {
                        self.mutable_place(base, &t);
                        if !writable_buffer {
                            self.error("E_ASSIGN_IMMUTABLE", base.span, "a mutable range requires a mutable List or mutable view; bytes and shared-read views are immutable");
                        }
                    }
                    Ty::View {
                        mutable,
                        elem: Box::new(value),
                    }
                } else {
                    self.expr(index, Some(&key));
                    value
                }
            }
            ExprKind::Call { callee, args } => self.call(e, callee, args, expected.as_ref()),
            ExprKind::MethodCall {
                receiver,
                method,
                turbofish,
                args,
            } => self.method_call(e, receiver, method, turbofish, args, expected.as_ref()),
            ExprKind::Record { path, fields } => self.record_expr(path, fields, expected.as_ref()),
            ExprKind::Unary { op, expr } => {
                // @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — Pilot admits boolean and integer complement
                let want = expected.clone();
                let t = if *op == UnOp::Neg && matches!(expr.kind, ExprKind::Lit(Lit::Int(_))) {
                    let ExprKind::Lit(Lit::Int(n)) = expr.kind else {
                        unreachable!()
                    };
                    let k = match want {
                        Some(Ty::Int(k)) => k,
                        _ => IntKind::I53,
                    };
                    if !k.is_signed() || n > k.range().0.unsigned_abs() {
                        self.error(
                            "E_TYPE_MISMATCH",
                            e.span,
                            format!("negative integer literal -{n} is outside {}", k.name()),
                        );
                    }
                    let t = Ty::Int(k);
                    self.record(expr.id, &t);
                    t
                } else {
                    self.expr(expr, want.as_ref())
                };
                if *op == UnOp::Neg && !numeric(&t) && !t.is_error() {
                    self.error(
                        "E_TYPE_MISMATCH",
                        e.span,
                        format!("expected numeric primitive, found {}", self.show(&t)),
                    );
                }
                if *op == UnOp::Not && !matches!(t, Ty::Bool | Ty::Int(_)) && !t.is_error() {
                    self.error(
                        "E_TYPE_MISMATCH",
                        e.span,
                        "expected bool or integer operand",
                    );
                }
                if *op == UnOp::Neg || (*op == UnOp::Not && matches!(t, Ty::Int(_))) {
                    self.effect(Effect::Trap);
                }
                t
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let boolean = matches!(op, BinOp::And | BinOp::Or);
                let compare = matches!(
                    op,
                    BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge
                );
                let want = if boolean {
                    Some(Ty::Bool)
                } else if !compare {
                    expected.clone()
                } else {
                    None
                };
                let (a, b) = if boolean {
                    let a = self.expr(lhs, Some(&Ty::Bool));
                    let skipped = self.flow.clone();
                    let b = self.expr(rhs, Some(&Ty::Bool));
                    self.flow = self.merge_flow(&skipped, &self.flow);
                    (a, b)
                } else if matches!(op, BinOp::Shl | BinOp::Shr) {
                    let a = self.expr(lhs, want.as_ref());
                    let b = self.expr(rhs, None);
                    if !matches!(b, Ty::Int(_) | Ty::Error) {
                        self.error(
                            "E_TYPE_MISMATCH",
                            rhs.span,
                            "shift count must be an integer",
                        );
                    }
                    (a, b)
                } else {
                    self.numeric_pair(lhs, rhs, want.as_ref())
                };
                let t = if a.is_error() || b.is_error() {
                    Ty::Error
                } else {
                    a.clone()
                };
                if compare {
                    if !matches!(a, Ty::Float(_)) {
                        self.require_trait(
                            &a,
                            if matches!(op, BinOp::Eq | BinOp::Ne) {
                                "Eq"
                            } else {
                                "Ord"
                            },
                            e.span,
                        );
                    }
                    Ty::Bool
                } else if boolean {
                    Ty::Bool
                } else {
                    if !numeric(&a) && !a.is_error() {
                        self.error(
                            "E_TYPE_MISMATCH",
                            e.span,
                            format!("expected numeric primitive, found {}", self.show(&a)),
                        );
                    }
                    if matches!(
                        op,
                        BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor | BinOp::Shl | BinOp::Shr
                    ) && !matches!(a, Ty::Int(_) | Ty::Error)
                    {
                        self.error(
                            "E_TYPE_MISMATCH",
                            e.span,
                            format!("expected integer, found {}", self.show(&a)),
                        );
                    }
                    self.effect(Effect::Trap);
                    t
                }
            }
            ExprKind::Range { lo, hi, .. } => {
                let hint = expected.as_ref().and_then(|t| {
                    if self.adt_name(t) == Some("Range") {
                        if let Ty::Adt { args, .. } = t {
                            return args.first();
                        }
                    }
                    None
                });
                let (a, _) = self.numeric_pair(lo, hi, hint);
                if !matches!(a, Ty::Int(_) | Ty::Error) {
                    self.error(
                        "E_TYPE_MISMATCH",
                        e.span,
                        format!("expected integer range, found {}", self.show(&a)),
                    );
                }
                self.builtin_ty("Range", vec![a])
            }
            ExprKind::Try(value) => {
                let t = self.expr(value, None);
                self.consume(value, &t);
                self.contract_exit();
                let continuing = self.flow.clone();
                self.check_live_resources(e.span);
                self.flow = continuing;
                let name = self.adt_name(&t).map(str::to_string);
                if matches!(name.as_deref(), Some("Option" | "Result"))
                    && name.as_deref() == self.adt_name(&self.ret)
                {
                    if let Ty::Adt { args, .. } = &t {
                        if name.as_deref() == Some("Result") {
                            if let Ty::Adt { args: rets, .. } = &self.ret {
                                if let (Some(a), Some(b)) = (args.get(1), rets.get(1)) {
                                    let b = b.clone();
                                    self.try_convert(e.id, a, &b, e.span);
                                }
                            }
                        }
                        args.first().cloned().unwrap_or(Ty::Error)
                    } else {
                        Ty::Error
                    }
                } else {
                    self.error("E_INVALID_TRY",e.span,format!("? requires the same Option or Result return family; operand {}, return {}",self.show(&t),self.show(&self.ret)));
                    Ty::Error
                }
            }
            ExprKind::Cast { expr, ty } => {
                let a = self.expr(expr, None);
                let b = self.type_node(ty);
                let safe = a == b && numeric(&a)
                    || match (&a, &b) {
                        (Ty::Int(a), Ty::Int(b)) => {
                            let (lo, hi) = self.integer_range(expr.id).unwrap_or_else(|| a.range());
                            lo >= b.range().0 && hi <= b.range().1
                        }
                        (Ty::Float(FloatKind::F32), Ty::Float(FloatKind::F64)) => true,
                        _ => false,
                    };
                if a.is_error() || b.is_error() {
                    Ty::Error
                } else if safe {
                    b
                } else {
                    let repair = if matches!(b, Ty::Int(_)) {
                        format!("; use {}.try_from(x)", self.show(&b))
                    } else {
                        String::new()
                    };
                    self.error(
                        "E_TYPE_MISMATCH",
                        e.span,
                        format!(
                            "as may fail converting {} to {}{repair}",
                            self.show(&a),
                            self.show(&b)
                        ),
                    );
                    if matches!(b, Ty::Int(_)) {
                        let name = self.show(&b);
                        if let Some(d) = self.diags.items.last_mut() {
                            d.rewrite = Some(laser_core::Rewrite {
                                edits: vec![
                                    laser_core::RewriteEdit {
                                        span: Span::new(e.span.file, e.span.start, expr.span.start),
                                        text: format!("{name}.try_from("),
                                    },
                                    laser_core::RewriteEdit {
                                        span: Span::new(e.span.file, expr.span.end, e.span.end),
                                        text: ")".into(),
                                    },
                                ],
                                explains: "handle the Option returned by a checked conversion"
                                    .into(),
                            });
                        }
                    }
                    Ty::Error
                }
            }
            ExprKind::Block(b) => {
                if discard {
                    self.discard_block(b)
                } else {
                    self.block(b, expected.as_ref())
                }
            }
            ExprKind::If { cond, then, else_ } => {
                self.expr(cond, Some(&Ty::Bool));
                let initial = self.flow.clone();
                let unit = Ty::Unit;
                let want = if else_.is_none() {
                    Some(&unit)
                } else {
                    expected.as_ref()
                };
                let a = if else_.is_none() {
                    self.discard_block(then)
                } else {
                    self.branch_block(then, want, discard)
                };
                let left = self.flow.clone();
                self.flow = initial;
                let b = else_
                    .as_ref()
                    .map(|e| self.branch_expr(e, want, discard))
                    .unwrap_or(Ty::Unit);
                let right = self.flow.clone();
                self.flow = self.merge_flow(&left, &right);
                if else_.is_none() {
                    Ty::Unit
                } else {
                    let joined = self.join_types(&a, &b, e.span);
                    if discard && joined != Ty::Never {
                        if self.accountable(&joined) {
                            self.error(
                                "E_RESOURCE_UNCLOSED",
                                e.span,
                                "discarded if result owns a resource",
                            );
                        }
                        Ty::Unit
                    } else {
                        joined
                    }
                }
            }
            ExprKind::Match { scrutinee, arms } => {
                self.match_expr(scrutinee, arms, expected.as_ref(), e.span, discard)
            }
            ExprKind::For {
                label,
                pat,
                iter,
                spec,
                body,
            } => {
                let t = self.expr(iter, None);
                // @ref LLP 0001.002#81-sharing-discipline — iteration reads immutable payload elements
                let iterable = match &t {
                    Ty::Adt { args, .. } if self.adt_name(&t) == Some("Frozen") => args
                        .first()
                        .filter(|t| self.adt_name(t) == Some("List"))
                        .unwrap_or(&t),
                    _ => &t,
                };
                let elem = match iterable {
                    Ty::Adt { args, .. }
                        if matches!(
                            self.adt_name(iterable),
                            Some("List" | "Set" | "HashSet" | "Range")
                        ) =>
                    {
                        args.first().cloned().unwrap_or(Ty::Error)
                    }
                    Ty::Adt { args, .. }
                        if matches!(self.adt_name(&t), Some("Map" | "HashMap")) =>
                    {
                        Ty::Tuple(args.clone())
                    }
                    Ty::Bytes => Ty::Int(IntKind::U8),
                    Ty::View { elem, .. } => *elem.clone(),
                    _ => {
                        self.error(
                            "E_TYPE_MISMATCH",
                            iter.span,
                            format!("expected iterable, found {}", self.show(&t)),
                        );
                        Ty::Error
                    }
                };
                self.scopes.push(HashMap::new());
                // Iteration borrows its collection; an element cannot duplicate an accountable owner.
                let old_view = self.pattern_view;
                self.pattern_view = true;
                self.pattern(pat, &elem, false);
                self.pattern_access(pat, iter);
                self.pattern_view = old_view;
                self.require_irrefutable(pat, &elem);
                let reads = self.check_loop_spec(spec);
                self.loop_body(e.id, label, body, Some(&Ty::Unit), false, reads);
                self.scopes.pop();
                Ty::Unit
            }
            ExprKind::While {
                label,
                cond,
                spec,
                body,
            } => {
                let reads = self.check_loop_spec(spec);
                // A condition jump targets an enclosing loop, but also leaves
                // this while and evaluates its invariants before propagating.
                let pending = self.loops.last_mut().map(|lp| {
                    let len = lp.clause_reads.len();
                    lp.clause_reads.extend(reads.clone());
                    len
                });
                self.expr(cond, Some(&Ty::Bool));
                if let Some(len) = pending {
                    self.loops.last_mut().unwrap().clause_reads.truncate(len);
                }
                if !self.flow.terminated {
                    self.check_loop_clause_exit(&reads);
                }
                self.loop_body(e.id, label, body, Some(&Ty::Unit), false, reads);
                Ty::Unit
            }
            ExprKind::Loop { label, body } => {
                self.loop_body(e.id, label, body, expected.as_ref(), true, vec![])
            }
            ExprKind::Closure { params, body } => self.closure(e, params, body, expected.as_ref()),
            ExprKind::Async(b) => self.async_block(e, b),
            ExprKind::Await(value) => {
                // @ref LLP 0007#summary — Pilot keeps no temporary values across a baton exchange
                if !self.allowed_awaits.contains(&e.id) {
                    self.unsupported(e.span, "await-in-expression");
                }
                if !self.async_ok {
                    self.error(
                        "E_AWAIT_OUTSIDE_ASYNC",
                        e.span,
                        "await requires async fn, async block, or test",
                    );
                }
                if self.scopes.iter().flat_map(|s| s.values()).any(|d| {
                    self.flow.result_views.contains(d)
                        && self
                            .last_name_uses
                            .get(&self.tables.def(*d).name)
                            .is_some_and(|end| *end > e.span.end)
                        && !self.flow.moved.contains(d)
                }) {
                    self.error("E_VIEW_ACROSS_AWAIT",e.span,"a borrowed view result is live across await; use it before suspension or copy");
                }
                if self.scopes.iter().flat_map(|s| s.values()).any(|d| {
                    if self.flow.result_views.contains(d) {
                        return false;
                    }
                    self.tables.def_types.get(d).is_some_and(|t| {
                        matches!(t, Ty::View { .. })
                            || (self.tables.def(*d).param_mode == Some(ParamMode::Default)
                                && !self.copyable(t))
                    }) && !self.flow.moved.contains(d)
                }) {
                    self.unsupported(e.span, "view-across-await");
                }
                let t = self.expr(value, None);
                self.consume(value, &t);
                self.latent_call(value);
                self.escape_live_closures(e.span);
                self.effect(Effect::Async);
                if let Ty::Adt { args, .. } = &t {
                    if self.adt_name(&t) == Some("Future") {
                        args.first().cloned().unwrap_or(Ty::Error)
                    } else {
                        self.error(
                            "E_TYPE_MISMATCH",
                            e.span,
                            format!("expected Future<T>, found {}", self.show(&t)),
                        );
                        Ty::Error
                    }
                } else {
                    if !t.is_error() {
                        self.error(
                            "E_TYPE_MISMATCH",
                            e.span,
                            format!("expected Future<T>, found {}", self.show(&t)),
                        );
                    }
                    Ty::Error
                }
            }
            ExprKind::Unsafe(b) => {
                self.unsupported(e.span, "unsafe");
                self.block(b, None);
                Ty::Error
            }
            ExprKind::Return(value) => {
                let ret = self.ret.clone();
                let ty = value
                    .as_ref()
                    .map(|v| {
                        let t = self.expr(v, Some(&ret));
                        self.check_view_return(v);
                        self.consume(v, &t);
                        self.escape_region(&t, None, v.span);
                        self.escape_closure(v);
                        t
                    })
                    .unwrap_or(Ty::Unit);
                self.expect(&ty, &ret, e.span);
                self.contract_exit();
                self.check_live_resources(e.span);
                self.flow.terminated = true;
                Ty::Never
            }
            ExprKind::Break { label, value } => {
                let target = self.loop_target(label.as_ref(), e.span);
                let want = target.and_then(|i| self.loops[i].expected.clone());
                let t = value
                    .as_ref()
                    .map(|v| {
                        let t = self.expr(v, want.as_ref());
                        self.consume(v, &t);
                        if let Some(n) = target {
                            let destination = self.loops[n].destination;
                            self.escape_region(&t, Some(destination), v.span);
                            self.check_capture_regions(v, Some(destination));
                            self.loops[n].values.push(v.id);
                        }
                        t
                    })
                    .unwrap_or(Ty::Unit);
                if let Some(n) = target {
                    self.check_loop_jump_clauses(n);
                    let previous = self.loops[n].ty.clone();
                    self.loops[n].ty = self.join_types(&previous, &t, e.span);
                    self.loops[n].has_break = true;
                    self.loops[n].exits.push(self.flow.clone());
                }
                self.flow.terminated = true;
                Ty::Never
            }
            ExprKind::Continue { label } => {
                if let Some(n) = self.loop_target(label.as_ref(), e.span) {
                    self.check_loop_jump_clauses(n);
                }
                self.flow.terminated = true;
                Ty::Never
            }
        };
        if let (Some(Ty::Fn { effects, .. }), Some(owner)) = (&expected, self.current) {
            if effects.vars.is_empty() {
                self.effect_checks
                    .push((e.id, effects.clone(), owner, e.span));
            }
        }
        let ty = if let Some(want) = &expected {
            self.expect(&ty, want, e.span)
        } else {
            ty
        };
        let capture_names = self.capture_names(e);
        if !capture_names.is_empty() {
            if let Some(d) = self
                .diags
                .items
                .last_mut()
                .filter(|d| d.code == "E_CAPTURE_AUTHORITY" && d.span == e.span)
            {
                d.message = format!("capture {}: {}", capture_names.join(", "), d.message);
            }
        }
        if let ExprKind::Path(path) = &e.kind {
            if let Some(res) = self.tables.res(path.id) {
                self.tables.resolutions.insert(e.id, res);
            }
        }
        self.record(e.id, &ty);
        self.record_access(e, &ty);
        self.record_integer_range(e, &ty);
        if self.accountable(&ty) && self.place_def(e).is_none() {
            self.flow.temporaries.insert(e.id, ty.clone());
        }
        self.record_closure_sources(e);
        self.record_callable_sources(e);
        if matches!(expected, Some(Ty::Fn { .. })) {
            self.check_callable_erasure(e);
        }
        self.await_barrier = barrier;
        if discard {
            self.discard_result(&ty, e.span);
        }
        ty
    }
    fn numeric_pair(&mut self, lhs: &Expr, rhs: &Expr, expected: Option<&Ty>) -> (Ty, Ty) {
        if literal_number(lhs) && !literal_number(rhs) && !expected.is_some_and(super::numeric) {
            let b = self.expr(rhs, None);
            let a = self.expr(lhs, Some(&b));
            (a, b)
        } else {
            let a = self.expr(lhs, expected);
            let b = self.expr(rhs, Some(&a));
            (a, b)
        }
    }
    pub fn literal(&mut self, l: &Lit, expected: Option<&Ty>, span: Span) -> Ty {
        match l {
            Lit::Int(n) => {
                let k = if let Some(Ty::Int(k)) = expected {
                    *k
                } else {
                    IntKind::I53
                };
                if *n > k.range().1 as u128 {
                    self.error(
                        "E_TYPE_MISMATCH",
                        span,
                        format!("integer literal {n} is outside {}", k.name()),
                    );
                }
                Ty::Int(k)
            }
            Lit::Float(_) => {
                if let Some(Ty::Float(k)) = expected {
                    Ty::Float(*k)
                } else {
                    Ty::Float(FloatKind::F64)
                }
            }
            Lit::Str(_) => Ty::Str,
            Lit::Bytes(_) => Ty::Bytes,
            Lit::Bool(_) => Ty::Bool,
            Lit::Unit => Ty::Unit,
        }
    }
    pub fn path_value(&mut self, p: &Path) -> Ty {
        let Some(d) = self.resolve_value_path(p) else {
            return Ty::Error;
        };
        if !self.ghost_context && self.tables.ghost_bindings.contains(&d) {
            self.unsupported(p.span, "ghost binding used by runtime code");
        }
        self.use_def(d, p.span);
        self.initialize_borrowed_callback(d);
        match self.tables.def(d).kind {
            DefKind::Fn => {
                let (vars, sig) = self.instantiate(d, p);
                self.function_value(p.id, p.span, &sig, &vars);
                self.sig_ty(&sig)
            }
            DefKind::Variant => {
                let parent = self.tables.def(d).parent.unwrap_or(d);
                let (ty, vars) = self.instantiate_adt(parent, p, None);
                let fields = self.tables.fields.get(&d).cloned().unwrap_or_default();
                if fields.is_empty() {
                    ty
                } else {
                    Ty::Fn {
                        is_async: false,
                        params: fields.iter().map(|(_, t)| substitute(t, &vars)).collect(),
                        ret: Box::new(ty),
                        effects: EffectSet::empty(),
                        param_modes: vec![],
                        uses: None,
                    }
                }
            }
            DefKind::Record
            | DefKind::Enum
            | DefKind::Builtin
            | DefKind::Resource
            | DefKind::Newtype
            | DefKind::Refinement => {
                self.error(
                    "E_NOT_CALLABLE",
                    p.span,
                    format!("{} is a type, not a value", self.tables.def(d).name),
                );
                Ty::Error
            }
            _ => self.tables.def_types.get(&d).cloned().unwrap_or(Ty::Error),
        }
    }
    pub fn field(&mut self, ty: &Ty, name: &str, span: Span) -> Ty {
        let ty = self.infer.resolve(ty);
        if let Ty::Region { inner, region } = &ty {
            let inner = self.field(inner, name, span);
            return Ty::Region {
                inner: Box::new(inner),
                region: *region,
            };
        }
        if let Ty::Tuple(ts) = &ty {
            if let Ok(n) = name.parse::<usize>() {
                if let Some(t) = ts.get(n) {
                    return t.clone();
                }
            }
        }
        if let Ty::Adt { def, args } = &ty {
            if let Some((_, t)) = self
                .tables
                .fields
                .get(def)
                .into_iter()
                .flatten()
                .find(|(n, _)| n == name)
            {
                let vars = self
                    .tables
                    .generics
                    .get(def)
                    .into_iter()
                    .flatten()
                    .copied()
                    .zip(args.iter().cloned())
                    .collect();
                return substitute(t, &vars);
            }
        }
        if !ty.is_error() {
            self.error(
                "E_UNKNOWN_FIELD",
                span,
                format!("{} has no field {name}", self.show(&ty)),
            );
        }
        Ty::Error
    }
    fn loop_body(
        &mut self,
        node: NodeId,
        label: &Option<Ident>,
        body: &Block,
        expected: Option<&Ty>,
        unconditional: bool,
        clause_reads: Vec<(DefId, Vec<String>, Span)>,
    ) -> Ty {
        let ty = Ty::Never;
        let def = label
            .as_ref()
            .map(|n| self.bind(n, DefKind::Label, Ty::Unit, false, None));
        let destination = self.tables.add_def(crate::builtins::info(
            DefKind::Label,
            "loop result",
            self.current,
        ));
        let mut destination_regions = self.regions.clone();
        destination_regions.extend(
            self.scopes
                .iter()
                .flat_map(|scope| scope.values())
                .filter(|d| {
                    self.tables.def(**d).kind == DefKind::Param
                        && self
                            .tables
                            .def_types
                            .get(d)
                            .is_some_and(|ty| self.adt_name(ty) == Some("Region"))
                })
                .copied(),
        );
        self.local_regions.insert(destination, destination_regions);
        self.loops.push(Loop {
            destination,
            clause_reads: clause_reads.clone(),
            expected: expected.cloned(),
            values: vec![],
            exits: vec![],
            label: label.as_ref().map(|l| l.name.clone()),
            def,
            ty: ty.clone(),
            has_break: false,
        });
        let initial = self.flow.clone();
        self.discard_block(body);
        if !self.flow.terminated {
            self.check_loop_clause_exit(&clause_reads);
        }
        let mut after = self.flow.clone();
        after.terminated = initial.terminated;
        self.flow = self.merge_flow(&initial, &after);
        self.flow.terminated = initial.terminated;
        if let Some(lp) = self.loops.pop() {
            if lp.has_break {
                let mut sources = lp
                    .values
                    .iter()
                    .flat_map(|n| {
                        if self.tables.closures.contains_key(n) {
                            vec![*n]
                        } else {
                            self.closure_sources.get(n).cloned().unwrap_or_default()
                        }
                    })
                    .collect::<Vec<_>>();
                sources.sort();
                sources.dedup();
                if !sources.is_empty() {
                    self.closure_sources.insert(node, sources);
                }
                let contracts = lp
                    .values
                    .iter()
                    .flat_map(|n| self.tables.callables.get(n).cloned().unwrap_or_default())
                    .collect::<Vec<_>>();
                if !contracts.is_empty() {
                    self.tables.callables.insert(node, contracts);
                }
                let exits = lp.exits.into_iter().reduce(|a, b| self.merge_flow(&a, &b));
                if let Some(exits) = exits {
                    self.flow = if unconditional {
                        exits
                    } else {
                        self.merge_flow(&self.flow, &exits)
                    };
                }
                self.infer.resolve(&lp.ty)
            } else if unconditional {
                self.flow.terminated = true;
                Ty::Never
            } else {
                Ty::Unit
            }
        } else {
            Ty::Error
        }
    }
    fn loop_target(&mut self, label: Option<&Ident>, span: Span) -> Option<usize> {
        let n = if let Some(label) = label {
            self.loops
                .iter()
                .rposition(|l| l.label.as_ref() == Some(&label.name))
        } else {
            self.loops.len().checked_sub(1)
        };
        if let Some(n) = n {
            if let (Some(label), Some(d)) = (label, self.loops[n].def) {
                self.tables.resolutions.insert(label.id, Res::Def(d));
            }
        } else {
            self.error(
                "E_BREAK_OUTSIDE_LOOP",
                span,
                "break/continue has no matching enclosing loop",
            );
        }
        n
    }
}

fn literal_number(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Lit(Lit::Int(_) | Lit::Float(_)) => true,
        ExprKind::Unary {
            expr,
            op: UnOp::Neg,
        } => literal_number(expr),
        _ => false,
    }
}
