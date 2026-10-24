use super::{EvalResult, Evaluator};
use crate::{fault::Trap, sched::Wait, value::*};

impl Evaluator<'_> {
    pub(super) fn await_runtime(&mut self, resource: ResRef, operation: &str) -> EvalResult {
        let task = self.cx.task;
        self.temp_push(Value::Resource(resource));
        let result = (|| match operation {
            "resolve" => self.resolve_obligation(resource),
            "resolver_drain" => {
                let output = self.temp_len();
                self.temp_push(Value::List((vec![]).into()));
                let result = (|| {
                    loop {
                        let next = self
                            .cx
                            .world()
                            .resolvers
                            .get(&resource)
                            .ok_or_else(|| Trap::type_error("Resolver"))?
                            .front()
                            .copied();
                        let Some(next) = next else {
                            break;
                        };
                        let result = self.resolve_obligation(next)?;
                        if result.is_err() {
                            return Ok(Value::cancelled(false));
                        }
                        let Value::Enum { payload, .. } = result else {
                            return Err(Trap::type_error("resolution result").into());
                        };
                        let Value::List(values) = &mut self.task_mut().operands[output] else {
                            unreachable!()
                        };
                        values.extend(payload);
                    }
                    Ok(Value::ok(self.operand(output).clone()))
                })();
                self.temp_truncate(output);
                result
            }
            "timer" => {
                let (cap, due) = *self
                    .cx
                    .world()
                    .timers
                    .get(&resource)
                    .ok_or_else(|| Trap::type_error("Timer"))?;
                if !self.cx.world().is_open(resource) {
                    return Ok(Value::cancelled(false));
                }
                self.cx.world_mut().effect(task, cap, "wait", &[]);
                let order = self.cx.world().schedule.timer_order;
                self.cx.world_mut().schedule.timer_order += 1;
                let result = self.cx.suspend(
                    Wait::Timer {
                        resource,
                        cap,
                        due,
                        order,
                    },
                    self.roots(),
                )?;
                self.cx.world_mut().mark_closed(task, resource)?;
                Ok(result)
            }
            "scope_cancel" => Ok(self.cx.suspend(Wait::ScopeCancel(resource), self.roots())?),
            "scope_drain" => {
                let children = self.cx.world().heap.resource(resource)?.children.clone();
                for child in children {
                    if child == task {
                        continue;
                    }
                    let result = self.cx.join(child, false, self.roots())?;
                    if result.is_err() {
                        return Ok(Value::cancelled(false));
                    }
                }
                Ok(Value::ok(Value::Unit))
            }
            _ => Err(Trap::unsupported(operation).into()),
        })();
        self.temp_pop();
        result
    }
    fn resolve_obligation(&mut self, resource: ResRef) -> EvalResult {
        let task = self.cx.task;
        let cap = self
            .cx
            .world()
            .obligations
            .get(&resource)
            .ok_or_else(|| Trap::new("E_USE_AFTER_MOVE", "obligation already discharged"))?
            .cap;
        self.cx
            .world_mut()
            .effect(task, cap, "resolve", &[Value::Resource(resource)]);
        let order = self.cx.world().schedule.timer_order;
        self.cx.world_mut().schedule.timer_order += 1;
        Ok(self.cx.suspend(
            Wait::Resolution {
                cap,
                resource,
                order,
            },
            self.roots(),
        )?)
    }
    pub(super) fn list_callback(&mut self, name: &str, operand: usize) -> EvalResult {
        let Value::List(xs) = self.intrinsic_arg(operand, 0)?.clone() else {
            return Err(Trap::type_error("List").into());
        };
        let callback = self
            .intrinsic_arg(operand, if name == "list.fold" { 2 } else { 1 })?
            .clone();
        if name == "list.sort_by" {
            // @ref LLP 0007#build-9-author-frictions--2026-10-24 — P69: stable bounded work, explicit callback failures
            let mut xs = xs;
            let mut scratch = xs.clone();
            let mut width = 1;
            while width < xs.len() {
                for lo in (0..xs.len()).step_by(width * 2) {
                    let mid = (lo + width).min(xs.len());
                    let hi = (mid + width).min(xs.len());
                    let (mut a, mut b) = (lo, mid);
                    for slot in &mut scratch[lo..hi] {
                        let left = if a == mid {
                            false
                        } else if b == hi {
                            true
                        } else {
                            let order = self
                                .call_value(callback.clone(), vec![xs[a].clone(), xs[b].clone()])?;
                            let Value::Enum { variant, .. } = order else {
                                return Err(Trap::type_error("Ordering").into());
                            };
                            variant != 2
                        };
                        *slot = if left {
                            let value = xs[a].clone();
                            a += 1;
                            value
                        } else {
                            let value = xs[b].clone();
                            b += 1;
                            value
                        };
                    }
                }
                std::mem::swap(&mut xs, &mut scratch);
                width *= 2;
            }
            let Value::Tuple(args) = &mut self.task_mut().operands[operand] else {
                unreachable!()
            };
            args[0] = Value::List(xs);
            return Ok(Value::Unit);
        }
        let acc = self.temp_len();
        self.temp_push(if name == "list.fold" {
            self.intrinsic_arg(operand, 1)?.clone()
        } else {
            Value::Unit
        });
        let result = (|| {
            for x in xs {
                let args = if name == "list.fold" {
                    vec![self.operand(acc).clone(), x.clone()]
                } else {
                    vec![x.clone()]
                };
                let value = self.call_value(callback.clone(), args)?;
                match name {
                    "list.fold" => self.task_mut().operands[acc] = value,
                    "list.find" if value.as_bool()? => return Ok(Value::some(x)),
                    _ => {}
                }
            }
            Ok(match name {
                "list.fold" => self.operand(acc).clone(),
                "list.find" => Value::none(),
                _ => Value::Unit,
            })
        })();
        self.temp_truncate(acc);
        result
    }
}
