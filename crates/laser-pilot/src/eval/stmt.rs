use super::{EvalResult, Evaluator, Flow};
use crate::{fault::Trap, place::Place, value::Value};
use laser_syntax::ast::*;

impl Evaluator<'_> {
    pub(crate) fn block(&mut self, block: &Block) -> EvalResult {
        self.push_frame();
        let mut cleanups = Vec::<Place>::new();
        let mut result = (|| {
            for (i, stmt) in block.stmts.iter().enumerate() {
                let value = self.stmt(stmt, &mut cleanups)?;
                if i + 1 == block.stmts.len() {
                    return Ok(value);
                }
            }
            Ok(Value::Unit)
        })();
        if self.cx.world.is_none() {
            return result;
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
        let result = match &stmt.kind {
            StmtKind::Let { pat, init, ty, .. } => {
                if ty
                    .as_ref()
                    .is_some_and(|t| matches!(t.kind, TypeKind::View { .. }))
                    || matches!(
                        self.program.tables.ty(pat.id),
                        Some(laser_sema::Ty::View { .. })
                    )
                {
                    return Err(Trap::unsupported("local-view-binding").at(stmt.span).into());
                }
                let value = self.expr(init)?;
                self.bind_pattern(pat, value)?;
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
                let place = self.place(target)?;
                self.cx.world().check_write(&place, false)?;
                let old = if op.is_some() {
                    Some(self.cx.world().read(&place)?)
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
                let value = if let Some(op) = op {
                    self.binary(*op, old, value)?
                } else {
                    value
                };
                self.cx.world_mut().write(&place, value, false)?;
                Ok(Value::Unit)
            }
            StmtKind::Assert { cond, message } => {
                if let Err(mut failure) =
                    self.predicate(cond, "E_ASSERT_FAILED", "assertion failed".into())
                {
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
                self.push_frame();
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
                self.push_frame();
                self.bind(name.name.clone(), Value::Region(region));
                let result = self.block(body);
                self.pop_frame();
                if let Some(world) = self.cx.world.as_mut() {
                    world.region_exit(task, region);
                }
                result
            }
        };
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
}
