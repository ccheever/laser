use crate::{
    fault::{RuntimeResult, Trap},
    heap::{Heap, Payload, Resource},
    place::{Place, Reservation, ReservationKind},
    sched::{ScheduleState, TaskState},
    trace::{Trace, redacted},
    value::*,
};
use laser_core::Json;
use laser_sema::DefId;
use std::{
    collections::{BTreeMap, VecDeque},
    time::Instant,
};

#[derive(Debug)]
pub struct FakeCaps {
    pub now_ms: i128,
    pub requests: Vec<Value>,
    pub pending: VecDeque<u64>,
    pub responses: VecDeque<Value>,
    pub output: Vec<String>,
    pub host_epoch: Option<Instant>,
}

#[derive(Clone, Debug)]
pub struct Operation {
    pub task: TaskId,
    pub scope: Option<ResRef>,
    pub cap: CapRef,
    pub request: Value,
    pub retired: bool,
}

pub struct World {
    pub heap: Heap,
    pub schedule: ScheduleState,
    pub trace: Trace,
    pub generation: u64,
    pub domain: String,
    pub valid: bool,
    pub test_mode: bool,
    pub caps: Vec<FakeCaps>,
    pub operations: BTreeMap<u64, Operation>,
    pub roots: BTreeMap<String, Value>,
    pub constants: BTreeMap<DefId, Value>,
    pub type_defs: BTreeMap<String, DefId>,
    pub regions: BTreeMap<RegionId, usize>,
    pub reservations: Vec<Reservation>,
    pub stdout: String,
    pub call_limit: usize,
    next_reservation: u64,
    next_operation: u64,
    next_region: u64,
}

impl Default for World {
    fn default() -> Self {
        Self::new("session", true)
    }
}

