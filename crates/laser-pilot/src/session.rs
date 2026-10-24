//! Retained execution between explicit protocol operations.
//! @ref LLP 0001.003#31-the-session-protocol — inspection never advances the scheduler
use crate::{
    Scheduler, World,
    eval::{Evaluator, program::Program},
    fault::{RuntimeResult, Trap},
    heap::Payload,
    place::{Environment, Place},
    value::{CapKind, CapRef, TaskId, Value},
};
use laser_core::Json;
use laser_syntax::ast::Block;
use std::{
    collections::{BTreeMap, VecDeque},
    sync::Arc,
};

#[derive(Clone, Debug)]
pub enum Completion {
    Response { status: i64, body: Vec<u8> },
    Error(String),
    LoseAcknowledgement,
    Resolve { committed: bool },
}
impl Completion {
    fn value(self, world: &World) -> Value {
        match self {
            Self::LoseAcknowledgement => Value::Unit,
            Self::Resolve { committed } => Value::Enum {
                def: crate::value::RESOLUTION,
                variant: usize::from(!committed),
                payload: vec![],
            },
            Self::Response { status, body } => Value::ok(Value::Record {
                def: world
                    .type_defs
                    .get("Response")
                    .copied()
                    .unwrap_or(crate::value::RESPONSE),
                fields: vec![
                    ("status".into(), Value::int(status as i128)),
                    ("body".into(), Value::Bytes(body.into())),
                ],
            }),
            Self::Error(message) => Value::err(Value::Enum {
                def: world
                    .type_defs
                    .get("NetError")
                    .copied()
                    .unwrap_or(crate::value::NET_ERROR),
                variant: match message.as_str() {
                    "Timeout" => 0,
                    "Refused" => 1,
                    "Cancelled" => 2,
                    "Closed" => 3,
                    _ => 4,
                },
                payload: if matches!(
                    message.as_str(),
                    "Timeout" | "Refused" | "Cancelled" | "Closed"
                ) {
                    vec![]
                } else {
                    vec![Value::string(message)]
                },
            }),
        }
    }
}

/// Optional replacements; omitted capability state survives a new fake script.
#[derive(Clone, Debug, Default)]
pub struct FakeState {
    pub random_seed: Option<u64>,
    pub env: Option<BTreeMap<String, String>>,
    pub fs: Option<Vec<(String, Vec<u8>)>>,
}

struct Retirement {
    generation: u64,
    operation: u64,
    // No task, frame, scope, closure or application object crosses reset.
    buffer: Payload,
    token: Payload,
}

