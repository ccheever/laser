//! Statement, block, `with`, `match`, and assignment lowering for `FnElab`.
//!
//! Split out of `elaborate.rs` (Step 0a, `LLP 0017.000 §2`) to stay well under the 1,500-line cap.

use std::collections::{BTreeMap, BTreeSet};

use laser_syntax::{AssignOp, BinOp, Block, CallArg, ElseBranch, Expr, ParamMode, Pattern, Span, Stmt};

use crate::elaborate::FnElab;
use crate::ir::*;
use crate::types::*;

impl<'a, 'b> FnElab<'a, 'b> {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn alloc_local(
        &mut self,
        name: String,
        ty: Ty,
        is_mut: bool,
        is_param: bool,
        is_project: bool,
        mode: ParamMode,
        span: Span,
    ) -> LocalId {
        self.check_operation_shadow(&name, span);
        let id = LocalId(self.locals.len() as u32);
        self.locals.push(LocalDecl {
            id,
            name: name.clone(),
            ty,
            is_mut,
            is_param,
            is_project,
            is_temp: false,
            field_snapshot: false,
            mode,
            span,
        });
        if let Some(top) = self.scopes.last_mut() {
            top.insert(name, Some(id));
        }
        id
    }

    pub(crate) fn fresh_tmp(&mut self, ty: Ty, span: Span) -> LocalId {
        let name = format!("__t{}", self.tmp_counter);
        self.tmp_counter += 1;
        let id = LocalId(self.locals.len() as u32);
        self.locals.push(LocalDecl {
            id,
            name,
            ty,
            is_mut: false,
            is_param: false,
            is_project: false,
            is_temp: true,
            field_snapshot: false,
            mode: ParamMode::In,
            span,
        });
        id
    }

    pub(crate) fn capture_bound(&mut self, value: PureExpr, out: &mut Vec<IrStmt>) -> PureExpr {
        let ty = value.ty();
        let span = value.span();
        let dst = self.fresh_tmp(ty, span);
        out.push(IrStmt::Let { dst, value, span });
        PureExpr::Local(dst, ty, span)
    }

    // @ref LLP 0041#counted-loop-expressions — preserve the existing
    // linear guard for stable bounds. Direct record reads are handled by
    // field_reads after we know which earlier guards can be reused.
    fn capture_end(end: &PureExpr, body: &[IrStmt]) -> bool {
        match end {
            PureExpr::Local(id, ..) | PureExpr::SliceLen { slice: id, .. }
            | PureExpr::ContainerLen { container: id, .. } => {
                let mut changed = false;
                crate::visit_loop_writes(body, &mut |dst| changed |= *id == dst);
                changed
            }
            PureExpr::Int(..) => false,
            PureExpr::FieldGet { base, .. } => !matches!(**base, PureExpr::Local(..)),
            PureExpr::Binary { op: BinOp::Add | BinOp::Sub, lhs, rhs, .. } => {
                matches!(**lhs, PureExpr::FieldGet { .. })
                    || matches!(**rhs, PureExpr::FieldGet { .. })
                    || Self::capture_end(lhs, body)
                    || Self::capture_end(rhs, body)
            }
            _ => true,
        }
    }

    pub(crate) fn lookup(&self, name: &str) -> Option<LocalId> {
        self.binding(name).flatten()
    }

