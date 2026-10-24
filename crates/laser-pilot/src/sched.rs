use crate::{
    fault::{RuntimeResult, Trap},
    heap::FutureKind,
    place::Environment,
    value::*,
    world::World,
};
use laser_core::Json;
use laser_sema::DefId;
use std::{
    collections::{BTreeMap, VecDeque},
    sync::mpsc::{self, Receiver, Sender},
    thread::{self, JoinHandle},
};

#[derive(Clone, Debug)]
pub enum Wait {
    Yield,
    Timer {
        resource: ResRef,
        cap: CapRef,
        due: i128,
        order: u64,
    },
    Resolution {
        cap: CapRef,
        resource: ResRef,
        order: u64,
    },
    ScopeCancel(ResRef),
    Fetch(u64),
    Sleep {
        cap: CapRef,
        due: i128,
        order: u64,
    },
    Join {
        task: TaskId,
        drain: bool,
    },
}

#[derive(Clone, Debug)]
pub enum TaskState {
    Runnable,
    Running,
    Parked(Wait),
    Done(RuntimeResult<Value>),
}

#[derive(Clone, Debug)]
pub struct TaskRecord {
    // Scheduler identities are weak; frames, operands and unconsumed outcomes are roots.
    pub scope: Option<ResRef>,
    pub resource: ResRef,
    pub state: TaskState,
    pub cancelled: bool,
    pub delivery: Option<RuntimeResult<Value>>,
    pub waiting: Option<Wait>,
    pub roots: Vec<HeapRef>,
    pub frames: Vec<Environment>,
    pub operands: Vec<Value>,
    pub place_operands: Vec<crate::place::Place>,
    pub start: Option<FutureKind>,
    pub join_pending: bool,
}

pub type TaskBody = Box<dyn FnOnce(&mut TaskContext) -> RuntimeResult<Value> + Send + 'static>;

#[derive(Default)]
pub struct ScheduleState {
    pub tasks: BTreeMap<TaskId, TaskRecord>,
    pub runnable: VecDeque<TaskId>,
    pub(crate) pending: Vec<(TaskId, TaskBody)>,
    next: u64,
    pub(crate) timer_order: u64,
}

impl ScheduleState {
    fn wake_result(&mut self, task: TaskId, result: RuntimeResult<Value>) {
        self.wake(task, Value::Unit);
        if let Some(record) = self.tasks.get_mut(&task) {
            record.delivery = Some(result);
        }
    }
    pub(crate) fn wake(&mut self, task: TaskId, value: Value) {
        let Some(record) = self.tasks.get_mut(&task) else {
            return;
        };
        if matches!(record.state, TaskState::Done(_)) {
            return;
        }
        record.delivery = Some(Ok(value));
        record.state = TaskState::Runnable;
        if !self.runnable.contains(&task) {
            self.runnable.push_back(task);
        }
    }
}

