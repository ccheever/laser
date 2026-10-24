use super::{
    EvalResult, Evaluator, Flow,
    program::{path_name, type_name},
};
use crate::{
    builtins,
    fault::Trap,
    heap::{FutureKind, Payload},
    numbers,
    place::{Projection, ReservationKind},
    value::*,
};
use laser_sema::{Ty, types::IntKind};
use laser_syntax::ast::*;
use std::sync::Arc;

impl Evaluator<'_> {
    pub(crate) fn expr(&mut self, expr: &Expr) -> EvalResult {
        if self.cx.world().coverage_enabled {
            self.cx.world_mut().executed_sites.insert(expr.span);
        }
        // @ref LLP 0007#pilot-call-representation--2026-10-23 — P57 skips only bookkeeping with no observable work
        let node = self.program.node(expr.id);
        let special_call = if node.method.is_some() {
            node.generic_call || node.schema_call
        } else if let ExprKind::Call { callee, .. } = &expr.kind {
            let callee = self.program.node(callee.id);
            callee.generic_call || callee.schema_call
        } else {
            false
        };
        if self.captures.is_empty()
            && !special_call
            && node.view_return.is_none()
            && node.view_loan.is_none()
            && !node.temporary_view
        {
            let result = if matches!(&expr.kind, ExprKind::Path(p) if p.segments.len() == 1)
                && let Some(place) = self.path_binding_ref(expr).cloned()
            {
                if node.moving {
                    self.cx
                        .world()
                        .check_write(&place, true)
                        .and_then(|()| self.cx.world_mut().heap.take(&place))
                        .map_err(Flow::from)
                } else {
                    self.cx.world().read(&place).map_err(Flow::from)
                }
            } else {
                self.expr_inner(expr)
            };
            self.record_performed(expr.span, &result);
            return result.map_err(|flow| match flow {
                Flow::Trap(mut t) => {
                    if t.span.is_empty() {
                        t.span = expr.span;
                    }
                    Flow::Trap(t)
                }
                other => other,
            });
        }
        self.begin_capture_expression();
        let saved_types = self.enter_call_types(expr);
        let generic = self.schema_call_type(expr);
        let has_generic = generic.is_some();
        if let Some(ty) = generic {
            self.schema_types.push(ty);
        }
        let mut result = self.expr_inner(expr);
        if let Some(def) = self.program.node(expr.id).view_return {
            result = match result {
                Ok(value) => self.result_view(def, value),
                Err(Flow::Return(value)) => self
                    .result_view(def, value)
                    .map_or_else(Err, |value| Err(Flow::Return(value))),
                other => other,
            };
        }
        if let Some(loan) = self.program.node(expr.id).view_loan.as_ref() {
            let mode = loan.mode;
            let mutable = matches!(
                self.program.ty(expr.id),
                Some(Ty::View { mutable: true, .. })
            );
            result = result.and_then(|value| self.view_result_mode(value, mode, mutable));
        }
        if has_generic {
            self.schema_types.pop();
        }
        if let Some(saved_types) = saved_types {
            self.type_args = saved_types;
        }
        if let Ok(value) = &result {
            if self.program.node(expr.id).temporary_view {
                if let Some(temporaries) = self.temporary_views.last_mut() {
                    temporaries.insert(expr.id, value.clone());
                }
            }
        }
        self.capture_expression(expr, result.as_ref().ok());
        self.record_performed(expr.span, &result);
        result.map_err(|flow| match flow {
            Flow::Trap(mut t) => {
                if t.span.is_empty() {
                    t.span = expr.span;
                }
                Flow::Trap(t)
            }
            other => other,
        })
    }
    pub(super) fn record_performed(&mut self, span: laser_core::Span, result: &EvalResult) {
        // Shutdown disconnects a parked task without returning the world. Its
        // resulting error unwinds evaluation but performs no source operation.
        let Some(world) = self.cx.world.as_mut() else {
            return;
        };
        // A child control-flow exit or child trap does not perform its parent operation.
        if world.coverage_enabled
            && (result.is_ok()
                || matches!(result, Err(Flow::Trap(t)) if t.span.is_empty() || t.span == span))
        {
            world.performed_sites.insert(span);
        }
    }
    fn record_back_edge(&mut self, body: &Block) {
        if self.cx.world().coverage_enabled {
            self.cx.world_mut().loop_back_edges.insert(body.span);
        }
    }
    fn expr_inner(&mut self, e: &Expr) -> EvalResult {
        if let ExprKind::Call { callee, .. } = &e.kind {
            if matches!(&callee.kind,ExprKind::Path(p) if path_name(p)=="old") {
                let place = self
                    .lookup(&format!("$old{}", e.id.0))
                    .ok_or_else(|| Trap::type_error("old snapshot in ensures"))?;
                return Ok(self.cx.world().read(&place)?);
            }
        }
        match &e.kind {
            ExprKind::RecordUpdate { base, fields } => {
                let def = self
                    .program
                    .tables
                    .record_updates
                    .get(&e.id)
                    .copied()
                    .ok_or_else(|| Trap::unsupported("checked record update missing"))?;
                let mark = self.temp_len();
                let guard_mark = self.cx.world().reservation_mark();
                let result = (|| {
                    let place = if self.is_place(base) {
                        Some(self.place(base)?)
                    } else {
                        None
                    };
                    let value = if let Some(place) = &place {
                        self.cx.world().read(place)?
                    } else {
                        self.expr(base)?
                    };
                    if let Some(place) = &place {
                        self.cx.world_mut().reserve(place, ReservationKind::Read);
                    }
                    if let Value::Object(r) = &value {
                        self.cx
                            .world_mut()
                            .reserve(&crate::place::Place::root(*r), ReservationKind::Read);
                    }
                    self.temp_push(value);
                    for field in fields {
                        let value = if let Some(expr) = &field.value {
                            self.expr(expr)?
                        } else {
                            let place = self
                                .lookup(&field.name.name)
                                .ok_or_else(|| Trap::new("E_UNRESOLVED_NAME", &field.name.name))?;
                            if self.program.node(field.id).moving {
                                self.cx.world().check_write(&place, true)?;
                                self.cx.world_mut().heap.take(&place)?
                            } else {
                                self.cx.world().read(&place)?
                            }
                        };
                        self.temp_push(value);
                    }
                    let mut values = self.take_operands(mark).into_iter();
                    let base = values.next().unwrap();
                    let updates = fields
                        .iter()
                        .map(|f| f.name.name.clone())
                        .zip(values)
                        .collect();
                    self.record_update(def, base, updates)
                })();
                self.temp_truncate(mark);
                if let Some(world) = self.cx.world.as_mut() {
                    world.release_call_reservations(guard_mark);
                }
                result
            }
            ExprKind::Lit(lit) => Ok(self.literal(lit, e.id)?),
            ExprKind::Path(path) => {
                if path.segments.len() > 1 {
                    if let Some(place) = self.lookup(&path.segments[0].name.name) {
                        if let Value::Function { name, .. } =
                            self.cx.world().heap.inspect_place(&place)?
                        {
                            self.cx.world().read(&place)?;
                            let name = format!(
                                "{name}.{}",
                                path.segments[1..]
                                    .iter()
                                    .map(|s| s.name.name.as_str())
                                    .collect::<Vec<_>>()
                                    .join(".")
                            );
                            return Ok(Value::Function {
                                def: self.program.names.get(&name).copied(),
                                name,
                            });
                        }
                    }
                }
                if self.is_place(e) {
                    return self.read_expr_place(e);
                }
                let name = path_name(path);
                let def = self
                    .program
                    .resolved(e.id)
                    .or_else(|| self.program.resolved(path.id))
                    .or_else(|| self.program.names.get(&name).copied());
                if let Some(def) = def {
                    if let Some(value) = self.program.constants.get(&def).cloned() {
                        if let Some(cached) = self.cx.world().constants.get(&def) {
                            return Ok(cached.clone());
                        }
                        let result = self.expr(&value)?;
                        self.cx.world_mut().constants.insert(def, result.clone());
                        return Ok(result);
                    }
                    if self.program.is_local(def) {
                        if let Some(name) = self.program.def_name(def) {
                            if let Some(place) = self.lookup(name) {
                                return Ok(self.cx.world().read(&place)?);
                            }
                        }
                    }
                }
                if let Some(value) = def
                    .and_then(|d| self.program.constructor_def(d, vec![]))
                    .or_else(|| self.program.constructor(&name, vec![]))
                {
                    if self.constructor_is_unit(&value) {
                        return Ok(value);
                    }
                }
                Ok(Value::Function { name, def })
            }
            ExprKind::Index { base, index } if matches!(index.kind, ExprKind::Range { .. }) => {
                let exclusive =
                    matches!(self.program.ty(e.id), Some(Ty::View { mutable: true, .. }));
                self.slice_expression(base, index, exclusive)
            }
            ExprKind::Field { .. } | ExprKind::Index { .. } => {
                if self.is_place(e) {
                    return self.read_expr_place(e);
                }
                let place = self.place(e)?;
                Ok(self.cx.world().read(&place)?)
            }
            ExprKind::Tuple(exprs) => Ok(Value::Tuple(self.expressions(exprs)?)),
            ExprKind::List(exprs) => Ok(Value::List((self.expressions(exprs)?).into())),
            ExprKind::Template(parts) => {
                let mut result = String::new();
                for part in parts {
                    match part {
                        TemplatePart::Str(s) => result.push_str(s),
                        TemplatePart::Expr(e) => {
                            let value = self.expr(e)?;
                            result.push_str(&self.display(&value));
                        }
                    }
                }
                Ok(Value::string(result))
            }
            ExprKind::Record { path, fields } => {
                let mark = self.temp_len();
                let result = self.record(path, fields);
                self.temp_truncate(mark);
                result
            }
            ExprKind::Unary {
                op: UnOp::Neg,
                expr,
            } => {
                if let ExprKind::Lit(Lit::Int(raw)) = expr.kind {
                    let kind = self.int_kind(e.id);
                    let raw = i128::try_from(raw).map_err(|_| {
                        Trap::new("E_OVERFLOW", "negative integer literal outside range")
                    })?;
                    return Ok(numbers::checked(kind, -raw)?);
                }
                match self.expr(expr)? {
                    Value::Int { kind, value } => Ok(numbers::checked(kind, -value)?),
                    Value::Float(v) => Ok(Value::Float(-v)),
                    _ => Err(Trap::type_error("numeric operand").into()),
                }
            }
            ExprKind::Unary {
                op: UnOp::Not,
                expr,
            } => match self.expr(expr)? {
                Value::Bool(v) => Ok(Value::Bool(!v)),
                Value::Int { kind, value } => Ok(numbers::checked(
                    kind,
                    if kind.is_signed() {
                        !value
                    } else {
                        !value & kind.range().1
                    },
                )?),
                _ => Err(Trap::type_error("bool or integer").into()),
            },
            ExprKind::Binary { op, lhs, rhs } => {
                let left = self.expr(lhs)?;
                if *op == BinOp::And && !left.as_bool()? {
                    return Ok(Value::Bool(false));
                }
                if *op == BinOp::Or && left.as_bool()? {
                    return Ok(Value::Bool(true));
                }
                self.temp_push(left);
                let right = self.expr(rhs);
                let left = self.temp_pop().unwrap_or(Value::Unit);
                self.binary(*op, left, right?)
            }
            ExprKind::Range { lo, hi, inclusive } => {
                let lo = self.expr(lo)?;
                self.temp_push(lo);
                let hi = self.expr(hi);
                let lo = self.temp_pop().unwrap_or(Value::Unit);
                let hi = hi?;
                let kind = if let Value::Int { kind, .. } = lo {
                    kind
                } else {
                    IntKind::I53
                };
                Ok(Value::Range {
                    lo: lo.as_int()?,
                    hi: hi.as_int()?,
                    inclusive: *inclusive,
                    kind,
                })
            }
            ExprKind::Call { callee, args } => self.call_expr(e.id, callee, args),
            ExprKind::MethodCall {
                receiver,
                method,
                args,
                ..
            } => self.method(e.id, receiver, method, args),
            ExprKind::Block(block) => self.block(block),
            ExprKind::If { cond, then, else_ } => {
                if self.expr(cond)?.as_bool()? {
                    self.block(then)
                } else if let Some(other) = else_ {
                    self.expr(other)
                } else {
                    Ok(Value::Unit)
                }
            }
            ExprKind::Match { scrutinee, arms } => {
                let scopes = self.read_binding_scopes(scrutinee);
                let value = self.expr(scrutinee)?;
                let operand = self.temp_len();
                self.temp_push(value);
                let result = (|| {
                    for arm in arms {
                        let value = self.operand(operand).clone();
                        if let Some(bindings) = self.match_pattern(&arm.pat, &value, &scopes)? {
                            self.push_layout(arm.pat.id);
                            for (name, value) in bindings {
                                self.bind_read_value(name, value, &scopes);
                            }
                            let result = (|| {
                                if let Some(guard) = &arm.guard {
                                    if !self.expr(guard)?.as_bool()? {
                                        return Ok(None);
                                    }
                                }
                                self.expr(&arm.body).map(Some)
                            })();
                            self.pop_frame();
                            if let Some(value) = result? {
                                return Ok(value);
                            }
                        }
                    }
                    Err(Trap::new("E_NONEXHAUSTIVE_MATCH", "no match arm accepted value").into())
                })();
                self.temp_pop();
                result
            }
            ExprKind::For {
                label,
                pat,
                iter,
                spec,
                body,
            } => self.for_loop(label.as_ref(), pat, iter, spec, body),
            ExprKind::While {
                label,
                cond,
                spec,
                body,
            } => {
                let mut previous = None;
                self.invariants(spec)?;
                loop {
                    let condition = self.expr(cond);
                    if matches!(condition, Err(Flow::Continue(_)) | Err(Flow::Break(_, _))) {
                        self.invariants(spec)?;
                    }
                    if !condition?.as_bool()? {
                        return Ok(Value::Unit);
                    }
                    if let Some(measure) = &spec.decreases {
                        // @ref LLP 0007#specification-follow-up--2026-10-24 — P63 checks only iterations admitted by the condition
                        previous = Some(self.measure(measure, previous)?);
                    }
                    let result = self.block(body);
                    if matches!(
                        result,
                        Ok(_) | Err(Flow::Continue(_)) | Err(Flow::Break(_, _))
                    ) {
                        self.invariants(spec)?;
                    }
                    match result {
                        Ok(_) => self.record_back_edge(body),
                        Err(Flow::Continue(target)) if matches_label(&target, label.as_ref()) => {
                            self.record_back_edge(body)
                        }
                        Err(Flow::Break(target, v)) if matches_label(&target, label.as_ref()) => {
                            return Ok(v);
                        }
                        other => {
                            other?;
                        }
                    }
                }
            }
            ExprKind::Loop { label, body } => loop {
                match self.block(body) {
                    Ok(_) => self.record_back_edge(body),
                    Err(Flow::Continue(target)) if matches_label(&target, label.as_ref()) => {
                        self.record_back_edge(body)
                    }
                    Err(Flow::Break(target, v)) if matches_label(&target, label.as_ref()) => {
                        return Ok(v);
                    }
                    other => {
                        other?;
                    }
                }
            },
            ExprKind::Closure { params, body } => {
                let env = self.capture(e.id, body, params)?;
                let modes = match self.program.ty(e.id) {
                    Some(Ty::Fn { param_modes, .. }) => param_modes.clone(),
                    _ => vec![],
                };
                let r = self.cx.world_mut().heap.alloc(Payload::Closure {
                    modes,
                    params: params.clone(),
                    body: Arc::new((**body).clone()),
                    env,
                });
                Ok(Value::Closure(r))
            }
            ExprKind::Async(block) => {
                let wrapper = Expr {
                    id: e.id,
                    span: e.span,
                    kind: ExprKind::Block(block.clone()),
                };
                let env = self.capture(e.id, &wrapper, &[])?;
                Ok(self.future(FutureKind::Body {
                    block: Arc::new(block.clone()),
                    env,
                }))
            }
            ExprKind::Await(expr) => {
                let value = self.expr(expr)?;
                self.await_value(value)
            }
            ExprKind::Try(expr) => {
                let value = self.expr(expr)?;
                match value {
                    Value::Enum {
                        def: RESULT,
                        variant: 0,
                        mut payload,
                    }
                    | Value::Enum {
                        def: OPTION,
                        variant: 1,
                        mut payload,
                    } => Ok(payload.remove(0)),
                    v @ Value::Enum {
                        def: RESULT,
                        variant: 1,
                        ..
                    }
                    | v @ Value::Enum {
                        def: OPTION,
                        variant: 0,
                        ..
                    } => {
                        let mut v = v;
                        if let Value::Enum {
                            def: RESULT,
                            variant: 1,
                            payload,
                        } = &mut v
                        {
                            if let Some(def) =
                                self.program.tables.try_conversions.get(&e.id).copied()
                            {
                                let saved = self.type_args.clone();
                                if let Some(args) =
                                    self.program.tables.try_conversion_args.get(&e.id)
                                {
                                    let sig = &self.program.tables.fn_sigs[&def];
                                    for (generic, ty) in sig.generics.iter().zip(args) {
                                        self.type_args.insert(
                                            *generic,
                                            super::schema::substitute(ty, &saved),
                                        );
                                    }
                                }
                                let converted =
                                    self.call_function_values(def, vec![payload[0].clone()]);
                                self.type_args = saved;
                                payload[0] = converted?;
                            }
                        }
                        let task = self.cx.task;
                        self.cx
                            .world_mut()
                            .trace
                            .emit(task, "error", [("value", v.plain_json())]);
                        Err(Flow::Return(v))
                    }
                    _ => Err(Trap::type_error("Result or Option for ?").into()),
                }
            }
            ExprKind::Cast { expr, ty } => {
                let value = self.expr(expr)?;
                // As with literals, aliases have already been resolved by the checker.
                // Generated/unchecked library ASTs lack checked nodes; only their primitive
                // targets need the written-type fallback.
                let target = self.program.ty(e.id).cloned().or_else(|| {
                    let name = type_name(ty);
                    if name == "f64" {
                        Some(Ty::Float(laser_sema::types::FloatKind::F64))
                    } else {
                        IntKind::from_name(&name).map(Ty::Int)
                    }
                });
                if let Some(Ty::Int(kind)) = target {
                    return Ok(numbers::checked(kind, value.as_int()?)?);
                }
                if matches!(target, Some(Ty::Float(laser_sema::types::FloatKind::F64))) {
                    return Ok(match value {
                        Value::Int { value, .. } => Value::Float(value as f64),
                        Value::Float(v) => Value::Float(v),
                        _ => return Err(Trap::type_error("numeric cast").into()),
                    });
                }
                Err(Trap::unsupported(format!("cast to {}", type_name(ty))).into())
            }
            ExprKind::Return(value) => Err(Flow::Return(if let Some(value) = value {
                self.expr(value)?
            } else {
                Value::Unit
            })),
            ExprKind::Break { label, value } => Err(Flow::Break(
                label.as_ref().map(|l| l.name.clone()),
                if let Some(value) = value {
                    self.expr(value)?
                } else {
                    Value::Unit
                },
            )),
            ExprKind::Continue { label } => {
                Err(Flow::Continue(label.as_ref().map(|l| l.name.clone())))
            }
            ExprKind::Unsafe(_) => Err(Trap::unsupported("unsafe expression").into()),
        }
    }
    pub(crate) fn literal(
        &self,
        lit: &Lit,
        node: laser_core::NodeId,
    ) -> crate::fault::RuntimeResult<Value> {
        Ok(match lit {
            Lit::Unit => Value::Unit,
            Lit::Bool(v) => Value::Bool(*v),
            Lit::Int(raw) => numbers::checked(
                self.int_kind(node),
                i128::try_from(*raw)
                    .map_err(|_| Trap::new("E_OVERFLOW", "integer literal outside range"))?,
            )?,
            Lit::Float(v) => Value::Float(v.value()),
            Lit::Str(v) => Value::string(v.as_str()),
            Lit::Bytes(v) => Value::Bytes(v.clone().into()),
        })
    }
    fn int_kind(&self, node: laser_core::NodeId) -> IntKind {
        if let Some(Ty::Int(kind)) = self.program.ty(node) {
            *kind
        } else {
            IntKind::I53
        }
    }
    pub(crate) fn expressions(&mut self, exprs: &[Expr]) -> Result<Vec<Value>, Flow> {
        let mark = self.temp_len();
        for expr in exprs {
            match self.expr(expr) {
                Ok(value) => self.temp_push(value),
                Err(flow) => {
                    self.temp_truncate(mark);
                    return Err(flow);
                }
            }
        }
        Ok(self.take_operands(mark))
    }
    pub(crate) fn binary(&self, op: BinOp, a: Value, b: Value) -> EvalResult {
        use BinOp::*;
        if matches!(op, Eq | Ne) {
            let equal = self.cx.world().heap.equal(&a, &b);
            return Ok(Value::Bool(if op == Eq { equal } else { !equal }));
        }
        if matches!(op, Lt | Le | Gt | Ge) {
            let order = if let (Value::Float(a), Value::Float(b)) = (&a, &b) {
                a.partial_cmp(b)
            } else {
                Some(self.cx.world().heap.compare(&a, &b)?)
            };
            return Ok(Value::Bool(order.is_some_and(|c| match op {
                Lt => c.is_lt(),
                Le => c.is_le(),
                Gt => c.is_gt(),
                Ge => c.is_ge(),
                _ => false,
            })));
        }
        match (a, b) {
            // @ref LLP 0001.002#6-numeric-semantics — shifts check the count against the left operand's width
            // @ref LLP 0007#checker-policy-decisions-taken-during-integration--2026-10-21 — P14 permits any integer type for a shift count
            (
                Value::Int { kind, value: a },
                Value::Int {
                    kind: bkind,
                    value: b,
                },
            ) if kind == bkind || matches!(op, Shl | Shr) => Ok(numbers::integer(op, kind, a, b)?),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(match op {
                Add => a + b,
                Sub => a - b,
                Mul => a * b,
                Div => a / b,
                Rem => a % b,
                _ => return Err(Trap::type_error("float operator").into()),
            })),
            (Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(match op {
                And => a && b,
                Or => a || b,
                _ => return Err(Trap::type_error("boolean operator").into()),
            })),
            _ => Err(Trap::type_error("matching numeric operands").into()),
        }
    }
    fn constructor_is_unit(&self, value: &Value) -> bool {
        let Value::Enum { def, variant, .. } = value else {
            return false;
        };
        match *def {
            OPTION => *variant == 0,
            RESULT => false,
            NET_ERROR => *variant != 5,
            UTF8_ERROR => false,
            JSON_VALUE => *variant == 0,
            JSON_ERROR => *variant == 3,
            PATCH => *variant == 0,
            OP_ERROR => *variant == 1,
            FS_ERROR => *variant != 5,
            CANCELLED | CLOSED | ORDERING | COLLISION_POLICY | RESOLUTION | STATUS_QUERY => true,
            _ => self
                .program
                .enums
                .get(def)
                .and_then(|e| e.variants.get(*variant))
                .is_some_and(|v| matches!(v.payload, VariantPayload::Unit)),
        }
    }
    fn record(&mut self, path: &Path, fields: &[FieldInit]) -> EvalResult {
        let mark = self.temp_len();
        let mut names = Vec::new();
        for field in fields {
            let value = if let Some(expr) = &field.value {
                self.expr(expr)?
            } else {
                let place = self
                    .lookup(&field.name.name)
                    .ok_or_else(|| Trap::new("E_UNRESOLVED_NAME", &field.name.name))?;
                self.cx.world().read(&place)?
            };
            self.temp_push(value);
            names.push(field.name.name.clone());
        }
        let values: Vec<_> = names.into_iter().zip(self.take_operands(mark)).collect();
        let name = path_name(path);
        if let Some(Value::Enum { def, variant, .. }) = self.program.constructor_path(path, vec![])
        {
            let payload = if let Some(Variant {
                payload: VariantPayload::Record(fields),
                ..
            }) = self
                .program
                .enums
                .get(&def)
                .and_then(|e| e.variants.get(variant))
            {
                fields
                    .iter()
                    .map(|f| {
                        values
                            .iter()
                            .find(|(n, _)| *n == f.name.name)
                            .map(|(_, v)| v.clone())
                            .ok_or_else(|| Trap::type_error("enum field"))
                    })
                    .collect::<Result<Vec<_>, _>>()?
            } else {
                values.into_iter().map(|(_, v)| v).collect()
            };
            return Ok(Value::Enum {
                def,
                variant,
                payload,
            });
        }
        let def = self
            .program
            .resolved(path.id)
            .or_else(|| self.program.names.get(&name).copied())
            .ok_or_else(|| Trap::new("E_UNRESOLVED_NAME", format!("record {name}")))?;
        let info = self
            .program
            .records
            .get(&def)
            .ok_or_else(|| Trap::type_error("record declaration"))?;
        let fields = info
            .fields
            .iter()
            .map(|field| {
                values
                    .iter()
                    .find(|(name, _)| *name == field.name.name)
                    .cloned()
                    .ok_or_else(|| Trap::type_error("record field"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let (resource, form) = (info.resource, info.form);
        if resource {
            let task = self.cx.task;
            let r = self.cx.world_mut().open_resource(task, def, fields, false);
            return Ok(Value::Resource(r));
        }
        let value = Value::Record { def, fields };
        Ok(match form {
            Form::Value => value,
            Form::Object => Value::Object(self.cx.world_mut().heap.alloc(Payload::Object(value))),
            Form::Frozen => self.cx.world_mut().heap.frozen(value),
        })
    }
    fn for_loop(
        &mut self,
        label: Option<&Ident>,
        pat: &Pattern,
        iter: &Expr,
        spec: &LoopSpec,
        body: &Block,
    ) -> EvalResult {
        let scopes = self.read_binding_scopes(iter);
        let place = if self.is_place(iter) {
            Some(self.place(iter)?)
        } else {
            None
        };
        let value = if let Some(place) = &place {
            self.cx.world().read(place)?
        } else {
            self.expr(iter)?
        };
        let value = if matches!(value, Value::Frozen(_)) {
            let task = self.cx.task;
            builtins::invoke(self.cx.world_mut(), task, "frozen.list_get", &mut [value])?
        } else {
            value
        };
        // @ref LLP 0007#string-byte-views-and-substrings--2026-10-23 — P58 reserves the backing, not the view binding
        let backing = match &value {
            Value::View { place, .. } => Some(place.as_ref()),
            _ => place.as_ref(),
        };
        let guard =
            backing.and_then(|p| self.cx.world_mut().reserve(p, ReservationKind::Iteration));
        let operand = self.temp_len();
        self.temp_push(value);
        let result = (|| {
            let mut index = 0u128;
            let mut previous = None;
            loop {
                let value = match self.operand(operand) {
                    // Read one element at a time; never materialize frozen/view backing.
                    Value::View { place, start, len } => {
                        if index >= *len as u128 {
                            None
                        } else {
                            let mut element = *place.clone();
                            element.range = None;
                            element.path.push(Projection::Index(start + index as usize));
                            Some(self.cx.world().read(&element)?)
                        }
                    }
                    Value::List(xs) => xs.get(index as usize).cloned(),
                    Value::Set(xs) | Value::HashSet(xs) | Value::Tuple(xs) => {
                        xs.get(index as usize).cloned()
                    }
                    Value::Bytes(xs) => xs.get(index as usize).map(|v| Value::Int {
                        kind: IntKind::U8,
                        value: *v as i128,
                    }),
                    Value::Map(xs) | Value::HashMap(xs) => xs
                        .get(index as usize)
                        .map(|(k, v)| Value::Tuple(vec![k.clone(), v.clone()])),
                    Value::Range {
                        lo,
                        hi,
                        inclusive,
                        kind,
                    } => {
                        let n = *lo + index as i128;
                        (n < *hi || (*inclusive && n == *hi)).then_some(Value::Int {
                            kind: *kind,
                            value: n,
                        })
                    }
                    _ => return Err(Trap::type_error("iterable").into()),
                };
                let Some(value) = value else {
                    break;
                };
                index += 1;
                let bindings = self
                    .match_pattern(pat, &value, &scopes)?
                    .ok_or_else(|| Trap::type_error("loop binding pattern"))?;
                drop(value);
                self.push_layout(pat.id);
                let result = (|| {
                    for (name, value) in bindings {
                        self.bind_read_value(name, value, &scopes);
                    }
                    self.invariants(spec)?;
                    if let Some(measure) = &spec.decreases {
                        previous = Some(self.measure(measure, previous)?);
                    }
                    let result = self.block(body);
                    if matches!(
                        result,
                        Ok(_) | Err(Flow::Continue(_)) | Err(Flow::Break(_, _))
                    ) {
                        self.invariants(spec)?;
                    }
                    result
                })();
                self.pop_frame();
                match result {
                    Ok(_) => self.record_back_edge(body),
                    Err(Flow::Continue(target)) if matches_label(&target, label) => {
                        self.record_back_edge(body)
                    }
                    Err(Flow::Break(target, v)) if matches_label(&target, label) => return Ok(v),
                    other => {
                        other?;
                    }
                }
            }
            Ok(Value::Unit)
        })();
        self.temp_pop();
        if let Some(world) = self.cx.world.as_mut() {
            world.release(guard);
        }
        result
    }
}
fn matches_label(target: &Option<String>, label: Option<&Ident>) -> bool {
    target.is_none() || label.is_some_and(|l| target.as_deref() == Some(&l.name))
}
