//! @ref LLP 0007#third-iteration--llp-0001019-the-six-composition-improvements — P30 uses a separate thread, World, and broker
use crate::{
    eval::{Evaluator, program::Program},
    fault::{RuntimeResult, Trap},
    heap::Payload,
    instance_message::Message,
    sched::Scheduler,
    value::*,
    world::{FakeCaps, World},
};
use laser_core::Json;
use laser_sema::DefId;
use std::{
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, JoinHandle},
};

pub(crate) struct Instance {
    pub id: u64,
    init: DefId,
    handler: DefId,
    caps: Value,
    worker: Option<Worker>,
    pub faulted: bool,
}
struct Worker {
    send: Sender<Command>,
    receive: Receiver<Reply>,
    handle: Option<JoinHandle<()>>,
}
enum Command {
    Call(Message, Vec<FakeCaps>),
    Close,
}
struct Reply {
    outcome: Result<Option<Message>, ChildFault>,
    adapters: Vec<FakeCaps>,
    trace: Vec<Json>,
}
struct ChildFault {
    code: &'static str,
    message: String,
    abandoned: Vec<String>,
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.send.send(Command::Close);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl World {
    pub(crate) fn instance_event(&mut self, task: TaskId, id: u64, action: &str) {
        self.trace.emit(
            task,
            "instance",
            [("id", (id as i64).into()), ("action", action.into())],
        );
    }
    pub(crate) fn retain_instance_trace(&mut self, id: u64, trace: Vec<Json>) {
        self.instance_traces.entry(id).or_default().extend(trace);
    }
    fn instance_fault(&self, fault: ChildFault) -> Value {
        let abandoned = fault
            .abandoned
            .into_iter()
            .map(|id| Value::Record {
                def: self.type_def("RecoveryId", RECOVERY_ID),
                fields: vec![("id".into(), Value::string(id))],
            })
            .collect();
        Value::err(Value::Enum {
            def: FAULT,
            variant: 0,
            payload: vec![
                Value::string(fault.code),
                Value::string(fault.message),
                Value::List(abandoned),
            ],
        })
    }
    pub(crate) fn instance_closed() -> Value {
        Value::err(Value::Enum {
            def: FAULT,
            variant: 1,
            payload: vec![],
        })
    }
    pub(crate) fn close_instance(&mut self, task: TaskId, resource: ResRef) -> RuntimeResult<()> {
        if let Some(mut instance) = self.instances.remove(&resource) {
            if let Some(worker) = instance.worker.take() {
                let _ = worker.send.send(Command::Close);
                if let Ok(reply) = worker.receive.recv() {
                    merge_adapters(self, reply.adapters);
                    self.retain_instance_trace(instance.id, reply.trace);
                }
            }
            self.instance_event(task, instance.id, "close");
        }
        self.mark_closed(task, resource)
    }
    pub(crate) fn instance_call(
        &mut self,
        task: TaskId,
        resource: ResRef,
        request: Value,
    ) -> RuntimeResult<Value> {
        if !self.is_open(resource) {
            return Ok(Self::instance_closed());
        }
        let request = Message::copy(&self.heap, &request)?;
        let Some(mut instance) = self.instances.remove(&resource) else {
            return Ok(Self::instance_closed());
        };
        self.instance_event(task, instance.id, "call");
        let result = if let Some(worker) = instance.worker.as_mut() {
            worker
                .send
                .send(Command::Call(request, copy_adapters(self)))
                .map_err(|_| Trap::new("E_DOMAIN_INVALID", "child worker disconnected"))?;
            let reply = worker
                .receive
                .recv()
                .map_err(|_| Trap::new("E_DOMAIN_INVALID", "child worker disconnected"))?;
            merge_adapters(self, reply.adapters);
            self.retain_instance_trace(instance.id, reply.trace);
            match reply.outcome {
                Ok(Some(message)) => Value::ok(message.load(&mut self.heap)),
                Ok(None) => Self::instance_closed(),
                Err(fault) => {
                    instance.faulted = true;
                    instance.worker.take();
                    self.instance_event(task, instance.id, "fault");
                    self.instance_fault(fault)
                }
            }
        } else {
            Self::instance_closed()
        };
        self.instances.insert(resource, instance);
        Ok(result)
    }
    pub(crate) fn instance_restart(
        &mut self,
        program: Arc<Program>,
        task: TaskId,
        resource: ResRef,
    ) -> RuntimeResult<Value> {
        if !self.is_open(resource) {
            return Ok(Self::instance_closed());
        }
        let Some(mut instance) = self.instances.remove(&resource) else {
            return Ok(Self::instance_closed());
        };
        if instance.worker.is_some() {
            let old = instance.worker.take().unwrap();
            let _ = old.send.send(Command::Close);
            if let Ok(reply) = old.receive.recv() {
                merge_adapters(self, reply.adapters);
                self.retain_instance_trace(instance.id, reply.trace);
            }
        }
        self.instance_event(task, instance.id, "restart");
        let (worker, reply) = launch(
            program,
            instance.id,
            instance.init,
            instance.handler,
            instance.caps.clone(),
            copy_adapters(self),
            self.call_limit,
            self.test_mode,
        )?;
        merge_adapters(self, reply.adapters);
        self.retain_instance_trace(instance.id, reply.trace);
        let result = match reply.outcome {
            Ok(_) => {
                instance.worker = Some(worker);
                instance.faulted = false;
                Value::ok(Value::Unit)
            }
            Err(fault) => {
                instance.faulted = true;
                self.instance_event(task, instance.id, "fault");
                self.instance_fault(fault)
            }
        };
        self.instances.insert(resource, instance);
        Ok(result)
    }
    pub(crate) fn instance_spawn(
        &mut self,
        program: Arc<Program>,
        task: TaskId,
        init: Value,
        handler: Value,
        caps: Value,
    ) -> RuntimeResult<Value> {
        let Value::Function {
            def: Some(init), ..
        } = init
        else {
            return Err(Trap::new(
                "E_OBJECT_ACROSS_INSTANCE",
                "init must be a function item",
            ));
        };
        let Value::Function {
            def: Some(handler), ..
        } = handler
        else {
            return Err(Trap::new(
                "E_OBJECT_ACROSS_INSTANCE",
                "handler must be a function item",
            ));
        };
        validate_caps(&caps, self.caps.len())?;
        let id = self.next_instance;
        self.next_instance += 1;
        self.instance_event(task, id, "spawn");
        let (worker, reply) = launch(
            program,
            id,
            init,
            handler,
            caps.clone(),
            copy_adapters(self),
            self.call_limit,
            self.test_mode,
        )?;
        merge_adapters(self, reply.adapters);
        self.retain_instance_trace(id, reply.trace);
        match reply.outcome {
            Ok(_) => {
                let resource =
                    self.open_resource(task, self.type_def("Instance", INSTANCE), vec![], false);
                self.instances.insert(
                    resource,
                    Instance {
                        id,
                        init,
                        handler,
                        caps,
                        worker: Some(worker),
                        faulted: false,
                    },
                );
                Ok(Value::ok(Value::Resource(resource)))
            }
            Err(fault) => {
                self.instance_event(task, id, "fault");
                Ok(self.instance_fault(fault))
            }
        }
    }
}
fn validate_caps(value: &Value, sets: usize) -> RuntimeResult<()> {
    match value {
        Value::Record { fields, .. } => {
            for (_, v) in fields {
                validate_caps(v, sets)?;
            }
            Ok(())
        }
        Value::Cap(cap) if cap.set < sets => Ok(()),
        _ => Err(Trap::new(
            "E_OBJECT_ACROSS_INSTANCE",
            "Caps must contain broker-issued adapters",
        )),
    }
}
fn copy_adapters(world: &World) -> Vec<FakeCaps> {
    world
        .caps
        .iter()
        .map(|cap| {
            let mut cap = cap.clone();
            // Adapter scripts contain owned protocol values, never application roots.
            cap.pending.clear();
            cap
        })
        .collect()
}
fn merge_adapters(world: &mut World, adapters: Vec<FakeCaps>) {
    for (target, mut updated) in world.caps.iter_mut().zip(adapters) {
        // Parent operations belong to its scheduler; child ids never enter it.
        updated.pending = std::mem::take(&mut target.pending);
        *target = updated;
    }
}
fn launch(
    program: Arc<Program>,
    id: u64,
    init: DefId,
    handler: DefId,
    caps: Value,
    adapters: Vec<FakeCaps>,
    limit: usize,
    test_mode: bool,
) -> RuntimeResult<(Worker, Reply)> {
    let (send, receive) = mpsc::channel();
    let (replies, results) = mpsc::channel();
    let handle = thread::Builder::new()
        .name(format!("laser-instance-{id}"))
        .spawn(move || {
            let mut world = World::new(format!("instance-{id}"), test_mode);
            program.configure_world(&mut world);
            world.call_limit = limit;
            world.caps = adapters;
            for cap in &mut world.caps {
                if cap.host_epoch.is_some() {
                    cap.host_epoch = Some(std::time::Instant::now());
                }
            }
            let mut scheduler = Scheduler::new(world);
            let p = program.clone();
            let root = scheduler.spawn_root(Box::new(move |cx| {
                Evaluator::new(p, cx).run_function(init, vec![caps])
            }));
            let initial = drive(&mut scheduler, root);
            let mut state = match initial {
                Ok(state) => {
                    let place = scheduler.world_mut().heap.cell(state);
                    scheduler
                        .world_mut()
                        .roots
                        .insert("instance-state".into(), Value::Frozen(place.root));
                    place
                }
                Err(trap) => {
                    let reply = abandon(&mut scheduler, Some(trap));
                    let _ = replies.send(reply);
                    return;
                }
            };
            let mut offset = 0;
            let _ = replies.send(reply(&mut scheduler, Ok(None), &mut offset));
            while let Ok(command) = receive.recv() {
                match command {
                    Command::Close => {
                        let _ = replies.send(abandon(&mut scheduler, None));
                        return;
                    }
                    Command::Call(request, adapters) => {
                        merge_adapters(scheduler.world_mut(), adapters);
                        let request = request.load(&mut scheduler.world_mut().heap);
                        let p = program.clone();
                        let owner = state.clone();
                        let root = scheduler.spawn_root(Box::new(move |cx| {
                            let mark = cx.world().reservation_mark();
                            let mut evaluator = Evaluator::new(p, cx);
                            let outcome = evaluator
                                .run_instance_handler(handler, owner, request)
                                .and_then(|result| {
                                    if matches!(result, Value::Future(_)) {
                                        evaluator.run_future(result)
                                    } else {
                                        Ok(result)
                                    }
                                });
                            if let Some(world) = evaluator.cx.world.as_mut() {
                                world.release_call_reservations(mark);
                            }
                            outcome
                        }));
                        match drive(&mut scheduler, root)
                            .and_then(|v| Message::copy(&scheduler.world().heap, &v))
                        {
                            Ok(message) => {
                                let _ = replies.send(reply(
                                    &mut scheduler,
                                    Ok(Some(message)),
                                    &mut offset,
                                ));
                            }
                            Err(trap) => {
                                let mut result = abandon(&mut scheduler, Some(trap));
                                result.trace = result.trace.into_iter().skip(offset).collect();
                                let _ = replies.send(result);
                                return;
                            }
                        }
                        state.loans.clear();
                    }
                }
            }
            let _ = abandon(&mut scheduler, None);
        })
        .map_err(|e| Trap::new("E_DOMAIN_INVALID", format!("cannot start child: {e}")))?;
    let worker = Worker {
        send,
        receive: results,
        handle: Some(handle),
    };
    let reply = worker
        .receive
        .recv()
        .map_err(|_| Trap::new("E_DOMAIN_INVALID", "child initialization disconnected"))?;
    Ok((worker, reply))
}
fn drive(scheduler: &mut Scheduler, root: RuntimeResult<TaskId>) -> RuntimeResult<Value> {
    let root = root?;
    scheduler.run_until_idle()?;
    if let Some(trap) = &scheduler.world().failure {
        return Err(trap.clone());
    }
    let result = scheduler
        .result(root)
        .cloned()
        .ok_or_else(|| Trap::new("E_ASYNC_STALLED", "child call has no runnable completion"))?;
    if result.is_ok() {
        let resource = scheduler.world().schedule.tasks[&root].resource;
        scheduler.world_mut().mark_closed(root, resource)?;
    }
    result
}
fn reply(
    scheduler: &mut Scheduler,
    outcome: Result<Option<Message>, ChildFault>,
    offset: &mut usize,
) -> Reply {
    let world = scheduler.world();
    let trace = world.trace.records[*offset..].to_vec();
    *offset = world.trace.records.len();
    Reply {
        outcome,
        adapters: copy_adapters(world),
        trace,
    }
}
fn abandon(scheduler: &mut Scheduler, trap: Option<Trap>) -> Reply {
    // @ref LLP 0001.019#5-failure-isolation-a-child-instance-as-a-library-construct — broker retirement never invokes damaged Laser cleanup
    let world = scheduler.world_mut();
    let abandoned: Vec<_> = world
        .obligations
        .values()
        .map(|o| o.recovery.clone())
        .collect();
    for recovery in &abandoned {
        world.trace.emit(
            0,
            "obligation",
            [
                ("action", "abandoned".into()),
                ("recovery_id", recovery.clone().into()),
            ],
        );
    }
    let pending: Vec<_> = world
        .operations
        .iter()
        .filter(|(_, o)| !o.retired)
        .map(|(id, _)| *id)
        .collect();
    for op in pending {
        world.detach_fetch(op);
        world.complete(op, Value::cancelled(false));
    }
    for r in world.heap.slots.iter_mut() {
        if let Payload::Resource(resource) = &mut r.payload {
            resource.closed = true;
            resource.fenced = true;
        }
    }
    let outcome = trap.map_or(Ok(None), |t| {
        Err(ChildFault {
            code: t.code,
            message: t.message,
            abandoned,
        })
    });
    let mut offset = 0;
    reply(scheduler, outcome, &mut offset)
}