impl World {
    pub fn spawn(
        &mut self,
        owner: TaskId,
        scope: Option<ResRef>,
        roots: Vec<HeapRef>,
        body: TaskBody,
    ) -> RuntimeResult<TaskId> {
        self.enter(owner)?;
        if let Some(scope) = scope {
            if !self.is_open(scope) {
                return Err(Trap::unsupported("cannot spawn in a closed scope"));
            }
        }
        let id = self.schedule.next;
        self.schedule.next += 1;
        let resource = self.open_resource(
            owner,
            self.type_def("Task", DefId(u32::MAX - 11)),
            vec![],
            false,
        );
        self.heap.resource_mut(resource)?.task = Some(id);
        self.heap.resource_mut(resource)?.retained = roots.clone();
        if let Some(scope) = scope {
            let scope = self.heap.resource_mut(scope)?;
            scope.children.push(id);
            scope.resources.push(resource);
        }
        self.schedule.tasks.insert(
            id,
            TaskRecord {
                scope,
                resource,
                state: TaskState::Runnable,
                cancelled: false,
                delivery: None,
                waiting: None,
                roots,
                frames: vec![],
                operands: vec![],
                place_operands: vec![],
                start: None,
                join_pending: false,
            },
        );
        self.schedule.runnable.push_back(id);
        self.schedule.pending.push((id, body));
        self.task_event(owner, id, "spawn");
        Ok(id)
    }
    pub fn task_event(&mut self, executing: TaskId, id: TaskId, action: &str) {
        let scope = self
            .schedule
            .tasks
            .get(&id)
            .and_then(|t| t.scope)
            .map(|s| Json::from(s.index as i64))
            .unwrap_or(Json::Null);
        self.trace.emit(
            executing,
            "task",
            [
                ("id", (id as i64).into()),
                ("action", action.into()),
                ("scope", scope),
            ],
        );
    }
    pub fn cancel(&mut self, by: TaskId, id: TaskId) {
        let Some(task) = self.schedule.tasks.get_mut(&id) else {
            return;
        };
        if task.cancelled || matches!(task.state, TaskState::Done(_)) {
            return;
        }
        task.cancelled = true;
        let state = task.state.clone();
        self.task_event(by, id, "cancel");
        if let TaskState::Parked(wait) = state {
            if !matches!(wait, Wait::Join { drain: true, .. }) {
                let value = self.cancel_wait(&wait);
                self.schedule.wake(id, value);
            }
        }
    }
    pub fn cancel_scope(&mut self, by: TaskId, scope: ResRef) -> RuntimeResult<()> {
        self.cancelled_scopes.insert(scope);
        let waiters: Vec<_> = self
            .schedule
            .tasks
            .iter()
            .filter_map(|(id, t)| {
                matches!(t.state,TaskState::Parked(Wait::ScopeCancel(r)) if r == scope)
                    .then_some(*id)
            })
            .collect();
        for id in waiters {
            self.schedule.wake(id, Value::cancelled(false));
        }
        let ids = self.heap.resource(scope)?.children.clone();
        for id in ids {
            self.cancel(by, id);
        }
        Ok(())
    }
}

struct Grant {
    world: World,
    value: RuntimeResult<Value>,
}
struct Event {
    task: TaskId,
    world: World,
    reason: Reason,
}
enum Reason {
    Suspend(Wait),
    End(RuntimeResult<Value>),
}
struct TaskThread {
    send: Sender<Grant>,
    handle: JoinHandle<()>,
}

pub struct TaskContext {
    pub task: TaskId,
    pub world: Option<World>,
    send: Sender<Event>,
    receive: Receiver<Grant>,
}

