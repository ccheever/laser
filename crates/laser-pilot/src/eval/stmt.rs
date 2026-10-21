use super::{EvalResult, Evaluator, Flow};
use crate::{fault::Trap, place::Place, value::Value};
use laser_syntax::ast::*;

impl Evaluator<'_> {
    pub(crate) fn block(&mut self, block: &Block) -> EvalResult {
        self.env.push(Default::default());
        let mut cleanups = Vec::<Place>::new();
        let mut result = (|| {
            let mut value = Value::Unit;
            for stmt in &block.stmts {
                value = self.stmt(stmt, &mut cleanups)?;
            }
            Ok(value)
        })();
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
        if let Ok(v) | Err(Flow::Return(v)) | Err(Flow::Break(_, v)) = &result {
            self.temporaries.push(v.clone());
        } else {
            self.temporaries.push(Value::Unit);
        }
        if self.cx.world.is_none() {
            self.temporaries.pop();
            self.env.pop();
            return result;
        }
        for place in cleanups.into_iter().rev() {
            if let Ok(value) = self.cx.world().read(&place) {
                if let Some(resource) = value.reference() {
                    let cleanup = if matches!(result, Err(Flow::Trap(_))) {
                        // @ref LLP 0001.002#10-errors-assertions-and-traps — never run application cleanup in damaged state
                        let task = self.cx.task;
                        self.cx
                            .world_mut()
                            .mark_closed(task, resource)
                            .map_err(Flow::from)
                    } else {
                        self.close_value(value).map(|_| ())
                    };
                    if let Err(error) = cleanup {
                        if result.is_ok()
                            || matches!(
                                result,
                                Err(Flow::Return(_))
                                    | Err(Flow::Break(_, _))
                                    | Err(Flow::Continue(_))
                            )
                        {
                            result = Err(error);
                        }
                    }
                }
            }
        }
        self.temporaries.pop();
        self.env.pop();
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
                let value = self.expr(value)?;
                let value = if let Some(op) = op {
                    self.binary(*op, old.expect("compound operand"), value)?
                } else {
                    value
                };
                self.cx.world_mut().write(&place, value, false)?;
                Ok(Value::Unit)
            }
            StmtKind::Assert { cond, message } => {
                if !self.expr(cond)?.as_bool()? {
                    let message = if let Some(message) = message {
                        let value = self.expr(message)?;
                        self.display(&value)
                    } else {
                        "assertion failed".into()
                    };
                    return Err(Trap::new("E_ASSERT_FAILED", message).at(stmt.span).into());
                }
                Ok(Value::Unit)
            }
            StmtKind::Provide { bindings, body } => {
                let mut values = vec![];
                for binding in bindings {
                    values.push((binding.name.name.clone(), self.expr(&binding.value)?));
                }
                self.env.push(Default::default());
                for (name, value) in values {
                    self.bind(name, value);
                }
                let result = self.block(body);
                self.env.pop();
                result
            }
            StmtKind::Region { name, body } => {
                let task = self.cx.task;
                let region = self.cx.world_mut().region_enter(task);
                self.env.push(Default::default());
                self.bind(name.name.clone(), Value::Region(region));
                let result = self.block(body);
                self.env.pop();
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