impl World {
    pub fn new(domain: impl Into<String>, test_mode: bool) -> Self {
        let mut world = Self {
            heap: Heap::default(),
            schedule: ScheduleState::default(),
            trace: Trace::new(),
            generation: 0,
            domain: domain.into(),
            valid: true,
            test_mode,
            caps: vec![],
            operations: BTreeMap::new(),
            roots: BTreeMap::new(),
            constants: BTreeMap::new(),
            type_defs: BTreeMap::new(),
            regions: BTreeMap::new(),
            reservations: vec![],
            stdout: String::new(),
            call_limit: 10_000,
            next_reservation: 0,
            next_operation: 0,
            next_region: 0,
        };
        for rule in ["shared-access-reservation", "iterator-invalidation"] {
            world.trace.emit(
                0,
                "enforcement",
                [("rule", rule.into()), ("mode", "dynamic".into())],
            );
        }
        world
    }
    pub fn new_generation(domain: impl Into<String>, test_mode: bool, generation: u64) -> Self {
        let mut world = Self::new(domain, test_mode);
        world.generation = generation;
        world.heap.generation = generation;
        world
    }
    pub fn enter(&mut self, task: TaskId) -> RuntimeResult<()> {
        if self.valid {
            return Ok(());
        }
        self.trace.emit(
            task,
            "domain",
            [
                ("domain", self.domain.clone().into()),
                ("generation", (self.generation as i64).into()),
                ("refused", true.into()),
                ("reason", "reset required after trap".into()),
            ],
        );
        Err(Trap::new(
            "E_DOMAIN_INVALID",
            "execution domain invalid; reset required",
        ))
    }
    pub fn trap(&mut self, task: TaskId, trap: &Trap) {
        if !self.valid {
            return;
        }
        let mut site = Json::object();
        site.set("file", trap.span.file.0 as i64);
        site.set("start", trap.span.start as i64);
        site.set("end", trap.span.end as i64);
        self.trace.emit(
            task,
            "trap",
            [
                ("site", site),
                ("code", trap.code.into()),
                ("message", trap.message.clone().into()),
                ("domain", self.domain.clone().into()),
                ("generation", (self.generation as i64).into()),
            ],
        );
        self.valid = false;
    }
    pub(crate) fn type_def(&self, name: &str, fallback: DefId) -> DefId {
        self.type_defs.get(name).copied().unwrap_or(fallback)
    }
    pub fn fresh_caps(&mut self, host: bool) -> Value {
        let set = self.caps.len();
        self.caps.push(FakeCaps {
            now_ms: 0,
            requests: vec![],
            pending: VecDeque::new(),
            responses: VecDeque::new(),
            output: vec![],
            host_epoch: host.then(Instant::now),
        });
        Value::Record {
            def: self.type_def("Caps", CAPS),
            fields: vec![
                (
                    "clock".into(),
                    Value::Cap(CapRef {
                        set,
                        kind: CapKind::Clock,
                    }),
                ),
                (
                    "net".into(),
                    Value::Cap(CapRef {
                        set,
                        kind: CapKind::Net,
                    }),
                ),
                (
                    "console".into(),
                    Value::Cap(CapRef {
                        set,
                        kind: CapKind::Console,
                    }),
                ),
            ],
        }
    }
    pub fn effect(&mut self, task: TaskId, cap: CapRef, operation: &str, args: &[Value]) {
        let args = Json::Array(
            args.iter()
                .map(|v| match v {
                    Value::Str(s) => redacted(s.as_bytes()),
                    Value::Bytes(b) => redacted(b),
                    _ => redacted(self.heap.structural_json(v).to_string_compact().as_bytes()),
                })
                .collect(),
        );
        self.trace.emit(
            task,
            "effect",
            [
                ("effect", "io".into()),
                ("capability", format!("{:?}#{}", cap.kind, cap.set).into()),
                ("operation", operation.into()),
                ("host", self.caps[cap.set].host_epoch.is_some().into()),
                ("args", args),
            ],
        );
    }
    pub fn reserve(&mut self, place: &Place, kind: ReservationKind) -> Option<u64> {
        let id = self.next_reservation;
        self.next_reservation += 1;
        self.reservations.push(Reservation {
            id,
            place: place.clone(),
            kind,
        });
        Some(id)
    }
    pub fn release(&mut self, id: Option<u64>) {
        if let Some(id) = id {
            self.reservations.retain(|r| r.id != id);
        }
    }
    pub fn read(&self, place: &Place) -> RuntimeResult<Value> {
        for r in &self.reservations {
            if r.kind == ReservationKind::Exclusive
                && r.place.overlaps(place)
                && !place.loans.contains(&r.id)
            {
                return Err(Trap::new(
                    "E_ACCESS_CONFLICT",
                    "read conflicts with an exclusive view",
                ));
            }
        }
        self.heap.read(place)
    }
    pub fn check_write(&self, place: &Place, structural: bool) -> RuntimeResult<()> {
        for r in &self.reservations {
            if r.place.overlaps(place) && !place.loans.contains(&r.id) {
                if r.kind == ReservationKind::Iteration
                    && !structural
                    && place.path.len() > r.place.path.len()
                {
                    continue;
                }
                let code = if r.kind == ReservationKind::Iteration {
                    "E_ITER_INVALIDATED"
                } else {
                    "E_ACCESS_CONFLICT"
                };
                return Err(Trap::new(code, "write conflicts with an active view"));
            }
        }
        Ok(())
    }
    pub fn write(&mut self, place: &Place, value: Value, structural: bool) -> RuntimeResult<()> {
        self.check_write(place, structural)?;
        self.heap.write(place, value)
    }
    pub fn open_resource(
        &mut self,
        task: TaskId,
        def: DefId,
        fields: Vec<(String, Value)>,
        is_scope: bool,
    ) -> ResRef {
        let r = self.heap.alloc(Payload::Resource(Resource {
            def,
            fields,
            closed: false,
            fenced: false,
            owner: task,
            children: vec![],
            resources: vec![],
            retained: vec![],
            task: None,
            is_scope,
        }));
        self.trace.emit(
            task,
            "resource",
            [
                ("id", (r.index as i64).into()),
                ("action", "open".into()),
                ("owner", (task as i64).into()),
            ],
        );
        r
    }
    pub fn is_open(&self, r: ResRef) -> bool {
        self.heap.resource(r).is_ok_and(|r| !r.closed && !r.fenced)
    }
    pub fn closed_result(&mut self, task: TaskId, r: ResRef) -> Value {
        let owner = self.heap.resource(r).map(|r| r.owner).unwrap_or(task);
        self.trace.emit(
            task,
            "resource",
            [
                ("id", (r.index as i64).into()),
                ("action", "err_closed".into()),
                ("owner", (owner as i64).into()),
            ],
        );
        Value::closed()
    }
    pub fn mark_closed(&mut self, task: TaskId, r: ResRef) -> RuntimeResult<()> {
        let slot = self.heap.resource_mut(r)?;
        if slot.closed {
            return Ok(());
        }
        slot.closed = true;
        slot.fenced = true;
        slot.fields.clear();
        slot.resources.clear();
        slot.retained.clear();
        let owner = slot.owner;
        let completed_task = slot.task;
        if let Some(scope) = completed_task
            .and_then(|id| self.schedule.tasks.get(&id))
            .and_then(|t| t.scope)
        {
            self.heap
                .resource_mut(scope)?
                .resources
                .retain(|child| *child != r);
        }
        self.trace.emit(
            task,
            "resource",
            [
                ("id", (r.index as i64).into()),
                ("action", "close".into()),
                ("owner", (owner as i64).into()),
            ],
        );
        Ok(())
    }
    pub fn region_enter(&mut self, task: TaskId) -> RegionId {
        let r = self.next_region;
        self.next_region += 1;
        self.regions.insert(r, 0);
        self.trace.emit(
            task,
            "region",
            [
                ("id", (r as i64).into()),
                ("action", "enter".into()),
                ("bytes", 0i64.into()),
            ],
        );
        r
    }
    pub fn region_exit(&mut self, task: TaskId, r: RegionId) {
        let bytes = self.regions.remove(&r).unwrap_or(0);
        self.trace.emit(
            task,
            "region",
            [
                ("id", (r as i64).into()),
                ("action", "exit".into()),
                ("bytes", (bytes as i64).into()),
            ],
        );
    }
    pub fn submit_fetch(&mut self, task: TaskId, cap: CapRef, request: Value) -> u64 {
        self.effect(task, cap, "fetch", std::slice::from_ref(&request));
        let op = self.next_operation;
        self.next_operation += 1;
        let scope = self.schedule.tasks.get(&task).and_then(|t| t.scope);
        self.operations.insert(
            op,
            Operation {
                task,
                scope,
                cap,
                request: request.clone(),
                retired: false,
            },
        );
        self.caps[cap.set].requests.push(request);
        self.caps[cap.set].pending.push_back(op);
        op
    }
    pub fn respond(&mut self, cap: CapRef, result: Value) {
        if let Some(op) = self.caps[cap.set].pending.pop_front() {
            self.complete(op, result);
        } else {
            self.caps[cap.set].responses.push_back(result);
        }
    }
    pub(crate) fn release_queued_response(&mut self, op: u64) {
        let Some(operation) = self.operations.get(&op) else {
            return;
        };
        let set = operation.cap.set;
        if self.caps[set].host_epoch.is_some() {
            self.caps[set].pending.retain(|id| *id != op);
            self.complete(
                op,
                Value::err(Value::Enum {
                    def: NET_ERROR,
                    variant: 4,
                    payload: vec![Value::string("net unsupported in v0 host")],
                }),
            );
        } else if let Some(result) = self.caps[set].responses.pop_front() {
            self.caps[set].pending.retain(|id| *id != op);
            self.complete(op, result);
        }
    }
    pub fn complete(&mut self, op: u64, result: Value) {
        let Some(operation) = self.operations.get(&op) else {
            return;
        };
        if operation.retired {
            return;
        }
        let task = operation.task;
        let deliver = self.valid
            && operation.scope.is_none_or(|s| self.is_open(s))
            && self.schedule.tasks.get(&task).is_some_and(|t| {
                matches!(t.state,TaskState::Parked(crate::sched::Wait::Fetch(id)) if id==op)
                    && !t.cancelled
                    && self.is_open(t.resource)
            });
        if deliver {
            self.schedule.wake(task, result);
        } else {
            self.trace.emit(
                task,
                "retire",
                [
                    ("op", (op as i64).into()),
                    ("outcome", "completed-after-close".into()),
                    ("released", true.into()),
                ],
            );
        }
        let operation = self.operations.get_mut(&op).expect("operation exists");
        operation.retired = true;
        operation.request = Value::Unit;
    }
    pub fn advance(&mut self, set: usize, ms: i128) -> RuntimeResult<()> {
        if ms < 0 {
            return Err(Trap::new("E_OVERFLOW", "clock cannot advance backwards"));
        }
        let now = self.caps[set]
            .now_ms
            .checked_add(ms)
            .ok_or_else(|| Trap::new("E_OVERFLOW", "clock overflow"))?;
        crate::numbers::checked(laser_sema::types::IntKind::I53, now)?;
        self.caps[set].now_ms = now;
        let mut due: Vec<_> = self
            .schedule
            .tasks
            .iter()
            .filter_map(|(id, t)| match t.state {
                TaskState::Parked(crate::sched::Wait::Sleep { cap, due, order })
                    if cap.set == set && due <= now =>
                {
                    Some((due, order, *id))
                }
                _ => None,
            })
            .collect();
        due.sort();
        for (_, _, id) in due {
            self.schedule.wake(id, Value::ok(Value::Unit));
        }
        Ok(())
    }
    pub fn clock_now(&self, set: usize) -> i128 {
        self.caps[set]
            .host_epoch
            .map(|t| t.elapsed().as_millis() as i128)
            .unwrap_or(self.caps[set].now_ms)
    }
    pub fn retention(&self, root: &Value) -> Json {
        self.heap.retention(root, 1024)
    }
    pub fn census(&self) -> Json {
        let mut roots = Vec::new();
        for value in self.roots.values() {
            value.references(&mut roots);
        }
        for task in self.schedule.tasks.values() {
            if !matches!(task.state, TaskState::Done(_)) {
                roots.extend(&task.roots);
            }
        }
        for op in self.operations.values() {
            if !op.retired {
                op.request.references(&mut roots);
            }
        }
        for caps in &self.caps {
            for value in caps.requests.iter().chain(&caps.responses) {
                value.references(&mut roots);
            }
        }
        self.heap.census(&roots)
    }
}