impl TaskContext {
    pub fn world(&self) -> &World {
        self.world.as_ref().expect("task owns baton")
    }
    pub fn world_mut(&mut self) -> &mut World {
        self.world.as_mut().expect("task owns baton")
    }
    // @ref LLP 0007#architecture — the entire world crosses at each await
    pub fn suspend(&mut self, wait: Wait, roots: Vec<HeapRef>) -> RuntimeResult<Value> {
        let id = self.task;
        self.world_mut()
            .schedule
            .tasks
            .get_mut(&id)
            .expect("running task")
            .roots = roots;
        let world = self.world.take().expect("task owns baton");
        self.send
            .send(Event {
                task: id,
                world,
                reason: Reason::Suspend(wait),
            })
            .map_err(|_| Trap::unsupported("scheduler stopped"))?;
        let grant = self
            .receive
            .recv()
            .map_err(|_| Trap::unsupported("scheduler stopped"))?;
        self.world = Some(grant.world);
        grant.value
    }
    pub fn yield_now(&mut self) -> RuntimeResult<Value> {
        let roots = self.world().schedule.tasks[&self.task].roots.clone();
        self.suspend(Wait::Yield, roots)
    }
    pub fn fetch(
        &mut self,
        cap: CapRef,
        request: Value,
        roots: Vec<HeapRef>,
    ) -> RuntimeResult<Value> {
        let id = self.task;
        if self.world().schedule.tasks[&id].cancelled {
            let write = matches!(&request, Value::Record {fields,..} if fields.iter().any(|(n,v)| n == "method" && v.as_str().is_ok_and(|m| m != "GET")));
            return Ok(if write {
                Value::err(Value::Enum {
                    def: OP_ERROR,
                    variant: 1,
                    payload: vec![],
                })
            } else {
                Value::cancelled(true)
            });
        }
        let op = self.world_mut().submit_fetch(id, cap, request);
        self.suspend(Wait::Fetch(op), roots)
    }
    pub fn sleep(&mut self, cap: CapRef, ms: i128, roots: Vec<HeapRef>) -> RuntimeResult<Value> {
        if ms < 0 {
            return Err(Trap::new("E_OVERFLOW", "negative sleep duration"));
        }
        let task = self.task;
        let world = self.world_mut();
        world.effect(task, cap, "sleep", &[Value::int(ms)]);
        let due = world
            .clock_now(cap.set)
            .checked_add(ms)
            .ok_or_else(|| Trap::new("E_OVERFLOW", "timer overflow"))?;
        crate::numbers::checked(laser_sema::types::IntKind::I53, due)?;
        let order = world.schedule.timer_order;
        world.schedule.timer_order += 1;
        self.suspend(Wait::Sleep { cap, due, order }, roots)
    }
    pub fn join(&mut self, task: TaskId, drain: bool, roots: Vec<HeapRef>) -> RuntimeResult<Value> {
        self.suspend(Wait::Join { task, drain }, roots)
    }
    pub fn close_resource(&mut self, r: ResRef, roots: Vec<HeapRef>) -> RuntimeResult<()> {
        let task = self.task;
        self.world_mut().check_resource_close(task, r)?;
        let resource = self.world().heap.resource(r)?;
        if resource.closed {
            return Ok(());
        }
        let (is_scope, child, children, resources) = (
            resource.is_scope,
            resource.task,
            resource.children.clone(),
            resource.resources.clone(),
        );
        self.world_mut().heap.resource_mut(r)?.fenced = true;
        let mut failure = None;
        if is_scope {
            self.world_mut().cancel_scope(task, r)?;
            // @ref LLP 0001.002#11-async-tasks-and-cancellation — join in spawn order after fencing
            for child in children {
                if child == task {
                    continue;
                }
                if let Err(error) = self.join(child, true, roots.clone()) {
                    if self.world.is_none() {
                        return Err(error);
                    }
                    failure.get_or_insert(error);
                }
                let child_resource = self.world().schedule.tasks[&child].resource;
                self.world_mut().mark_closed(task, child_resource)?;
            }
            for child in resources {
                if self.world().heap.resource(child)?.task == Some(task) {
                    continue;
                }
                if let Err(error) = self.close_resource(child, roots.clone()) {
                    if self.world.is_none() {
                        return Err(error);
                    }
                    failure.get_or_insert(error);
                }
            }
        } else if let Some(child) = child {
            // Closing the owner detaches synchronously; the scope still drains the child.
            self.world_mut().cancel(task, child);
        }
        self.world_mut().mark_closed(task, r)?;
        failure.map_or(Ok(()), Err)
    }
}

pub struct Scheduler {
    world: Option<World>,
    threads: BTreeMap<TaskId, TaskThread>,
    send: Sender<Event>,
    receive: Receiver<Event>,
}

