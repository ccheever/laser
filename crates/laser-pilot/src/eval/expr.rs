use super::{
    EvalResult, Evaluator, Flow,
    program::{path_name, type_name},
};
use crate::{
    fault::Trap,
    heap::{FutureKind, Payload},
    numbers,
    place::ReservationKind,
    value::*,
};
use laser_sema::{Ty, types::IntKind};
use laser_syntax::ast::*;
use std::sync::Arc;

impl Evaluator<'_> {
    pub(crate) fn expr(&mut self, expr: &Expr) -> EvalResult {
        let result = self.expr_inner(expr);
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
    fn expr_inner(&mut self, e: &Expr) -> EvalResult {
        match &e.kind {
            ExprKind::Lit(lit) => Ok(self.literal(lit, e.id)?),
            ExprKind::Path(path) => {
                if path.segments.len() > 1 {
                    if let Some(place) = self.lookup(&path.segments[0].name.name) {
                        if let Value::Function { name, .. } = self.cx.world().read(&place)? {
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
            ExprKind::Field { .. } | ExprKind::Index { .. } => {
                if self.is_place(e) {
                    return self.read_expr_place(e);
                }
                let place = self.place(e)?;
                Ok(self.cx.world().read(&place)?)
            }
            ExprKind::Tuple(exprs) => Ok(Value::Tuple(self.expressions(exprs)?)),
            ExprKind::List(exprs) => Ok(Value::List(self.expressions(exprs)?)),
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
                let mark = self.temporaries.len();
                let result = self.record(path, fields);
                self.temporaries.truncate(mark);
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
                self.temporaries.push(left.clone());
                let right = self.expr(rhs);
                self.temporaries.pop();
                self.binary(*op, left, right?)
            }
            ExprKind::Range { lo, hi, inclusive } => {
                let lo = self.expr(lo)?;
                let hi = self.expr(hi)?;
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
            ExprKind::Call { callee, args } => self.call_expr(callee, args),
            ExprKind::MethodCall {
                receiver,
                method,
                args,
                ..
            } => self.method(e.id, receiver, &method.name, args),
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
                let value = self.expr(scrutinee)?;
                self.temporaries.push(value.clone());
                let result = (|| {
                    for arm in arms {
                        if let Some(bindings) = self.match_pattern(&arm.pat, &value)? {
                            self.env.push(Default::default());
                            for (name, value) in bindings {
                                self.bind(name, value);
                            }
                            let result = (|| {
                                if let Some(guard) = &arm.guard {
                                    if !self.expr(guard)?.as_bool()? {
                                        return Ok(None);
                                    }
                                }
                                self.expr(&arm.body).map(Some)
                            })();
                            self.env.pop();
                            if let Some(value) = result? {
                                return Ok(value);
                            }
                        }
                    }
                    Err(Trap::new("E_NONEXHAUSTIVE_MATCH", "no match arm accepted value").into())
                })();
                self.temporaries.pop();
                result
            }
            ExprKind::For {
                label,
                pat,
                iter,
                body,
            } => self.for_loop(label.as_ref(), pat, iter, body),
            ExprKind::While { label, cond, body } => loop {
                if !self.expr(cond)?.as_bool()? {
                    return Ok(Value::Unit);
                }
                match self.block(body) {
                    Ok(_) => {}
                    Err(Flow::Continue(target)) if matches_label(&target, label.as_ref()) => {}
                    Err(Flow::Break(target, v)) if matches_label(&target, label.as_ref()) => {
                        return Ok(v);
                    }
                    other => {
                        other?;
                    }
                }
            },
            ExprKind::Loop { label, body } => loop {
                match self.block(body) {
                    Ok(_) => {}
                    Err(Flow::Continue(target)) if matches_label(&target, label.as_ref()) => {}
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
                let r = self.cx.world_mut().heap.alloc(Payload::Closure {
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
                let name = type_name(ty);
                if let Some(kind) = IntKind::from_name(&name) {
                    return Ok(numbers::checked(kind, value.as_int()?)?);
                }
                if name == "f64" {
                    return Ok(match value {
                        Value::Int { value, .. } => Value::Float(value as f64),
                        Value::Float(v) => Value::Float(v),
                        _ => return Err(Trap::type_error("numeric cast").into()),
                    });
                }
                Err(Trap::unsupported(format!("cast to {name}")).into())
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
        if let Some(Ty::Int(kind)) = self.program.tables.ty(node) {
            *kind
        } else {
            IntKind::I53
        }
    }
    pub(crate) fn expressions(&mut self, exprs: &[Expr]) -> Result<Vec<Value>, Flow> {
        let mark = self.temporaries.len();
        let result = (|| {
            let mut out = vec![];
            for expr in exprs {
                let value = self.expr(expr)?;
                self.temporaries.push(value.clone());
                out.push(value);
            }
            Ok(out)
        })();
        self.temporaries.truncate(mark);
        result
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
            (
                Value::Int { kind, value: a },
                Value::Int {
                    kind: bkind,
                    value: b,
                },
            ) if kind == bkind => Ok(numbers::integer(op, kind, a, b)?),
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
            NET_ERROR => *variant != 4,
            UTF8_ERROR => false,
            CANCELLED | CLOSED | ORDERING => true,
            _ => self
                .program
                .enums
                .get(def)
                .and_then(|e| e.variants.get(*variant))
                .is_some_and(|v| matches!(v.payload, VariantPayload::Unit)),
        }
    }
    fn record(&mut self, path: &Path, fields: &[FieldInit]) -> EvalResult {
        let mut values = Vec::new();
        for field in fields {
            let value = if let Some(expr) = &field.value {
                self.expr(expr)?
            } else {
                let place = self
                    .lookup(&field.name.name)
                    .ok_or_else(|| Trap::new("E_UNRESOLVED_NAME", &field.name.name))?;
                self.cx.world().read(&place)?
            };
            self.temporaries.push(value.clone());
            values.push((field.name.name.clone(), value));
        }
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
        body: &Block,
    ) -> EvalResult {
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
        let guard = place
            .as_ref()
            .and_then(|p| self.cx.world_mut().reserve(p, ReservationKind::Iteration));
        self.temporaries.push(value.clone());
        let result = (|| {
            let values: Box<dyn Iterator<Item = Value>> = match value {
                Value::List(xs) | Value::Set(xs) | Value::Tuple(xs) => Box::new(xs.into_iter()),
                Value::Map(xs) => Box::new(xs.into_iter().map(|(k, v)| Value::Tuple(vec![k, v]))),
                Value::Range {
                    lo,
                    hi,
                    inclusive,
                    kind,
                } => Box::new(
                    (lo..hi)
                        .chain(if inclusive && hi >= lo {
                            Some(hi)
                        } else {
                            None
                        })
                        .map(move |value| Value::Int { kind, value }),
                ),
                _ => return Err(Trap::type_error("iterable").into()),
            };
            for value in values {
                self.env.push(Default::default());
                let result = (|| {
                    let bindings = self
                        .match_pattern(pat, &value)?
                        .ok_or_else(|| Trap::type_error("loop binding pattern"))?;
                    for (name, value) in bindings {
                        self.bind(name, value);
                    }
                    self.block(body)
                })();
                self.env.pop();
                match result {
                    Ok(_) => {}
                    Err(Flow::Continue(target)) if matches_label(&target, label) => {}
                    Err(Flow::Break(target, v)) if matches_label(&target, label) => return Ok(v),
                    other => {
                        other?;
                    }
                }
            }
            Ok(Value::Unit)
        })();
        self.temporaries.pop();
        if let Some(world) = self.cx.world.as_mut() {
            world.release(guard);
        }
        result
    }
}
fn matches_label(target: &Option<String>, label: Option<&Ident>) -> bool {
    target.is_none() || label.is_some_and(|l| target.as_deref() == Some(&l.name))
}