pub struct Session {
    scheduler: Scheduler,
    pending_roots: BTreeMap<TaskId, Option<String>>,
    outcomes: BTreeMap<TaskId, RuntimeResult<Json>>,
    script: VecDeque<Completion>,
    retirements: VecDeque<Retirement>,
    fake_state: FakeState,
    pub trace_on: bool,
}
impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}
impl Session {
    pub fn new() -> Self {
        Self {
            scheduler: Scheduler::new(World::default()),
            pending_roots: BTreeMap::new(),
            outcomes: BTreeMap::new(),
            script: VecDeque::new(),
            retirements: VecDeque::new(),
            fake_state: FakeState::default(),
            trace_on: false,
        }
    }
    pub fn world(&self) -> &World {
        self.scheduler.world()
    }
    pub fn instance_trace(&self, id: u64) -> Vec<Json> {
        self.world()
            .instance_traces
            .get(&id)
            .cloned()
            .unwrap_or_default()
    }
    pub fn generation(&self) -> u64 {
        self.world().generation
    }
    pub fn install_net(&mut self, script: Vec<Completion>) {
        self.script.extend(script);
    }
    /// Replaces pending completions only after every fake field has validated.
    pub fn install_fakes(
        &mut self,
        script: Vec<Completion>,
        state: FakeState,
    ) -> RuntimeResult<()> {
        self.install_fake_state(state)?;
        self.script = script.into();
        Ok(())
    }
    pub fn net_script(&self) -> Vec<Completion> {
        self.script.iter().cloned().collect()
    }
    pub fn fake_state(&self) -> &FakeState {
        &self.fake_state
    }
    /// Validate filesystem seeds in isolation before changing any live fake state.
    pub fn install_fake_state(&mut self, state: FakeState) -> RuntimeResult<()> {
        let files = if let Some(seeds) = &state.fs {
            let mut candidate = World::default();
            candidate.fresh_caps(false);
            for (path, data) in seeds {
                crate::builtins::invoke(
                    &mut candidate,
                    0,
                    "fs.seed",
                    &mut [
                        Value::Cap(CapRef {
                            set: 0,
                            kind: CapKind::Fs,
                        }),
                        Value::string(path.as_str()),
                        Value::Bytes(data.clone().into()),
                    ],
                )?;
            }
            Some(candidate.caps.remove(0).files)
        } else {
            None
        };
        if self.world().caps.is_empty() {
            self.scheduler.world_mut().fresh_caps(false);
        }
        let caps = &mut self.scheduler.world_mut().caps[0];
        if let Some(seed) = state.random_seed {
            caps.random = seed;
            self.fake_state.random_seed = Some(seed);
        }
        if let Some(env) = &state.env {
            caps.env = env.clone();
            self.fake_state.env = Some(env.clone());
        }
        if let Some(files) = files {
            caps.files = files;
            self.fake_state.fs = state.fs;
        }
        Ok(())
    }
    pub fn clear_trace(&mut self) {
        self.scheduler.world_mut().trace.records.clear();
        self.outcomes.clear();
    }
    pub fn enter(&mut self) -> RuntimeResult<()> {
        self.scheduler.world_mut().enter(0)
    }
    pub fn trace(&self) -> Vec<Json> {
        if self.trace_on {
            self.world().trace.records.clone()
        } else {
            vec![]
        }
    }
    pub fn effects(&self) -> Vec<Json> {
        let mut effects = std::collections::BTreeSet::new();
        for record in &self.world().trace.records {
            if let Some(effect) = record.get("effect").and_then(Json::as_str) {
                effects.insert(effect.to_string());
            }
        }
        effects.into_iter().map(Json::from).collect()
    }
    pub fn start(
        &mut self,
        program: Arc<Program>,
        block: Block,
        bindings: &[String],
        root: Option<String>,
    ) -> RuntimeResult<TaskId> {
        self.scheduler.world_mut().enter(0)?;
        if root
            .as_ref()
            .is_some_and(|r| self.pending_roots.values().any(|n| n.as_ref() == Some(r)))
        {
            return Err(Trap::unsupported(
                "named root already has a pending evaluation",
            ));
        }
        program.configure_world(self.scheduler.world_mut());
        if self.world().caps.is_empty() {
            self.scheduler.world_mut().fresh_caps(false);
        }
        for name in bindings.iter().filter(|name| name.as_str() != "caps") {
            if let Some(value) = self.world().roots.get(name) {
                if !value.copyable() {
                    return Err(Trap::unsupported(
                        "reusing an owned session result; inspect it or reset instead",
                    ));
                }
                let mut references = Vec::new();
                value.references(&mut references);
                let mut seen = std::collections::BTreeSet::new();
                while let Some(reference) = references.pop() {
                    if !seen.insert(reference) {
                        continue;
                    }
                    let slot = self.world().heap.get(reference)?;
                    if let Payload::Closure { body, .. } = &slot.payload {
                        if !program.tables.types.contains_key(&body.id) {
                            return Err(Trap::unsupported(
                                "closure created by a previous eval; define reusable closures in loaded source",
                            ));
                        }
                    }
                    references.extend(slot.references());
                }
            }
        }
        let mut env = BTreeMap::new();
        for name in bindings {
            let value = if name == "caps" {
                Value::Record {
                    def: program.names["Caps"],
                    fields: [
                        ("random", CapKind::Random),
                        ("env", CapKind::Env),
                        ("args", CapKind::Args),
                        ("fs", CapKind::Fs),
                        ("clock", CapKind::Clock),
                        ("net", CapKind::Net),
                        ("console", CapKind::Console),
                    ]
                    .into_iter()
                    .map(|(name, kind)| (name.into(), Value::Cap(CapRef { set: 0, kind })))
                    .collect(),
                }
            } else {
                self.world()
                    .roots
                    .get(name)
                    .cloned()
                    .ok_or_else(|| Trap::unsupported(format!("root `{name}` is not ready")))?
            };
            env.insert(name.clone(), self.scheduler.world_mut().heap.cell(value));
        }
        let environment: Environment = vec![env.into()];
        // Bindings must already belong to World before the first baton exchange.
        let task = self.scheduler.spawn_root(Box::new(move |cx| {
            let task = cx.task;
            let env = cx
                .world_mut()
                .schedule
                .tasks
                .get_mut(&task)
                .unwrap()
                .frames
                .pop()
                .unwrap();
            Evaluator::with_env(program, cx, env).run_block(&block)
        }))?;
        self.scheduler
            .world_mut()
            .schedule
            .tasks
            .get_mut(&task)
            .unwrap()
            .frames
            .push(environment);
        self.pending_roots.insert(task, root);
        Ok(task)
    }
    pub fn evaluate(
        &mut self,
        program: Arc<Program>,
        block: Block,
        bindings: &[String],
        root: Option<String>,
    ) -> RuntimeResult<TaskId> {
        let task = self.start(program, block, bindings, root)?;
        self.drive()?;
        Ok(task)
    }
    pub fn outcome(&self, task: TaskId) -> RuntimeResult<Json> {
        if let Some(trap) = &self.world().failure {
            return Err(trap.clone());
        }
        let mut result = Json::object();
        result.set("task", task as i64);
        if let Some(value) = self.outcomes.get(&task) {
            match value {
                Ok(value) => {
                    result.set("status", "done");
                    result.set("value", value.clone());
                }
                Err(trap) => return Err(trap.clone()),
            }
        } else {
            result.set("status", "pending");
            result.set("value", Json::Null);
        }
        Ok(result)
    }
    fn collect_roots(&mut self) -> RuntimeResult<()> {
        let done = self
            .pending_roots
            .keys()
            .copied()
            .filter(|t| self.scheduler.result(*t).is_some())
            .collect::<Vec<_>>();
        for task in done {
            let result = self.scheduler.result(task).unwrap().clone();
            if let Some(name) = self.pending_roots.remove(&task).flatten() {
                if let Ok(value) = &result {
                    self.scheduler.world_mut().roots.insert(name, value.clone());
                }
            }
            let copied = result
                .as_ref()
                .map(|v| self.world().snapshot(v, 0))
                .map_err(Clone::clone);
            self.outcomes.insert(task, copied);
            // Completed responses retain JSON copies only, never application heap references.
            let resource = self.world().schedule.tasks[&task].resource;
            self.scheduler.world_mut().mark_closed(task, resource)?;
        }
        Ok(())
    }
    fn deliver(&mut self) {
        // Old-generation fakes retire in their own pass; a new script belongs
        // only to operations submitted in the current generation.
        while let Some(old) = self.retirements.pop_front() {
            let _owned_until_completion = (old.buffer, old.token);
            self.scheduler.world_mut().trace.emit(
                0,
                "retire",
                [
                    ("op", (old.operation as i64).into()),
                    ("generation", (old.generation as i64).into()),
                    ("outcome", "completed-after-reset".into()),
                    ("released", true.into()),
                ],
            );
        }
        while !self.script.is_empty() {
            if matches!(self.script.front(), Some(Completion::Resolve { .. })) {
                let answer = self.script.pop_front().unwrap().value(self.world());
                if self.world().caps.is_empty() {
                    self.scheduler.world_mut().fresh_caps(false);
                }
                self.scheduler.world_mut().caps[0]
                    .resolutions
                    .push_back(answer);
                self.scheduler.world_mut().resolve_ready(0);
                continue;
            }
            let lost_ack = matches!(self.script.front(), Some(Completion::LoseAcknowledgement));
            let Some((op, cap)) = self
                .world()
                .operations
                .iter()
                .find(|(_, o)| !o.retired && (!lost_ack || o.write))
                .map(|(id, o)| (*id, o.cap))
            else {
                break;
            };
            let value = self.script.pop_front().unwrap().value(self.world());
            self.scheduler.world_mut().complete(op, value);
            self.scheduler.world_mut().caps[cap.set]
                .pending
                .retain(|id| *id != op);
        }
    }
    pub fn drive(&mut self) -> RuntimeResult<()> {
        self.scheduler.world_mut().enter(0)?;
        for _ in 0..10_000 {
            self.deliver();
            if let Some(trap) = &self.world().failure {
                return Err(trap.clone());
            }
            let Some(task) = self.world().schedule.runnable.front().copied() else {
                return self.collect_roots();
            };
            self.scheduler.step(task)?;
            self.collect_roots()?;
        }
        Err(Trap::unsupported(
            "session scheduler turn budget exhausted; use step to continue",
        ))
    }
    pub fn step(&mut self, task: TaskId) -> RuntimeResult<bool> {
        self.scheduler.world_mut().enter(task)?;
        if !self.world().schedule.tasks.contains_key(&task) {
            return Err(Trap::unsupported("unknown task"));
        }
        self.deliver();
        let ran = self.scheduler.step(task)?;
        self.collect_roots()?;
        if let Some(trap) = &self.world().failure {
            return Err(trap.clone());
        }
        Ok(ran)
    }
    pub fn clock(&mut self, ms: i64) -> RuntimeResult<()> {
        self.scheduler.world_mut().enter(0)?;
        if ms < 0 {
            return Err(Trap::new("E_OVERFLOW", "clock cannot advance backwards"));
        }
        // Validate every set before advancing any of them.
        for cap in &self.world().caps {
            crate::numbers::checked(laser_sema::types::IntKind::I53, cap.now_ms + ms as i128)?;
        }
        for set in 0..self.world().caps.len() {
            self.scheduler.world_mut().advance(set, ms as i128)?;
        }
        self.drive()
    }
    pub fn state(&self, path: &str) -> RuntimeResult<Json> {
        let (root, tail) = path.split_once('.').unwrap_or((path, ""));
        let value = if let Some(value) = self.world().roots.get(root) {
            self.select(value.clone(), tail)?
        } else if let Some((task, _)) = self
            .pending_roots
            .iter()
            .find(|(_, n)| n.as_deref() == Some(root))
        {
            let record = &self.world().schedule.tasks[task];
            let (name, rest) = tail.split_once('.').unwrap_or((tail, ""));
            let binding = record
                .frames
                .iter()
                .rev()
                .flat_map(|env| env.iter().rev())
                .find_map(|frame| frame.get(name));
            if tail.is_empty() {
                let mut fields = BTreeMap::new();
                for env in &record.frames {
                    for frame in env {
                        for (name, place) in frame.iter() {
                            if let Ok(v) = self.world().heap.read(place) {
                                fields.insert(name.clone(), v);
                            }
                        }
                    }
                }
                Value::Record {
                    def: laser_sema::DefId(0),
                    fields: fields.into_iter().collect(),
                }
            } else {
                self.select(
                    self.world()
                        .heap
                        .read(binding.ok_or_else(|| Trap::unsupported("unknown task binding"))?)?,
                    rest,
                )?
            }
        } else {
            return Err(Trap::unsupported(format!("unknown named root `{root}`")));
        };
        Ok(observation(self.world().snapshot(&value, 0)))
    }
    fn select(&self, mut value: Value, tail: &str) -> RuntimeResult<Value> {
        for part in tail.split('.').filter(|p| !p.is_empty()) {
            if matches!(
                value,
                Value::Object(_) | Value::Frozen(_) | Value::Resource(_) | Value::Handle(_)
            ) {
                value = self
                    .world()
                    .heap
                    .read(&Place::root(value.reference().unwrap()))?;
            }
            value = match value {
                Value::Record { fields, .. } => {
                    fields.into_iter().find(|(n, _)| n == part).map(|(_, v)| v)
                }
                Value::List(values) => part
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| values.get(i).cloned()),
                Value::Tuple(values) => part
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| values.get(i).cloned()),
                _ => None,
            }
            .ok_or_else(|| Trap::unsupported(format!("unknown state selector `{part}`")))?;
        }
        Ok(value)
    }
    pub fn retention(&self, root: &str) -> RuntimeResult<Json> {
        let mut report = if root == "*" {
            self.world().census()
        } else if let Some(value) = self.world().roots.get(root) {
            self.world().retention(value)
        } else if let Some((task, _)) = self
            .pending_roots
            .iter()
            .find(|(_, n)| n.as_deref() == Some(root))
        {
            let values = self.world().schedule.tasks[task]
                .frames
                .iter()
                .flatten()
                .flat_map(|f| f.values())
                .filter_map(|p| self.world().heap.read(p).ok())
                .collect();
            self.world().retention(&Value::Tuple(values))
        } else {
            return Err(Trap::unsupported("unknown retention root"));
        };
        report.set("retirement_pending_ops", self.retirements.len() as i64);
        report.set(
            "retirement_retained",
            Json::Array(
                self.retirements
                    .iter()
                    .map(|r| {
                        let mut j = Json::object();
                        j.set("generation", r.generation as i64);
                        j.set("op", r.operation as i64);
                        j.set("kinds", Json::Array(vec!["buffer".into(), "token".into()]));
                        j
                    })
                    .collect(),
            ),
        );
        Ok(report)
    }
    // @ref LLP 0001.003#3-pilot — resetting is not proof that external operations retired
    pub fn test_reports(
        &self,
        files: &[laser_syntax::ast::File],
        tables: &laser_sema::Tables,
        filter: Option<&str>,
    ) -> Vec<crate::TestReport> {
        let program = checked_program(files, tables);
        let mut reports = Vec::new();
        for (name, block, def) in &program.tests {
            if tables.properties.contains(def) {
                continue;
            }
            if filter.is_some_and(|f| !name.contains(f)) {
                continue;
            }
            let mut session = Self::new();
            session.scheduler = Scheduler::new(World::new_generation(
                format!("test:{name}"),
                true,
                self.generation(),
            ));
            session
                .install_fake_state(self.fake_state.clone())
                .expect("validated fake state");
            session.script = self.script.clone();
            session.trace_on = true;
            let result = session
                .evaluate(program.clone(), block.clone(), &[], None)
                .and_then(|task| {
                    if let Some(error) = &session.world().failure {
                        return Err(error.clone());
                    }
                    if session.pending_roots.is_empty() {
                        session.world().check_obligations()?;
                    }
                    session.outcomes.get(&task).cloned().unwrap_or_else(|| {
                        Err(Trap::new(
                            "E_ASYNC_STALLED",
                            "all tasks parked; a fake completion or clock advance is required",
                        ))
                    })
                });
            let false_conjuncts = result
                .as_ref()
                .err()
                .map(|t| t.false_conjuncts.clone())
                .unwrap_or_default();
            let failing_conjunct = result.as_ref().err().and_then(|t| t.failing_conjunct);
            let assertion_values = result
                .as_ref()
                .err()
                .and_then(|t| t.assertion_values.clone());
            let (status, message, span) = match result {
                Ok(value)
                    if value.get("type").and_then(Json::as_str) == Some("Result")
                        && value.get("variant").and_then(Json::as_i64) == Some(1) =>
                {
                    ("failed", Some("test returned Err".into()), None)
                }
                Ok(_) => ("passed", None, None),
                Err(error) => (
                    match error.code {
                        "E_ASSERT_FAILED" => "failed",
                        "E_HOLE_REACHED" => "incomplete",
                        _ => "trap",
                    },
                    Some(format!("{}: {}", error.code, error.message)),
                    Some(error.span),
                ),
            };
            let drained = session.pending_roots.is_empty();
            let census = session
                .scheduler
                .world_mut()
                .trace_census(0, if drained { "after-drain" } else { "stopped" });
            let _ = census;
            reports.push(crate::TestReport {
                name: name.clone(),
                def: Some(*def),
                status: status.into(),
                message,
                span,
                assertion_values,
                failing_conjunct,
                false_conjuncts,
                result: None,
                executed_sites: session.world().executed_sites.clone(),
                performed_sites: session.world().performed_sites.clone(),
                loop_back_edges: session.world().loop_back_edges.clone(),
                executed_functions: session.world().executed_functions.clone(),
                trace: session.trace(),
            });
        }
        reports
    }

    pub fn reset(&mut self) {
        let next = self.generation() + 1;
        let old = std::mem::replace(
            &mut self.scheduler,
            Scheduler::new(World::new_generation("session", true, next)),
        )
        .into_world();
        for (id, op) in old.operations.iter().filter(|(_, op)| !op.retired) {
            self.retirements.push_back(Retirement {
                generation: old.generation,
                operation: *id,
                buffer: old.heap.slots[op.buffer.index].payload.clone(),
                token: Payload::CompletionToken { fenced: true },
            });
        }
        self.pending_roots.clear();
        self.outcomes.clear();
        self.script.clear();
        self.fake_state = FakeState::default();
    }
}

pub fn observation(value: Json) -> Json {
    fn stats(value: &Json) -> (usize, usize, bool) {
        let children: Vec<&Json> = match value {
            Json::Array(a) => a.iter().collect(),
            Json::Object(o) => o.iter().map(|(_, v)| v).collect(),
            _ => vec![],
        };
        let mut result = (
            1,
            1,
            value.get("truncated").and_then(Json::as_bool) == Some(true),
        );
        for child in children {
            let (count, depth, truncated) = stats(child);
            result.0 += count;
            result.1 = result.1.max(depth + 1);
            result.2 |= truncated;
        }
        result
    }
    let (count, depth, truncated) = stats(&value);
    let mut out = Json::object();
    out.set("value", value);
    out.set("count", count as i64);
    out.set("depth", depth as i64);
    out.set("max_depth", 16i64);
    out.set("max_values", 1024i64);
    out.set("max_items", 256i64);
    out.set("truncated", truncated);
    out
}

/// Build a checked program without changing checker identities.
pub fn checked_program(
    files: &[laser_syntax::ast::File],
    tables: &laser_sema::Tables,
) -> Arc<Program> {
    Arc::new(Program::new(files, tables))
}