impl Scheduler {
    pub fn new(world: World) -> Self {
        let (send, receive) = mpsc::channel();
        Self {
            world: Some(world),
            threads: BTreeMap::new(),
            send,
            receive,
        }
    }
    pub fn world(&self) -> &World {
        self.world.as_ref().expect("scheduler owns baton")
    }
    pub fn world_mut(&mut self) -> &mut World {
        self.world.as_mut().expect("scheduler owns baton")
    }
    pub fn spawn_root(&mut self, body: TaskBody) -> RuntimeResult<TaskId> {
        self.world_mut().spawn(0, None, vec![], body)
    }
    fn start_pending(&mut self) -> RuntimeResult<()> {
        let pending = std::mem::take(&mut self.world_mut().schedule.pending);
        for (task, body) in pending {
            let (send, receive) = mpsc::channel::<Grant>();
            let events = self.send.clone();
            let handle = thread::Builder::new()
                .name(format!("laser-task-{task}"))
                .stack_size(256 << 20)
                .spawn(move || {
                    let Ok(grant) = receive.recv() else {
                        return;
                    };
                    let mut cx = TaskContext {
                        task,
                        world: Some(grant.world),
                        send: events.clone(),
                        receive,
                    };
                    let result = body(&mut cx);
                    if let Some(world) = cx.world.take() {
                        let _ = events.send(Event {
                            task,
                            world,
                            reason: Reason::End(result),
                        });
                    }
                })
                .map_err(|e| Trap::unsupported(format!("could not start task thread: {e}")))?;
            self.threads.insert(task, TaskThread { send, handle });
        }
        Ok(())
    }
    pub fn step(&mut self, task: TaskId) -> RuntimeResult<bool> {
        self.world_mut().enter(task)?;
        self.start_pending()?;
        if !self
            .world()
            .schedule
            .tasks
            .get(&task)
            .is_some_and(|t| matches!(t.state, TaskState::Runnable))
        {
            return Ok(false);
        }
        let mut world = self.world.take().expect("scheduler owns baton");
        world.schedule.runnable.retain(|id| *id != task);
        let record = world.schedule.tasks.get_mut(&task).expect("selected task");
        record.state = TaskState::Running;
        let mut value = record.delivery.take().unwrap_or(Ok(Value::Unit));
        let waiting = record.waiting.take();
        let cancelled = record.cancelled;
        if cancelled {
            if let Some(wait) = waiting {
                // A submitted write's delivered commitment knowledge is final. Cancellation
                // cannot turn a receipt into noncommitment or create a second obligation.
                let preserve = matches!(
                    wait,
                    Wait::Join { drain: true, .. } | Wait::Resolution { .. }
                ) || matches!(wait,Wait::Fetch(op) if world.operations[&op].write);
                if !preserve {
                    value = Ok(world.cancel_wait(&wait));
                }
            }
        }
        world.task_event(task, task, "resume");
        if let Err(e) = self.threads[&task].send.send(Grant { world, value }) {
            self.world = Some(e.0.world);
            return Err(Trap::unsupported("task thread stopped"));
        }
        let event = self
            .receive
            .recv()
            .map_err(|_| Trap::unsupported("task did not return baton"))?;
        self.world = Some(event.world);
        match event.reason {
            Reason::Suspend(wait) => self.park(event.task, wait)?,
            Reason::End(result) => self.finish(event.task, result),
        }
        Ok(true)
    }
    fn park(&mut self, id: TaskId, wait: Wait) -> RuntimeResult<()> {
        let world = self.world_mut();
        world.task_event(id, id, "suspend");
        let record = world.schedule.tasks.get_mut(&id).expect("task exists");
        record.waiting = Some(wait.clone());
        record.state = TaskState::Parked(wait.clone());
        if world.schedule.tasks[&id].cancelled && !matches!(wait, Wait::Join { drain: true, .. }) {
            let value = world.cancel_wait(&wait);
            world.schedule.wake(id, value);
            if let Wait::Fetch(op) = wait {
                world.detach_fetch(op);
                world.release_queued_response(op);
            }
            return Ok(());
        }
        match wait {
            Wait::Yield => world.schedule.wake(id, Value::ok(Value::Unit)),
            Wait::Fetch(op) => world.release_queued_response(op),
            Wait::Sleep { cap, due, .. } | Wait::Timer { cap, due, .. } => {
                if due <= world.clock_now(cap.set) {
                    world.schedule.wake(id, Value::ok(Value::Unit));
                }
            }
            Wait::Resolution { cap, .. } => world.resolve_ready(cap.set),
            Wait::ScopeCancel(r) => {
                if world.cancelled_scopes.contains(&r) || !world.is_open(r) {
                    world.schedule.wake(id, Value::cancelled(false));
                }
            }
            Wait::Join { task, .. } => {
                if let Some(TaskRecord {
                    state: TaskState::Done(result),
                    ..
                }) = world.schedule.tasks.get(&task)
                {
                    let result = result.clone().map(Value::ok);
                    world.schedule.wake_result(id, result);
                }
            }
        }
        Ok(())
    }
    fn finish(&mut self, id: TaskId, result: RuntimeResult<Value>) {
        let world = self.world_mut();
        if let Err(trap) = &result {
            if trap.code != "E_HOLE_REACHED" {
                world.trap(id, trap);
            } else {
                world.trace.emit(
                    id,
                    "error",
                    [
                        ("code", trap.code.into()),
                        ("message", trap.message.clone().into()),
                    ],
                );
            }
        }
        let record = world.schedule.tasks.get_mut(&id).expect("finished task");
        record.roots.clear();
        record.frames.clear();
        record.operands.clear();
        record.place_operands.clear();
        record.start = None;
        record.delivery = None;
        record.waiting = None;
        record.state = TaskState::Done(result.clone());
        let resource = record.resource;
        if let Ok(slot) = world.heap.resource_mut(resource) {
            slot.retained.clear();
            if !slot.closed || record.join_pending {
                if let Ok(value) = &result {
                    slot.fields = vec![("result".into(), value.clone())];
                }
            }
        }
        world.task_event(id, id, "end");
        let waiters: Vec<_> = world
            .schedule
            .tasks
            .iter()
            .filter_map(|(waiter, t)| {
                if matches!(t.state,TaskState::Parked(Wait::Join {task,..}) if task==id) {
                    Some(*waiter)
                } else {
                    None
                }
            })
            .collect();
        for waiter in waiters {
            world
                .schedule
                .wake_result(waiter, result.clone().map(Value::ok));
        }
    }

