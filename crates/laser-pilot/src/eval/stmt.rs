use super::{EvalResult, Evaluator, Flow};
use crate::{fault::Trap, place::Place, value::Value};
use laser_syntax::ast::*;

impl Evaluator<'_> {
    pub(crate) fn block(&mut self, block: &Block) -> EvalResult {
        if self.cx.world().coverage_enabled {
            self.cx.world_mut().executed_sites.insert(block.span);
        }
        self.push_layout(block.id);
        self.view_bindings.push(Default::default());
        self.temporary_views.push(Default::default());
        let mut cleanups = Vec::<Place>::new();
        let mut result = (|| {
            for (i, stmt) in block.stmts.iter().enumerate() {
                let value = self.stmt(stmt, &mut cleanups)?;
                self.release_dead_views(stmt, &value);
                if i + 1 == block.stmts.len() {
                    return Ok(value);
                }
            }
            Ok(Value::Unit)
        })();
        if self.cx.world.is_none() {
            return result;
        }
        if let Some(def) = self.program.tables.view_returns.get(&block.id).copied() {
            result = match result {
                Ok(value) => self.result_view(def, value),
                Err(Flow::Return(value)) => self
                    .result_view(def, value)
                    .map_or_else(Err, |v| Err(Flow::Return(v))),
                other => other,
            };
        }
        if let Some(defs) = self.program.tables.cleanups.get(&block.id) {
            for def in defs {
                if let Some(place) = self
                    .program
                    .def_name(*def)
                    .and_then(|name| self.lookup(name))
                {
                    if !cleanups
                        .iter()
                        .any(|p| p.root == place.root && p.path == place.path)
                    {
                        cleanups.push(place);
                    }
                }
            }
        }
        // A return/break operand must remain visible while asynchronous cleanup runs.
        if let Ok(v) | Err(Flow::Return(v)) | Err(Flow::Break(_, v)) = &mut result {
            self.temp_push(std::mem::replace(v, Value::Unit));
        } else {
            self.temp_push(Value::Unit);
        }
        for place in cleanups.into_iter().rev() {
            if let Ok(value) = self.cx.world().read(&place) {
                if let Some(resource) = value.reference() {
                    let fatal = matches!(&result, Err(Flow::Trap(t)) if t.code != "E_HOLE_REACHED");
                    // @ref LLP 0001.002#10-errors-assertions-and-traps — never re-enter a damaged domain
                    if fatal || !self.cx.world().valid {
                        continue;
                    }
                    let cleanup = self.close_value(value).and_then(|value| {
                        if matches!(value, Value::Future(_)) {
                            self.await_value(value)
                        } else {
                            Ok(value)
                        }
                    });
                    if self.cx.world.is_none() {
                        return cleanup;
                    }
                    let failure = match cleanup {
                        // @ref LLP 0001.002#88-resources — implicit cleanup must be total, never an untyped return or an ownerless refusal
                        Ok(value) if value.is_err() => Some(Flow::Trap(
                            Trap::new(
                                "E_RESOURCE_UNCLOSED",
                                format!("implicit close refused: {}", value.display()),
                            )
                            .at(block.span),
                        )),
                        Err(error) => Some(error),
                        _ => None,
                    };
                    if let Some(error) = failure {
                        let task = self.cx.task;
                        if let Flow::Trap(trap) = &error {
                            if trap.code != "E_HOLE_REACHED" {
                                self.cx.world_mut().trap(task, trap);
                            }
                        }
                        let detail = match &error {
                            Flow::Trap(t) => format!("{}: {}", t.code, t.message),
                            Flow::Return(v) => v.display(),
                            _ => "cleanup control flow".into(),
                        };
                        let propagating = self.operand(self.temp_len() - 1).display();
                        self.cx.world_mut().trace.emit(
                            task,
                            "error",
                            [
                                ("phase", "cleanup".into()),
                                ("message", detail.into()),
                                ("resource", (resource.index as i64).into()),
                                ("propagating", propagating.into()),
                            ],
                        );
                        let fatal = matches!(&error, Flow::Trap(t) if t.code != "E_HOLE_REACHED");
                        if fatal || result.is_ok() {
                            self.temp_pop();
                            self.temp_push(Value::Unit);
                            result = Err(error);
                        }
                    }
                }
            }
        }
        if let Some(value) = self.temp_pop() {
            if let Ok(v) | Err(Flow::Return(v)) | Err(Flow::Break(_, v)) = &mut result {
                *v = value;
            }
        }
        self.pop_frame();
        self.view_bindings.pop();
        self.temporary_views.pop();
        if !matches!(result, Err(Flow::Trap(_))) {
            let returned = match &result {
                Ok(v) | Err(Flow::Return(v)) | Err(Flow::Break(_, v)) => Some(v),
                _ => None,
            };
            self.cx.world().check_abandoned_obligations(returned)?;
        }
        result
    }
    fn stmt(&mut self, stmt: &Stmt, cleanups: &mut Vec<Place>) -> EvalResult {
        if self.cx.world().coverage_enabled {
            self.cx.world_mut().executed_sites.insert(stmt.span);
        }
        // Keep every `?` and early return inside the span fallback.
        let result = self.stmt_inner(stmt, cleanups);
        self.record_performed(stmt.span, &result);
        result.map_err(|flow| match flow {
            Flow::Trap(mut t) => {
                if t.span.is_empty() {
                    t.span = stmt.span;
                }
                Flow::Trap(t)
            }
            other => other,
        })
    }
    fn stmt_inner(&mut self, stmt: &Stmt, cleanups: &mut Vec<Place>) -> EvalResult {
        match &stmt.kind {
            StmtKind::Let {
                pat,
                init,
                ty,
                ghost,
                ..
            } => {
                if *ghost && !self.cx.world().ghost_enabled {
                    return Ok(Value::Unit);
                }
                let inherited = self.read_binding_scopes(init);
                let view_mode = ty
                    .as_ref()
                    .and_then(|t| match t.kind {
                        TypeKind::View { mutable, .. } => Some(mutable),
                        _ => None,
                    })
                    .or_else(|| match self.program.tables.ty(pat.id) {
                        Some(laser_sema::Ty::View { mutable, .. }) => Some(*mutable),
                        _ => None,
                    });
                let value = if let Some(mutable) = view_mode {
                    if self.is_place(init) {
                        let place = self.place(init).map_err(|flow| match flow {
                            Flow::Trap(t) if t.span.is_empty() => Flow::Trap(t.at(init.span)),
                            other => other,
                        })?;
                        let backing = self.cx.world().read(&place).map_err(|t| {
                            if t.span.is_empty() {
                                t.at(init.span)
                            } else {
                                t
                            }
                        })?;
                        match backing {
                            Value::View { .. } => backing,
                            Value::List(ref xs) => self.make_view(place, 0, xs.len(), mutable)?,
                            Value::Bytes(ref xs) => self.make_view(place, 0, xs.len(), mutable)?,
                            _ => return Err(Trap::type_error("view backing").into()),
                        }
                    } else {
                        self.expr(init)?
                    }
                } else {
                    self.expr(init)?
                };
                self.bind_pattern(pat, value, &inherited)?;
                self.remember_view_bindings(pat);
                Ok(Value::Unit)
            }
            StmtKind::Using { name, init } => {
                let value = self.expr(init)?;
                self.bind(name.name.clone(), value);
                cleanups.push(self.lookup(&name.name).expect("just bound using"));
                Ok(Value::Unit)
            }
            StmtKind::Expr(expr) => self.expr(expr),
            StmtKind::Assign { target, op, value } => {
                let inherited = self.read_binding_scopes(value);
                let place = self.place(target).map_err(|flow| match flow {
                    Flow::Trap(t) if t.span.is_empty() => Flow::Trap(t.at(target.span)),
                    other => other,
                })?;
                self.cx
                    .world()
                    .check_write(&place, false)
                    .map_err(|t| t.at(target.span))?;
                // @ref LLP 0007#checked-assignment-places--2026-10-23 — P59
                // Validate without reading/copying the old value or its siblings.
                if !place.path.is_empty() {
                    self.cx
                        .world()
                        .heap
                        .validate_place(&place)
                        .map_err(|t| t.at(target.span))?;
                }
                let old = if op.is_some() {
                    Some(
                        self.cx
                            .world()
                            .read(&place)
                            .map_err(|t| t.at(target.span))?,
                    )
                } else {
                    None
                };
                self.temp_push(old.unwrap_or(Value::Unit));
                self.hold_place(place);
                let value = self.expr(value);
                let place = self.take_place();
                let old = self.temp_pop().unwrap_or(Value::Unit);
                let value = value?;
                let place = place.expect("assignment target in world");
                if self.cx.world().coverage_enabled {
                    self.cx.world_mut().performed_sites.insert(stmt.span);
                }
                let value = if let Some(op) = op {
                    self.binary(*op, old, value)?
                } else {
                    value
                };
                self.cx
                    .world_mut()
                    .write(&place, value, false)
                    .map_err(|t| t.at(target.span))?;
                if place.path.is_empty() {
                    for frame in self.task_mut().frames.last_mut().unwrap() {
                        for binding in frame
                            .values_mut()
                            .filter(|p| p.root == place.root && p.path.is_empty())
                        {
                            binding.read_scopes = inherited.clone();
                        }
                    }
                }
                Ok(Value::Unit)
            }
            StmtKind::Assert { cond, message } => {
                let result = self.predicate(cond, "E_ASSERT_FAILED", "assertion failed".into());
                if self.cx.world().coverage_enabled
                    && (result.is_ok()
                        || matches!(&result, Err(Flow::Trap(t)) if t.code == "E_ASSERT_FAILED" && t.span == cond.span))
                {
                    self.cx.world_mut().performed_sites.insert(stmt.span);
                }
                if let Err(mut failure) = result {
                    if let Some(message) = message {
                        let value = self.expr(message)?;
                        if let Flow::Trap(trap) = &mut failure {
                            trap.message = format!("{}; {}", self.display(&value), trap.message);
                        }
                    }
                    return Err(failure);
                }
                Ok(Value::Unit)
            }
            StmtKind::Provide { bindings, body } => {
                let mark = self.temp_len();
                for binding in bindings {
                    match self.expr(&binding.value) {
                        Ok(value) => self.temp_push(value),
                        Err(flow) => {
                            self.temp_truncate(mark);
                            return Err(flow);
                        }
                    }
                }
                self.push_layout(stmt.id);
                for (binding, value) in bindings.iter().zip(self.take_operands(mark)) {
                    self.bind(binding.name.name.clone(), value);
                }
                let result = self.block(body);
                self.pop_frame();
                result
            }
            StmtKind::Region { name, body } => {
                let task = self.cx.task;
                let region = self.cx.world_mut().region_enter(task);
                self.push_layout(stmt.id);
                self.bind(name.name.clone(), Value::Region(region));
                let result = self.block(body);
                self.pop_frame();
                if let Some(world) = self.cx.world.as_mut() {
                    world.region_exit(task, region);
                }
                result
            }
        }
    }
}