    pub(crate) fn binding(&self, name: &str) -> Option<Option<LocalId>> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).copied())
    }

    pub(crate) fn lower_block(&mut self, block: &Block) -> Vec<IrStmt> {
        self.scopes.push(BTreeMap::new());
        let out = self.lower_scoped_body(block);
        self.scopes.pop();
        out
    }

    fn lower_scoped_body(&mut self, block: &Block) -> Vec<IrStmt> {
        let mut out = Vec::new();
        let mut ends = Vec::new();
        for stmt in &block.stmts {
            self.lower_stmt(stmt, &mut out);
            if self.elab.k_imports {
                ends.push(out.len());
            }
        }
        self.groups.record(&self.locals, &out, ends);
        out
    }

    // @ref LLP 0043.003#commit-point — resolving names and types does not
    // borrow the root. The RHS may edit it before the final leaf store.
    fn nested_store(
        &mut self,
        target: &Expr,
        value: &Expr,
        span: Span,
        out: &mut Vec<IrStmt>,
    ) -> Result<(), String> {
        let mut fields = Vec::new();
        let mut root = target;
        while let Expr::Field { base, field, .. } = root {
            fields.push(field);
            root = base;
        }
        let Expr::Ident(name, _) = root else {
            return Err("nested writes require a local record or edit parameter".into());
        };
        let id = self
            .lookup(name)
            .ok_or_else(|| format!("unknown record binding `{name}`"))?;
        let binding = &self.locals[id.0 as usize];
        if !binding.is_mut
            || binding.is_project
            || (binding.is_param && binding.mode != ParamMode::InOut)
        {
            return Err(format!(
                "nested write requires a var or edit record `{name}`"
            ));
        }
        let mut ty = binding.ty;
        let mut path = Vec::new();
        for field in fields.into_iter().rev() {
            let Ty::Record(rid) = ty else {
                return Err(format!("expected a record before `{field}`"));
            };
            let record = &self.elab.records[rid.0 as usize];
            if record.ownership != OwnershipKind::Copy
                || record.layout_kind != LayoutKind::Default
                || record.size == 0
            {
                return Err(format!(
                    "nested write through `{}` requires an ordinary Copy record",
                    record.name
                ));
            }
            let (index, child) = self
                .find_field(rid, field)
                .ok_or_else(|| format!("no field `{field}` on `{}`", record.name))?;
            path.push((rid, index));
            ty = child;
        }
        if !matches!(ty, Ty::Scalar(_) | Ty::Record(_))
            || self.elab.type_defs().ownership(ty) != OwnershipKind::Copy
        {
            return Err("nested writes require a scalar or Copy record leaf".into());
        }
        let rhs = self.lower_expr_to_pure(value, Some(ty), out);
        let checked = self.check_type(rhs, ty);
        let tmp = self.fresh_tmp(ty, span);
        out.push(IrStmt::Let {
            dst: tmp,
            value: checked,
            span,
        });
        let (record, field_idx) = path.remove(0);
        out.push(IrStmt::FieldAssign {
            base: id,
            record,
            field_idx,
            nested: path,
            value: PureExpr::Local(tmp, ty, span),
            span,
        });
        Ok(())
    }

    fn lower_stmt(&mut self, stmt: &Stmt, out: &mut Vec<IrStmt>) {
        match stmt {
            Stmt::Binding {
                is_mut,
                name,
                ty,
                value,
                span,
            } => {
                let expected = ty
                    .as_ref()
                    .map(|t| self.elab.resolve_binding_type(t, ParamMode::In, true));
                // @ref LLP 0040.002.001#final-bounds-on-the-trial — no whole-array values.
                if let Some(Ty::FixedRows { row, len }) = expected {
                    if !matches!(value, Expr::Call { callee, args, .. }
                        if matches!(callee.as_ref(), Expr::Ident(n, _) if n == "fixed_new") && args.is_empty())
                    {
                        self.elab.err(
                            "LSR0105",
                            *span,
                            "a local record array requires fixed_new()",
                            None,
                        );
                        return;
                    }
                    let dst = self.alloc_local(
                        name.clone(),
                        Ty::FixedRows { row, len },
                        *is_mut,
                        false,
                        false,
                        ParamMode::In,
                        *span,
                    );
                    out.push(IrStmt::Let {
                        dst,
                        value: PureExpr::FixedZero {
                            elem: Ty::Record(row),
                            len,
                            span: *span,
                        },
                        span: *span,
                    });
                    return;
                }
                // Special case: value-returning `with v = expr { ...; give val }`!
                if let Expr::With {
                    binding,
                    expr,
                    body,
                    span: wspan,
                } = value
                {
                    let dst_ty = expected.unwrap_or(Ty::Scalar(ScalarTy::U32));
                    let dst = self.alloc_local(
                        name.clone(),
                        dst_ty,
                        *is_mut,
                        false,
                        false,
                        ParamMode::In,
                        *span,
                    );
                    self.lower_with_block(binding, expr, body, Some(dst), *wspan, out);
                    return;
                }
                // Direct `var a: Arena[T] = arena_new(budget)` / `var p: Pool[T] = pool_new(cap)`
                // constructs directly into the named local (avoiding a double-ownership temp!).
                if let Expr::Call { callee, args, span: cspan } = value {
                    if let Expr::Ident(cname, _) = callee.as_ref() {
                        if self.elab.k_imports && (cname == "arena_new" || cname == "pool_new") && args.len() > 1 {
                            self.elab.err("LSR0106", *span, format!("too many arguments to {cname}"), None);
                        }
                        if cname == "arena_new" {
                            let final_ty = expected.unwrap_or(Ty::ArenaScalar(ScalarTy::U32));
                            let budget = self.storage_limit(args, final_ty, false, *cspan, out);
                            let elem = match final_ty {
                                Ty::Arena(rid) => Ty::Record(rid),
                                Ty::ArenaScalar(sc) => Ty::Scalar(sc),
                                Ty::ArenaHandle(rid) => Ty::Handle(rid),
                                _ => Ty::Scalar(ScalarTy::U32),
                            };
                            let dst = self.alloc_local(
                                name.clone(),
                                final_ty,
                                *is_mut,
                                false,
                                false,
                                ParamMode::In,
                                *span,
                            );
                            out.push(IrStmt::ArenaNew {
                                dst,
                                elem,
                                budget_bytes: budget,
                                span: *span,
                            });
                            return;
                        }
                        if cname == "pool_new" {
                            let final_ty = expected.unwrap_or(Ty::Hole);
                            let cap = self.storage_limit(args, final_ty, true, *cspan, out);
                            let rid = match final_ty {
                                Ty::Pool(r) => r,
                                _ => RecordId(0),
                            };
                            let dst = self.alloc_local(
                                name.clone(),
                                final_ty,
                                *is_mut,
                                false,
                                false,
                                ParamMode::In,
                                *span,
                            );
                            out.push(IrStmt::PoolNew {
                                dst,
                                elem: rid,
                                cap,
                                span: *span,
                            });
                            return;
                        }
                    }
                }
                // @ref LLP 0043.000#first-failure — old K used a let to
                // spell an effect. Reserve its name, never a value slot.
                let pexpr =
                    if self.elab.k_imports && !is_mut && ty.is_none() && Self::direct_call(value) {
                        let Some(result) = self.call_result(value, out) else {
                            self.check_operation_shadow(name, *span);
                            self.scopes.last_mut().unwrap().insert(name.clone(), None);
                            return;
                        };
                        result
                    } else {
                        self.lower_expr_to_pure(value, expected, out)
                    };
                let final_ty = expected.unwrap_or_else(|| pexpr.ty());
                let checked = self.check_type(pexpr, final_ty);
                let dst = self.alloc_local(
                    name.clone(),
                    final_ty,
                    *is_mut,
                    false,
                    false,
                    ParamMode::In,
                    *span,
                );
                out.push(IrStmt::Let {
                    dst,
                    value: checked,
                    span: *span,
                });
            }
            Stmt::Assign {
                target,
                op,
                value,
                span,
            } => {
                match target {
                    Expr::Ident(name, tsp) => {
                        let Some(lid) = self.lookup(name) else {
                            self.elab.err("LSR0102", *tsp, format!("unknown variable `{name}`"), None);
                            return;
                        };
                        let decl = self.locals[lid.0 as usize].clone();
                        if matches!(decl.ty, Ty::FixedRows { .. }) {
                            self.elab.err(
                                "LSR0105",
                                *span,
                                "replace one record array element at a time",
                                None,
                            );
                            return;
                        }
                        if !decl.is_mut {
                            self.elab.err(
                                "LSR0103",
                                *span,
                                format!("cannot assign to immutable `let` binding `{name}`"),
                                Some("Declare with `var` if mutation is intended."),
                            );
                        }
                        let rhs = self.lower_expr_to_pure(value, Some(decl.ty), out);
                        let rhs = self.check_type(rhs, decl.ty);
                        let val = self.apply_assign_op(
                            PureExpr::Local(lid, decl.ty, *tsp),
                            *op,
                            rhs,
                            decl.ty,
                            *span,
                        );
                        out.push(IrStmt::Assign {
                            dst: lid,
                            value: val,
                            span: *span,
                        });
                    }
                    Expr::Field { base, field, .. } => {
                        if let Expr::Ident(bname, bsp) = base.as_ref() {
                            if let Some(bid) = self.lookup(bname) {
                                let bty = self.locals[bid.0 as usize].ty;
                                let rid_opt = match bty {
                                    // @ref LLP 0017.000#11-decision-1--sound-inoutout-lowering-ownership-rules-trap-semantics--byte-range-export-disjointness — a borrowed input can be a const pointer.
                                    Ty::Record(_) if !self.locals[bid.0 as usize].is_mut => {
                                        self.elab.err(
                                            "LSR0103",
                                            *span,
                                            format!("cannot assign a field of immutable record `{bname}`"),
                                            Some("Use a mutable local or an inout parameter.".into()),
                                        );
                                        return;
                                    }
                                    Ty::Record(r) => Some(r),
                                    Ty::View { target, mutable: true } => Some(target),
                                    Ty::View { mutable: false, .. } => {
                                        self.elab.err("LSR0103", *span, "cannot mutate through read-only `View`", None);
                                        None
                                    }
                                    _ => None,
                                };
                                if let Some(rid) = rid_opt {
                                    if let Some((fidx, fty)) = self.find_field(rid, field) {
                                        let rhs = self.lower_expr_to_pure(value, Some(fty), out);
                                        let rhs = self.check_type(rhs, fty);
                                        let cur = PureExpr::FieldGet {
                                            base: Box::new(PureExpr::Local(bid, bty, *bsp)),
                                            record: rid,
                                            field_idx: fidx,
                                            ty: fty,
                                            span: *span,
                                        };
                                        let val = self.apply_assign_op(cur, *op, rhs, fty, *span);
                                        out.push(IrStmt::FieldAssign {
                                            nested: Vec::new(),
                                            base: bid,
                                            record: rid,
                                            field_idx: fidx,
                                            value: val,
                                            span: *span,
                                        });
                                        return;
                                    }
                                }
                            }
                        }
                        if self.elab.k_imports
                            && *op == AssignOp::Eq
                            && matches!(base.as_ref(), Expr::Field { .. })
                        {
                            if let Err(message) = self.nested_store(target, value, *span, out) {
                                self.elab.err("LSR0104", target.span(), message, None);
                            }
                            return;
                        }
                        self.elab.err("LSR0104", *span, "invalid assignment target", None);
                    }
                    _ => self.elab.err("LSR0104", *span, "invalid assignment target", None),
                }
            }
            Stmt::Expr { expr, span } => {
                if self.elab.k_imports && Self::direct_call(expr) {
                    if self
                        .call_result(expr, out)
                        .is_some_and(|v| v.ty() != Ty::Hole)
                    {
                        self.elab.err(
                            "LSR0105",
                            *span,
                            "a call statement must return unit",
                            Some("Use the result in an expression or bind it with let."),
                        );
                    }
                    return;
                }
                let value = self.lower_expr_to_pure(expr, None, out);
                // Even a discarded field/ident read must observe use-after-move.
                if matches!(
                    expr,
                    Expr::Ident(..)
                        | Expr::Field { .. }
                        | Expr::Paren(..)
                        | Expr::Binary { .. }
                        | Expr::Unary { .. }
                ) {
                    let dst = self.fresh_tmp(value.ty(), *span);
                    out.push(IrStmt::Let {
                        dst,
                        value,
                        span: *span,
                    });
                }
            }
            Stmt::If {
                cond,
                then_block,
                else_branch,
                span,
            } => {
                let c = self.lower_condition(cond, out);
                let then_body = self.lower_block(then_block);
                let else_body = match else_branch {
                    None => Vec::new(),
                    Some(ElseBranch::Block(b)) => self.lower_block(b),
                    Some(ElseBranch::ElseIf(elif)) => {
                        let mut eb = Vec::new();
                        self.lower_stmt(elif, &mut eb);
                        eb
                    }
                };
                out.push(IrStmt::If {
                    cond: c,
                    then_body,
                    else_body,
                    span: *span,
                });
            }
            Stmt::For {
                var,
                start,
                end,
                invariants,
                body,
                span,
            } => {
                let ty = Ty::Scalar(ScalarTy::U32);
                let mut s = self.lower_expr_to_pure(start, Some(ty), out);
                let mut prelude = Vec::new();
                let mut e = self.lower_expr_to_pure(end, Some(ty), &mut prelude);
                if self.elab.k_imports {
                    s = self.check_type_at(s, ty, || "counted loop start".into());
                    e = self.check_type_at(e, ty, || "counted loop end".into());
                }
                self.scopes.push(BTreeMap::new());
                let iv = self.alloc_local(
                    var.clone(),
                    Ty::Scalar(ScalarTy::U32),
                    false,
                    false,
                    false,
                    ParamMode::In,
                    *span,
                );
                let invs = invariants
                    .iter()
                    .map(|ie| self.lower_predicate(ie, false))
                    .collect();
                let lbody = self.lower_scoped_body(body);
                self.scopes.pop();
                let capture = e.ty() == ty && Self::capture_end(&e, &lbody);
                // A checked start can trap, and a call in the end can change
                // what the start reads. Evaluate them once in source order.
                let simple = matches!(s, PureExpr::Local(..) | PureExpr::SliceLen { .. }
                    | PureExpr::ContainerLen { .. });
                if !matches!(s, PureExpr::Int(..)) && (!prelude.is_empty() || (capture && !simple)) {
                    s = self.capture_bound(s, out);
                }
                out.append(&mut prelude);
                if capture {
                    e = self.capture_bound(e, out);
                }
                out.push(IrStmt::ForCounted {
                    iv,
                    start: s,
                    end: e,
                    invariants: invs,
                    body: lbody,
                    span: *span,
                });
            }
            Stmt::While {
                cond,
                invariants,
                decreases,
                body,
                span,
            } => {
                let mut prelude = Vec::new();
                let mut c = self.lower_condition(cond, &mut prelude);
                let invs = invariants
                    .iter()
                    .map(|ie| self.lower_predicate(ie, false))
                    .collect();
                let dec = decreases.as_ref().map(|d| self.lower_contract_expr(d, false));
                let mut lbody = self.lower_block(body);
                let mut guard_len = 0;
                if !prelude.is_empty() {
                    // @ref LLP 0034.007#short-circuit-guards — evaluate the
                    // guard on every visit, including after continue.
                    let site = cond.span();
                    prelude.push(IrStmt::If {
                        cond: c,
                        then_body: Vec::new(),
                        else_body: vec![IrStmt::Break(site)],
                        span: site,
                    });
                    if !invariants.is_empty() {
                        guard_len = prelude.len();
                    }
                    prelude.append(&mut lbody);
                    lbody = prelude;
                    c = PureExpr::Bool(true, site);
                }
                out.push(IrStmt::While {
                    cond: c,
                    guard_len,
                    invariants: invs,
                    decreases: dec,
                    body: lbody,
                    span: *span,
                });
            }
            Stmt::With {
                binding,
                expr,
                body,
                span,
            } => {
                self.lower_with_block(binding, expr, body, None, *span, out);
            }
            Stmt::Match {
                scrutinee,
                arms,
                span,
            } => {
                let sc = self.lower_expr_to_pure(scrutinee, None, out);
                if sc.ty().is_int() {
                    // Integer/byte `match` -> `IrStmt::SwitchInt` (`LLP 0015.000 §2`), rejecting
                    // duplicate case values across literals, `|` alts, and named `const` aliases!
                    let mut seen_vals = BTreeSet::<i128>::new();
                    let mut int_arms = Vec::new();
                    let mut default_body: Option<Vec<IrStmt>> = None;
                    for arm in arms {
                        if matches!(arm.pattern, Pattern::Wildcard(_)) {
                            if default_body.is_some() {
                                self.elab.err(
                                    "LSR0115",
                                    arm.span,
                                    "duplicate `_` wildcard arm in integer `match`",
                                    None,
                                );
                            }
                            default_body = Some(self.lower_block(&arm.body));
                        } else {
                            let mut vals = Vec::new();
                            self.collect_int_pat_values(&arm.pattern, sc.ty(), &mut vals);
                            for &v in &vals {
                                // @ref LLP 0041.004#falsification — a C switch converts each
                                // case to the scrutinee's promoted type. Avoid matching zero
                                // on a 32-bit target for a case written as 4294967296.
                                if let Ty::Scalar(t) = sc.ty() {
                                    if t.bounds().is_some_and(|(lo, hi)| !(lo..=hi).contains(&v)) {
                                        self.elab.err("LSR0105", arm.span,
                                            format!("case {v} is outside the matched integer range"), None);
                                    }
                                }
                                if !seen_vals.insert(v) {
                                    self.elab.err(
                                        "LSR0115",
                                        arm.span,
                                        format!("duplicate integer `match` case value `{v}`"),
                                        Some("Each integer case value must appear at most once.".into()),
                                    );
                                }
                            }
                            let abody = self.lower_block(&arm.body);
                            int_arms.push(IrIntArm {
                                values: vals,
                                body: abody,
                                span: arm.span,
                            });
                        }
                    }
                    if default_body.is_none() {
                        self.elab.err(
                            "LSR0116",
                            *span,
                            "integer `match` must include an exhaustive `_ => { ... }` arm",
                            None,
                        );
                    }
                    out.push(IrStmt::SwitchInt {
                        scrutinee: sc,
                        arms: int_arms,
                        default: default_body.unwrap_or_default(),
                        span: *span,
                    });
                    return;
                }
                let sid = match sc.ty() {
                    Ty::Sum(s) => s,
                    _ => {
                        self.elab.err("LSR0105", *span, "expected a sum or integer to match", None);
                        return;
                    }
                };
                let mut ir_arms = Vec::new();
                for arm in arms {
                    self.scopes.push(BTreeMap::new());
                    let (vidx, bindings) = self.lower_pattern(&arm.pattern, sid, arm.span);
                    let abody = self.lower_scoped_body(&arm.body);
                    self.scopes.pop();
                    ir_arms.push(IrMatchArm {
                        variant: vidx,
                        bindings,
                        body: abody,
                        span: arm.span,
                    });
                }
                self.check_patterns(sid, &ir_arms, *span);
                out.push(IrStmt::Match {
                    scrutinee: sc,
                    sum: sid,
                    arms: ir_arms,
                    span: *span,
                });
            }
            Stmt::Return { value, span } => {
                if value.is_none() && self.ret_ty != Ty::Scalar(ScalarTy::Unit) {
                    self.elab.err("LSR0105", *span, "return requires a result value", None);
                }
                let v = value
                    .as_ref()
                    .map(|e| {
                        let pe = self.lower_expr_to_pure(e, Some(self.ret_ty), out);
                        self.check_type(pe, self.ret_ty)
                    });
                out.push(IrStmt::Return { value: v, span: *span });
            }
            Stmt::Give { value, span } => {
                let v = self.lower_expr_to_pure(value, None, out);
                out.push(IrStmt::Give { value: v, span: *span });
            }
            Stmt::Fail { value, span } => {
                let v = self.lower_expr_to_pure(value, None, out);
                out.push(IrStmt::Fail { value: v, span: *span });
            }
            Stmt::Tailcall { callee, args, span } => {
                let callee_id = self.elab.fn_by_name.get(callee).copied();
                if self.elab.k_imports && callee_id.is_none() {
                    self.elab.err("LSR0102", *span, format!("unknown K tail call `{callee}`"), None);
                }
                let mut lowered_args = Vec::new();
                if let Some(cid) = callee_id {
                    self.check_named_arg_rule(callee, cid, args, *span);
                    let sig_params = self.elab.fn_sigs[cid.0 as usize].params.clone();
                    for (i, a) in args.iter().enumerate() {
                        let exp = sig_params.get(i).map(|p| p.2);
                        let mode = a.mode.or_else(|| sig_params.get(i).map(|p| p.1)).unwrap_or(ParamMode::In);
                        let pe = self.lower_expr_to_pure(&a.value, exp, out);
                        lowered_args.push((mode, self.check_arg(pe, callee, sig_params.get(i))));
                    }
                } else {
                    for a in args {
                        let pe = self.lower_expr_to_pure(&a.value, None, out);
                        lowered_args.push((a.mode.unwrap_or(ParamMode::In), pe));
                    }
                }
                out.push(IrStmt::Tailcall {
                    callee_name: callee.clone(),
                    callee_id,
                    args: lowered_args,
                    span: *span,
                });
            }
            Stmt::Break(sp) => out.push(IrStmt::Break(*sp)),
            Stmt::Continue(sp) => out.push(IrStmt::Continue(*sp)),
            Stmt::Error(_) => {}
        }
    }

    fn lower_with_block(
        &mut self,
        binding: &str,
        expr: &Expr,
        body: &Block,
        out_dst: Option<LocalId>,
        span: Span,
        out: &mut Vec<IrStmt>,
    ) {
        // Unwrap optional `try` around projection call (`with node = try node_view(inout pool, h)`).
        let (is_try, inner) = match expr {
            Expr::Try { expr: e, .. } => (true, e.as_ref()),
            other => (false, other),
        };
        let mut root_id = LocalId(0);
        let mut mutable = true;
        let mut view_ty = Ty::Hole;
        let mut init_call = None;

        if let Expr::Call { callee, args, span: csp } = inner {
            match callee.as_ref() {
                Expr::Field { base, field, .. } if field == "writable" => {
                    if let Expr::Ident(rname, _) = base.as_ref() {
                        if let Some(rid) = self.lookup(rname) {
                            root_id = rid;
                            if let Ty::FrameBuffer(elem) = self.locals[rid.0 as usize].ty {
                                view_ty = Ty::Slice { elem, writable: true };
                            }
                        }
                    }
                }
                Expr::Ident(fname, _) => {
                    if let Some(&cid) = self.elab.fn_by_name.get(fname) {
                        let sig_ret = self.elab.fn_sigs[cid.0 as usize].ret_ty;
                        let sig_params = self.elab.fn_sigs[cid.0 as usize].params.clone();
                        view_ty = sig_ret;
                        mutable = matches!(sig_ret, Ty::View { mutable: true, .. } | Ty::Slice { writable: true, .. });
                        let mut cargs = Vec::new();
                        for (i, a) in args.iter().enumerate() {
                            let exp = sig_params.get(i).map(|p| p.2);
                            let pe = self.lower_expr_to_pure(&a.value, exp, out);
                            if sig_params.get(i).is_some_and(|p| p.3) {
                                if let PureExpr::Local(lid, _, _) = pe {
                                    root_id = lid;
                                }
                            }
                            cargs.push((a.mode.unwrap_or(ParamMode::In), self.check_arg(pe, fname, sig_params.get(i))));
                        }
                        self.scopes.push(BTreeMap::new());
                        let bid = self.alloc_local(
                            binding.to_string(),
                            view_ty,
                            mutable,
                            false,
                            false,
                            if mutable { ParamMode::InOut } else { ParamMode::In },
                            span,
                        );
                        init_call = Some(Box::new(IrStmt::Call {
                            dst: Some(bid),
                            callee: cid,
                            args: cargs,
                            is_try,
                            on_err_drops: Vec::new(),
                            requires_unchecked: false,
                            site_id: 0,
                            span: *csp,
                        }));
                        let mut wbody = Vec::new();
                        for bs in &body.stmts {
                            self.lower_stmt(bs, &mut wbody);
                        }
                        self.scopes.pop();
                        out.push(IrStmt::WithLock {
                            root: root_id,
                            mutable,
                            binding: bid,
                            init_call,
                            out_dst,
                            body: wbody,
                            span,
                        });
                        return;
                    }
                }
                _ => {}
            }
        }

        if self.elab.k_imports && view_ty == Ty::Hole {
            self.elab.err("LSR0107", span, "unresolved K view source", None);
            return;
        }
        self.scopes.push(BTreeMap::new());
        let bid = self.alloc_local(
            binding.to_string(),
            view_ty,
            mutable,
            false,
            false,
            if mutable { ParamMode::InOut } else { ParamMode::In },
            span,
        );
        let mut wbody = Vec::new();
        for bs in &body.stmts {
            self.lower_stmt(bs, &mut wbody);
        }
        self.scopes.pop();
        out.push(IrStmt::WithLock {
            root: root_id,
            mutable,
            binding: bid,
            init_call,
            out_dst,
            body: wbody,
            span,
        });
    }

    fn lower_pattern(
        &mut self,
        pat: &Pattern,
        sid: SumId,
        arm_span: Span,
    ) -> (Option<u32>, Vec<LocalId>) {
        match pat {
            Pattern::Wildcard(_) => (None, Vec::new()),
            Pattern::Variant {
                enum_name,
                variant,
                bindings,
                span,
            } => {
                let mut vidx = None;
                let mut ftypes = Vec::new();
                if let Some(sdef) = self.elab.sums.get(sid.0 as usize) {
                    if let Some(vdef) = sdef
                        .variants
                        .iter()
                        .find(|v| sdef.name == *enum_name && v.name == *variant)
                    {
                        vidx = Some(vdef.tag);
                        ftypes = vdef.fields.iter().map(|(_, t)| *t).collect();
                    }
                }
                if vidx.is_none() {
                    self.elab.err(
                        "LSR0106",
                        *span,
                        format!("invalid variant `{enum_name}.{variant}` for this match"),
                        None,
                    );
                } else if self.elab.k_imports && bindings.len() != ftypes.len() {
                    self.elab.err(
                        "LSR0106",
                        *span,
                        format!(
                            "expected {} binding(s) for {enum_name}.{variant}",
                            ftypes.len()
                        ),
                        None,
                    );
                } else if bindings.len() > ftypes.len()
                    || ftypes[bindings.len()..]
                        .iter()
                        .any(|&ty| self.elab.type_defs().ownership(ty) != OwnershipKind::Copy)
                {
                    self.elab.err(
                        "LSR1005",
                        *span,
                        "match arm must bind every owned payload",
                        None,
                    );
                }
                let mut lids = Vec::new();
                for (i, b) in bindings.iter().enumerate() {
                    let bty = ftypes.get(i).copied().unwrap_or(Ty::Hole);
                    if (b == "_" && self.elab.type_defs().ownership(bty) != OwnershipKind::Copy)
                        || (b != "_" && bindings[..i].contains(b))
                    {
                        self.elab.err(
                            "LSR1005",
                            *span,
                            "owned and named pattern bindings must be distinct and visible",
                            None,
                        );
                    }
                    let lid = self.alloc_local(
                        b.clone(),
                        bty,
                        false,
                        false,
                        false,
                        ParamMode::In,
                        *span,
                    );
                    lids.push(lid);
                }
                (vidx, lids)
            }
            _ => {
                self.elab.err(
                    "LSR0106",
                    arm_span,
                    "expected a sum variant or wildcard",
                    None,
                );
                (None, Vec::new())
            }
        }
    }

    fn apply_assign_op(
        &mut self,
        lhs: PureExpr,
        op: AssignOp,
        rhs: PureExpr,
        ty: Ty,
        span: Span,
    ) -> PureExpr {
        let bin = match op {
            AssignOp::Eq => return rhs,
            AssignOp::PlusEq => BinOp::Add,
            AssignOp::MinusEq => BinOp::Sub,
            AssignOp::PlusPctEq => BinOp::WrapAdd,
            AssignOp::MinusPctEq => BinOp::WrapSub,
        };
        self.check_k_operator(bin, lhs.ty(), rhs.ty(), span);
        PureExpr::Binary {
            op: bin,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
            ty,
            unchecked: false,
            site_id: 0,
            span,
        }
    }

    pub(crate) fn check_arg(
        &mut self,
        expr: PureExpr,
        callee: &str,
        param: Option<&(String, ParamMode, Ty, bool)>,
    ) -> PureExpr {
        let Some((name, mode, ty, _)) = param else {
            return expr; // Arity error has already been reported.
        };
        let arg = self.check_type_at(expr, *ty, || format!("argument `{name}` of `{callee}`"));
        // @ref LLP 0041#writeback-for-edit-arguments — a mutable slice
        // writes through its descriptor. A value needs a writable local
        // that both Pilot and the native call will update on success.
        if self.elab.k_imports
            && matches!(mode, ParamMode::InOut | ParamMode::Out)
            && !matches!(ty, Ty::Slice { writable: true, .. } | Ty::RowEdit(_))
            && !matches!(arg, PureExpr::ErrorWrap { .. } | PureExpr::Hole { .. })
        {
            let writable = match &arg {
                PureExpr::Local(id, ..) => {
                    let local = &self.locals[id.0 as usize];
                    local.is_mut && !local.is_temp
                }
                _ => false,
            };
            if !writable {
                self.elab.err(
                    "LSR1003",
                    arg.span(),
                    format!("edit argument `{name}` of `{callee}` needs a writable variable"),
                    Some("Use a var or edit parameter. To change a field, edit a local copy and assign it back after the call."),
                );
            }
        }
        arg
    }

    pub(crate) fn check_type(&mut self, expr: PureExpr, expected: Ty) -> PureExpr {
        self.check_type_at(expr, expected, || "type mismatch".into())
    }

    // @ref LLP 0041.006#rules-for-the-storage-trial — never silently narrow
    // a byte budget to zero (unlimited) or a slot count to a smaller pool.
    pub(crate) fn storage_limit(
        &mut self,
        args: &[CallArg],
        owner: Ty,
        pool: bool,
        span: Span,
        out: &mut Vec<IrStmt>,
    ) -> PureExpr {
        let u32_ty = Ty::Scalar(ScalarTy::U32);
        if self.elab.k_imports {
            if pool && !matches!(owner, Ty::Pool(_)) {
                self.elab.err(
                    "LSR0105",
                    span,
                    "pool_new needs a Pool[T] destination",
                    None,
                );
            } else if !pool
                && !matches!(
                    owner,
                    Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_)
                )
            {
                self.elab.err(
                    "LSR0105",
                    span,
                    "arena_new needs an Arena[T] destination",
                    None,
                );
            }
        }
        let Some(arg) = args.first() else {
            return PureExpr::Int(if pool { 64 } else { 0 }, u32_ty, span);
        };
        let value = self.lower_expr_to_pure(&arg.value, Some(u32_ty), out);
        if !self.elab.k_imports {
            return value;
        }
        if !matches!(arg.mode, None | Some(ParamMode::In)) {
            self.elab.err(
                "LSR0106",
                arg.span,
                "container size is an input",
                None,
            );
        }
        self.check_type_at(value, u32_ty, || {
            if pool {
                "pool capacity".into()
            } else {
                "arena byte budget".into()
            }
        })
    }

    pub(crate) fn check_type_at(
        &mut self,
        expr: PureExpr,
        expected: Ty,
        context: impl FnOnce() -> String,
    ) -> PureExpr {
        let actual = expr.ty();
        if expected == actual
            || (expected.consistent_with(actual)
                && self.elab.type_defs().ownership(expected) == OwnershipKind::Copy
                && self.elab.type_defs().ownership(actual) == OwnershipKind::Copy)
        {
            return expr;
        }
        let sp = expr.span();
        let defs = self.elab.type_defs();
        self.elab.err(
            "LSR0105",
            sp,
            format!("{}: expected `{}`, found `{}`", context(), defs.spelling(expected), defs.spelling(actual)),
            None,
        );
        PureExpr::ErrorWrap {
            inner: Box::new(expr),
            expected,
            actual,
            span: sp,
        }
    }

    pub(crate) fn check_call_signature(
        &mut self,
        callee: &str,
        params: &[(String, ParamMode, Ty, bool)],
        requires_named_args: bool,
        args: &[CallArg],
        span: Span,
    ) -> bool {
        let mut valid = true;
        if args.len() != params.len() {
            let sig_str = params
                .iter()
                .map(|(n, m, t, _)| {
                    let mode = match m {
                        ParamMode::In => "",
                        ParamMode::Out => "out ",
                        ParamMode::InOut => "inout ",
                        ParamMode::Move => "move ",
                    };
                    format!("{mode}{n}: {}", self.elab.type_defs().spelling(*t))
                })
                .collect::<Vec<_>>()
                .join(", ");
            valid = false;
            self.elab.err(
                "LSR0106",
                span,
                format!(
                    "call to `{callee}` has {} argument(s), expected {}",
                    args.len(),
                    params.len()
                ),
                Some(&format!("Expected signature: `{callee}({sig_str})`")),
            );
        }
        for (i, a) in args.iter().enumerate() {
            let Some((en, emode, _, _)) = params.get(i) else {
                break;
            };
            // Check parameter mode compatibility (`inout`/`out`/`move` must match!).
            if *emode == ParamMode::Move && a.mode.is_none() {
                valid = false;
                self.elab.err(
                    "LSR0107",
                    a.span,
                    format!("parameter `{en}` of `{callee}` requires explicit `move`"),
                    None,
                );
            }
            if let Some(got_mode) = a.mode {
                if got_mode != *emode {
                    // @ref LLP 0043.008#existing-rule — K shares the type,
                    // never the edit permission, with a preceding parameter.
                    let advice = if self.elab.k_imports
                        && *emode == ParamMode::In
                        && got_mode == ParamMode::InOut
                    {
                        format!(
                            "Pass `{en}` without edit. If it must be written, declare `edit {en}` in `{callee}`. Each parameter needs its own edit."
                        )
                    } else {
                        format!("Pass parameter `{en}` using `{emode:?}` mode.")
                    };
                    valid = false;
                    self.elab.err(
                        "LSR0107",
                        a.span,
                        format!(
                            "parameter mode mismatch for `{en}` of `{callee}`: passed `{got_mode:?}`, expected `{emode:?}`"
                        ),
                        Some(&advice),
                    );
                }
            }
            match &a.label {
                None if requires_named_args => {
                    valid = false;
                    self.elab.err(
                        "LSR0108",
                        a.span,
                        format!(
                            "call to `{callee}` requires named arguments (>=4 params or adjacent same-type params; missing `{en}:`)"
                        ),
                        Some("Use `param: value` or punned `param:` shorthand."),
                    );
                }
                Some(got) if got != en => {
                    valid = false;
                    self.elab.err(
                        "LSR0109",
                        a.span,
                        format!(
                            "named argument `{got}:` does not match parameter `{en}` of `{callee}` (possible swapped arguments!)"
                        ),
                        None,
                    );
                }
                _ => {}
            }
        }
        valid
    }

    pub(crate) fn check_named_arg_rule(&mut self, callee: &str, cid: FnId, args: &[CallArg], span: Span) {
        let params = self.elab.fn_sigs[cid.0 as usize].params.clone();
        let req = self.elab.fn_sigs[cid.0 as usize].requires_named_args;
        self.check_call_signature(callee, &params, req, args, span);
    }

    pub(crate) fn find_field(&self, rid: RecordId, name: &str) -> Option<(u32, Ty)> {
        self.elab.records[rid.0 as usize]
            .fields
            .iter()
            .enumerate()
            .find(|(_, f)| f.name == name)
            .map(|(i, f)| (i as u32, f.ty))
    }

}