    pub fn run_until_idle(&mut self) -> RuntimeResult<()> {
        self.run_until(None)
    }
    pub(crate) fn run_until_task(&mut self, root: TaskId) -> RuntimeResult<()> {
        self.run_until(Some(root))
    }
    fn run_until(&mut self, root: Option<TaskId>) -> RuntimeResult<()> {
        loop {
            if !self.world().valid || root.is_some_and(|task| self.result(task).is_some()) {
                return Ok(());
            }
            if let Some(task) = self.world().schedule.runnable.front().copied() {
                self.step(task)?;
                continue;
            }
            let next = self
                .world()
                .schedule
                .tasks
                .values()
                .filter_map(|t| match t.state {
                    TaskState::Parked(
                        Wait::Sleep { cap, due, .. } | Wait::Timer { cap, due, .. },
                    ) if self.world().caps[cap.set].host_epoch.is_some() => Some((due, cap)),
                    _ => None,
                })
                .chain(
                    self.world()
                        .deadlines
                        .iter()
                        .filter(|(scope, cap, _)| {
                            self.world().is_open(*scope)
                                && self.world().caps[cap.set].host_epoch.is_some()
                        })
                        .map(|(_, cap, due)| (*due, *cap)),
                )
                .min_by_key(|(due, _)| *due);
            let Some((due, cap)) = next else {
                return Ok(());
            };
            let delay = due - self.world().clock_now(cap.set);
            if delay > 0 {
                thread::sleep(std::time::Duration::from_millis(delay.min(60_000) as u64));
            }
            let now = self.world().clock_now(cap.set);
            self.world_mut().caps[cap.set].now_ms = now;
            self.world_mut().advance(cap.set, 0)?;
        }
    }
    pub fn result(&self, task: TaskId) -> Option<&RuntimeResult<Value>> {
        match &self.world().schedule.tasks.get(&task)?.state {
            TaskState::Done(result) => Some(result),
            _ => None,
        }
    }
    pub fn into_world(mut self) -> World {
        self.shutdown();
        self.world.take().expect("scheduler owns baton")
    }
    fn shutdown(&mut self) {
        let mut failure = None;
        for (_, thread) in std::mem::take(&mut self.threads) {
            drop(thread.send);
            if let Err(panic) = thread.handle.join() {
                failure.get_or_insert(panic);
            }
        }
        // Join every task before propagating a host panic; Laser traps use End.
        if let Some(panic) = failure {
            if !thread::panicking() {
                std::panic::resume_unwind(panic);
            }
        }
    }
}
impl Drop for Scheduler {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
#[path = "sched_tests.rs"]
mod tests;
