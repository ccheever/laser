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

#[derive(Clone, Debug)]
pub struct FakeCaps {
    pub now_ms: i128,
    pub requests: Vec<Value>,
    pub pending: VecDeque<u64>,
    pub responses: VecDeque<Value>,
    pub output: Vec<String>,
    pub host_epoch: Option<Instant>,
    pub random: u64,
    pub env: BTreeMap<String, String>,
    pub args: Vec<std::ffi::OsString>,
    pub files: BTreeMap<String, Option<Vec<u8>>>,
    pub resolutions: VecDeque<Value>,
}

#[derive(Clone, Debug)]
pub struct Operation {
    pub task: TaskId,
    // This is a weak generation fence, never ownership of the application's scope.
    pub scope: Option<ResRef>,
    pub cap: CapRef,
    pub buffer: HeapRef,
    pub token: HeapRef,
    pub detached: bool,
    pub retired: bool,
    pub write: bool,
    pub unresolved: Option<ResRef>,
}

pub struct World {
    pub ghost_enabled: bool,
    pub(crate) coverage_enabled: bool,
    pub performed_sites: std::collections::BTreeSet<laser_core::Span>,
    pub loop_back_edges: std::collections::BTreeSet<laser_core::Span>,
    pub executed_sites: std::collections::BTreeSet<laser_core::Span>,
    pub executed_functions: std::collections::BTreeSet<DefId>,
    pub heap: Heap,
    pub(crate) instance_state: Option<Place>,
    pub(crate) instances: BTreeMap<ResRef, crate::instances::Instance>,
    pub instance_traces: BTreeMap<u64, Vec<Json>>,
    pub(crate) next_instance: u64,
    pub schedule: ScheduleState,
    pub trace: Trace,
    pub generation: u64,
    pub domain: String,
    pub valid: bool,
    pub failure: Option<Trap>,
    pub test_mode: bool,
    pub caps: Vec<FakeCaps>,
    pub operations: BTreeMap<u64, Operation>,
    pub obligations: BTreeMap<ResRef, crate::outcomes::Obligation>,
    pub resolvers: BTreeMap<ResRef, VecDeque<ResRef>>,
    pub timers: BTreeMap<ResRef, (CapRef, i128)>,
    pub deadlines: Vec<(ResRef, CapRef, i128)>,
    pub cancelled_scopes: std::collections::BTreeSet<ResRef>,
    pub roots: BTreeMap<String, Value>,
    pub constants: BTreeMap<DefId, Value>,
    pub type_defs: BTreeMap<String, DefId>,
    pub regions: BTreeMap<RegionId, usize>,
    pub reservations: Vec<Reservation>,
    pub(crate) view_loans: std::collections::BTreeSet<u64>,
    pub(crate) read_scopes: BTreeMap<u64, BTreeMap<HeapRef, u64>>,
    pub(crate) next_read_scope: u64,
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
            ghost_enabled: false,
            coverage_enabled: false,
            executed_sites: Default::default(),
            performed_sites: Default::default(),
            loop_back_edges: Default::default(),
            executed_functions: Default::default(),
            heap: Heap::default(),
            instances: Default::default(),
            instance_state: None,
            instance_traces: Default::default(),
            next_instance: 0,
            schedule: ScheduleState::default(),
            trace: Trace::new(),
            generation: 0,
            domain: domain.into(),
            valid: true,
            failure: None,
            test_mode,
            caps: vec![],
            operations: BTreeMap::new(),
            obligations: BTreeMap::new(),
            resolvers: BTreeMap::new(),
            timers: BTreeMap::new(),
            deadlines: vec![],
            cancelled_scopes: Default::default(),
            roots: BTreeMap::new(),
            constants: BTreeMap::new(),
            type_defs: BTreeMap::new(),
            regions: BTreeMap::new(),
            reservations: vec![],
            view_loans: Default::default(),
            read_scopes: Default::default(),
            next_read_scope: 0,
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
        if !trap.subexpressions.is_empty() {
            if let Some(record) = self.trace.records.last_mut() {
                record.set("subexpressions", Json::Array(trap.subexpressions.clone()));
            }
        }
        self.valid = false;
        self.failure = Some(trap.clone());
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
            random: 0,
            env: BTreeMap::new(),
            args: vec![],
            files: BTreeMap::from([("/".into(), None)]),
            resolutions: VecDeque::new(),
        });
        Value::Record {
            def: self.type_def("Caps", CAPS),
            fields: vec![
                (
                    "random".into(),
                    Value::Cap(CapRef {
                        set,
                        kind: CapKind::Random,
                    }),
                ),
                (
                    "args".into(),
                    Value::Cap(CapRef {
                        set,
                        kind: CapKind::Args,
                    }),
                ),
                (
                    "env".into(),
                    Value::Cap(CapRef {
                        set,
                        kind: CapKind::Env,
                    }),
                ),
                (
                    "fs".into(),
                    Value::Cap(CapRef {
                        set,
                        kind: CapKind::Fs,
                    }),
                ),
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
        self.check_read(place)?;
        self.heap.read(place)
    }
    // A read's checks with only the collection's kind copied: an empty value
    // of the same variant, or None when the place holds anything else.
    pub fn shallow_read(&self, place: &Place) -> RuntimeResult<Option<Value>> {
        self.check_read(place)?;
        self.heap.with_initialized(place, |value| {
            Ok(match value {
                Value::List(_) => Some(Value::List((Vec::new()).into())),
                Value::Map(_) => Some(Value::Map(Vec::new())),
                Value::HashMap(_) => Some(Value::HashMap(Vec::new())),
                Value::Set(_) => Some(Value::Set(Vec::new())),
                Value::HashSet(_) => Some(Value::HashSet(Vec::new())),
                _ => None,
            })
        })
    }
    pub(crate) fn check_read(&self, place: &Place) -> RuntimeResult<()> {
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
        Ok(())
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
    pub(crate) fn release_join(&mut self, task: TaskId) -> RuntimeResult<()> {
        let record = self
            .schedule
            .tasks
            .get_mut(&task)
            .expect("joined task exists");
        record.join_pending = false;
        let resource = self.heap.resource_mut(record.resource)?;
        if resource.closed {
            resource.fields.clear();
        }
        Ok(())
    }
    pub fn mark_closed(&mut self, task: TaskId, r: ResRef) -> RuntimeResult<()> {
        let join_pending = self
            .heap
            .resource(r)?
            .task
            .and_then(|id| self.schedule.tasks.get(&id))
            .is_some_and(|t| t.join_pending);
        let slot = self.heap.resource_mut(r)?;
        if slot.closed {
            return Ok(());
        }
        slot.closed = true;
        slot.fenced = true;
        if !join_pending {
            slot.fields.clear();
        }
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
        let method = match &request {
            Value::Record { fields, .. } => fields
                .iter()
                .find(|(n, _)| n == "method")
                .and_then(|(_, v)| v.as_str().ok())
                .unwrap_or("GET"),
            _ => "GET",
        };
        let write = method != "GET";
        self.effect(
            task,
            cap,
            &method.to_lowercase(),
            std::slice::from_ref(&request),
        );
        let op = self.next_operation;
        self.next_operation += 1;
        let scope = self.schedule.tasks.get(&task).and_then(|t| t.scope);
        let snapshot = self.request_snapshot(&request);
        let bytes = match &snapshot {
            Value::Record { fields, .. } => fields
                .iter()
                .find(|(n, _)| n == "body")
                .map(|(_, v)| v.clone())
                .unwrap_or(Value::Unit),
            Value::Bytes(_) => snapshot.clone(),
            _ => Value::Unit,
        };
        let buffer = self.heap.alloc(Payload::OperationBuffer(bytes));
        let token = self.heap.alloc(Payload::CompletionToken { fenced: false });
        self.operations.insert(
            op,
            Operation {
                task,
                scope,
                cap,
                buffer,
                token,
                detached: false,
                retired: false,
                write,
                unresolved: None,
            },
        );
        self.caps[cap.set].requests.push(snapshot);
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
                    variant: 5,
                    payload: vec![Value::string("net unsupported in v0 host")],
                }),
            );
        } else if let Some(index) = self.caps[set]
            .responses
            .iter()
            .position(|result| operation.write || !matches!(result, Value::Unit))
        {
            let result = self.caps[set].responses.remove(index).unwrap();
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
        let set = operation.cap.set;
        let deliver = !operation.detached
            && self.valid
            && operation.scope.is_none_or(|s| self.is_open(s))
            && self.schedule.tasks.get(&task).is_some_and(|t| {
                matches!(t.state,TaskState::Parked(crate::sched::Wait::Fetch(id)) if id==op)
                    && !t.cancelled
                    && self.is_open(t.resource)
            });
        self.caps[set].pending.retain(|id| *id != op);
        if deliver {
            let result = self.operation_result(op, result);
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
        self.heap.slots[operation.buffer.index].payload = Payload::Cell(None);
        self.heap.slots[operation.token.index].payload = Payload::Cell(None);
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
        let deadlines = std::mem::take(&mut self.deadlines);
        for (scope, cap, due) in deadlines {
            if cap.set == set && due <= now {
                if self.is_open(scope) {
                    self.cancel_scope(0, scope)?;
                }
            } else {
                self.deadlines.push((scope, cap, due));
            }
        }
        let mut due: Vec<_> = self
            .schedule
            .tasks
            .iter()
            .filter_map(|(id, t)| match t.state {
                TaskState::Parked(
                    crate::sched::Wait::Sleep { cap, due, order }
                    | crate::sched::Wait::Timer {
                        cap, due, order, ..
                    },
                ) if cap.set == set && due <= now => Some((due, order, *id)),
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
    fn request_snapshot(&self, value: &Value) -> Value {
        match value {
            Value::Frozen(r) => self
                .heap
                .read(&Place::root(*r))
                .map(|v| self.request_snapshot(&v))
                .unwrap_or(Value::Unit),
            Value::Record { def, fields } => Value::Record {
                def: *def,
                fields: fields
                    .iter()
                    .map(|(n, v)| (n.clone(), self.request_snapshot(v)))
                    .collect(),
            },
            Value::List(xs) => Value::List(xs.iter().map(|v| self.request_snapshot(v)).collect()),
            _ if value.reference().is_some() => Value::Unit,
            _ => value.clone(),
        }
    }
    pub(crate) fn detach_fetch(&mut self, op: u64) {
        if let Some(operation) = self.operations.get_mut(&op) {
            operation.detached = true;
            operation.scope = None;
            if !operation.retired {
                self.heap.slots[operation.token.index].payload =
                    Payload::CompletionToken { fenced: true };
            }
        }
    }
    pub(crate) fn execution_roots(&self) -> Vec<HeapRef> {
        let mut roots = Vec::new();
        if let Some(state) = &self.instance_state {
            state.references(&mut roots);
        }
        for value in self.roots.values().chain(self.constants.values()) {
            value.references(&mut roots);
        }
        for task in self.schedule.tasks.values() {
            if !matches!(task.state, TaskState::Done(_)) {
                roots.push(task.resource);
                roots.extend(&task.roots);
            }
            for place in task.frames.iter().flatten().flat_map(|f| f.values()) {
                place.references(&mut roots);
            }
            for place in &task.place_operands {
                place.references(&mut roots);
            }
            for value in &task.operands {
                value.references(&mut roots);
            }
            if let Some(start) = &task.start {
                start.references(&mut roots);
            }
            if let Some(Ok(value)) = &task.delivery {
                value.references(&mut roots);
            }
            // Only an unconsumed task result remains a root. Closed join handles release it.
            if self.is_open(task.resource) {
                if let TaskState::Done(Ok(value)) = &task.state {
                    value.references(&mut roots);
                }
            }
        }
        for reservation in &self.reservations {
            reservation.place.references(&mut roots);
        }
        roots
    }
    pub fn census(&self) -> Json {
        let mut roots = self.execution_roots();
        let mut pending = Vec::new();
        for op in self.operations.values().filter(|o| !o.retired) {
            pending.extend([op.buffer, op.token]);
        }
        roots.extend(&pending);
        roots.extend(self.obligations.keys());
        for caps in &self.caps {
            for value in caps.requests.iter().chain(&caps.responses) {
                value.references(&mut roots);
            }
        }
        let (retained, _) = self.heap.reachable(&pending, usize::MAX);
        let mut report = self.heap.census(&roots);
        report.set("reachable", report.get("live").cloned().unwrap());
        report.set("pending_ops", (pending.len() / 2) as i64);
        report.set(
            "pending_retained",
            Json::Array(
                retained
                    .iter()
                    .map(|i| Json::from(self.heap.slots[*i].kind()))
                    .collect(),
            ),
        );
        let mut named = Json::object();
        named.set(
            "fake_net_pending",
            Json::Array(pending.iter().map(|r| Json::from(r.index as i64)).collect()),
        );
        named.set(
            "unresolved",
            Json::Array(
                self.obligations
                    .keys()
                    .map(|r| Json::from(r.index as i64))
                    .collect(),
            ),
        );
        report.set("root_sets", named);
        report
    }
    pub fn trace_census(&mut self, task: TaskId, label: &str) -> Json {
        let report = self.census();
        let mut fields = vec![("label", Json::from(label))];
        if let Json::Object(entries) = &report {
            fields.extend(entries.iter().map(|(k, v)| (k.as_str(), v.clone())));
        }
        self.trace.emit(task, "retention", fields);
        report
    }
}
