//! @ref LLP 0001.002#88-resources — retirement and commitment obligations have different owners
use crate::{
    fault::{RuntimeResult, Trap},
    heap::Payload,
    sched::{TaskState, Wait},
    value::*,
    world::World,
};

#[derive(Debug)]
pub struct Obligation {
    pub cap: CapRef,
    pub recovery: String,
    pub resolver: Option<ResRef>,
}

impl World {
    pub(crate) fn unknown(&mut self, op: u64) -> Value {
        let resource = if let Some(r) = self.operations[&op].unresolved {
            r
        } else {
            let task = self.operations[&op].task;
            let cap = self.operations[&op].cap;
            let r =
                self.open_resource(task, self.type_def("Unresolved", UNRESOLVED), vec![], false);
            self.obligations.insert(
                r,
                Obligation {
                    cap,
                    recovery: if self.domain.contains("/instance-") {
                        format!("{}:{}:{op}", self.domain, self.generation)
                    } else {
                        format!("{}:{op}", self.generation)
                    },
                    resolver: None,
                },
            );
            self.operations.get_mut(&op).unwrap().unresolved = Some(r);
            r
        };
        Value::err(Value::Enum {
            def: OP_ERROR,
            variant: 2,
            payload: vec![Value::Resource(resource)],
        })
    }
    pub(crate) fn operation_result(&mut self, op: u64, result: Value) -> Value {
        if !self.operations[&op].write {
            return result;
        }
        // The fake's Unit marker means a lost acknowledgement, not a fabricated reply.
        if matches!(result, Value::Unit) {
            return self.unknown(op);
        }
        if let Value::Enum {
            def: RESULT,
            variant,
            mut payload,
        } = result
        {
            if variant == 1 {
                return Value::err(Value::Enum {
                    def: OP_ERROR,
                    variant: 0,
                    payload,
                });
            }
            if let Some(value) = payload.pop() {
                let value = match value {
                    Value::Frozen(r) => self
                        .heap
                        .read(&crate::place::Place::root(r))
                        .unwrap_or(Value::Unit),
                    other => other,
                };
                if let Value::Record { fields, .. } = value {
                    let receipt = self.heap.frozen(Value::Record {
                        def: self.type_def("Receipt", RECEIPT),
                        fields,
                    });
                    return Value::ok(receipt);
                }
                return Value::ok(value);
            }
        }
        Value::Unit
    }
    pub(crate) fn cancel_wait(&mut self, wait: &Wait) -> Value {
        match wait {
            Wait::Fetch(op) => {
                let write = self.operations[op].write;
                self.detach_fetch(*op);
                if write {
                    self.unknown(*op)
                } else {
                    Value::cancelled(true)
                }
            }
            Wait::Resolution { resource, .. } => Value::err(Value::Resource(*resource)),
            _ => Value::cancelled(false),
        }
    }
    pub(crate) fn discharge(&mut self, task: TaskId, resource: ResRef) -> RuntimeResult<()> {
        let obligation = self
            .obligations
            .remove(&resource)
            .ok_or_else(|| Trap::new("E_USE_AFTER_MOVE", "obligation already discharged"))?;
        if let Some(resolver) = obligation.resolver {
            if let Some(pending) = self.resolvers.get_mut(&resolver) {
                pending.retain(|r| *r != resource);
            }
        }
        if let Some(resolver) = obligation.resolver {
            self.heap
                .resource_mut(resolver)?
                .retained
                .retain(|r| *r != resource);
        }
        self.mark_closed(task, resource)
    }
    pub(crate) fn resolve_ready(&mut self, set: usize) {
        let mut waiters: Vec<_> = self
            .schedule
            .tasks
            .iter()
            .filter_map(|(task, t)| {
                if let TaskState::Parked(Wait::Resolution {
                    cap,
                    resource,
                    order,
                }) = t.state
                {
                    if cap.set == set {
                        return Some((order, *task, resource));
                    }
                }
                None
            })
            .collect();
        waiters.sort_by_key(|(order, _, _)| *order);
        for (_, task, resource) in waiters {
            let Some(answer) = self.caps[set].resolutions.pop_front() else {
                break;
            };
            if self.discharge(task, resource).is_ok() {
                self.schedule.wake(task, Value::ok(answer));
            }
        }
    }
    pub(crate) fn check_resource_close(
        &mut self,
        task: TaskId,
        resource: ResRef,
    ) -> RuntimeResult<()> {
        if self.obligations.contains_key(&resource) {
            return Err(Trap::new(
                "E_RESOURCE_UNCLOSED",
                "an unresolved obligation cannot be closed; resolve, transfer, or accept it",
            ));
        }
        if let Some(pending) = self.resolvers.get(&resource) {
            if !pending.is_empty() {
                return Err(Trap::new(
                    "E_RESOURCE_UNCLOSED",
                    format!("resolver has {} pending obligations", pending.len()),
                ));
            }
        }
        if self.timers.contains_key(&resource) {
            let ids: Vec<_> = self.schedule.tasks.iter().filter_map(|(id,t)| matches!(t.state, TaskState::Parked(Wait::Timer { resource: r, .. }) if r == resource).then_some(*id)).collect();
            for id in ids {
                self.schedule.wake(id, Value::cancelled(false));
            }
            self.trace.emit(
                task,
                "effect",
                [
                    ("capability", "Timer".into()),
                    ("operation", "close".into()),
                ],
            );
        }
        Ok(())
    }
    pub(crate) fn check_abandoned_obligations(
        &self,
        returned: Option<&Value>,
    ) -> RuntimeResult<()> {
        if self.obligations.is_empty() {
            return Ok(());
        }
        let mut roots = self.execution_roots();
        if let Some(v) = returned {
            v.references(&mut roots);
        }
        let (reachable, _) = self.heap.reachable(&roots, usize::MAX);
        if self
            .obligations
            .keys()
            .any(|r| !reachable.contains(&r.index))
        {
            Err(Trap::new(
                "E_RESOURCE_UNCLOSED",
                "an unresolved obligation cannot be dropped; resolve, transfer, or accept it",
            ))
        } else {
            Ok(())
        }
    }
    pub(crate) fn check_obligations(&self) -> RuntimeResult<()> {
        if self.obligations.is_empty() {
            Ok(())
        } else {
            Err(Trap::new(
                "E_RESOURCE_UNCLOSED",
                format!(
                    "{} unresolved obligations remain; resolve, transfer, or accept them",
                    self.obligations.len()
                ),
            ))
        }
    }
    pub(crate) fn runtime_future(&mut self, resource: ResRef, operation: &str) -> Value {
        Value::Future(
            self.heap
                .alloc(Payload::Future(Some(crate::heap::FutureKind::Runtime {
                    resource,
                    operation: operation.into(),
                }))),
        )
    }
}
