#[cfg(test)]
mod tests;

use exact_engine_api::{DurableCompletion, DurableFailure, DurableFailureKind, Recovery};
use exact_module_door::lease::{Admission, HostCoordinatorRegistry, LeaseId};
use exact_module_door::views::ViewIncarnation;
use exact_module_door::{
    Binding, CallContext, CallOrigin, CallbackAuthority, DoorError, DoorTraceEvent, ModuleDoor,
};
use exact_module_schema::{ModuleSchema, RecoveryKind, Target, TypeRef, ViewReplayPolicy};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value as Json};
use std::collections::{BTreeMap, BTreeSet};

// ============================================================================
// L0: Schema-generated zero-code, zero-JS interpreter + web JS printer (E12)
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum L0Outcome {
    Value(Json),
    Error { code: String, message: String },
    Cancel,
    Timeout,
}

mod k;
mod l0;
mod packing;
mod store;
pub use l0::*;
use packing::put;
use store::{bytes, Table};
/// `durable` is owned by the test world and survives crash and relaunch (LLP 1172.008 E12).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReducerState {
    pub session: Json,
    pub durable: Json,
}

/// Immutable per-step read-only environment passed to every reducer transition (E12).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepEnv {
    pub now_ms: u64,
    pub target: Target,
    pub provider: String,
    pub grants: BTreeSet<String>,
    pub binding: Binding,
}

/// Complete closed L1 input alphabet (10 variants, LLP 1172.008 E12).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReducerInput {
    Call {
        request_id: u64,
        operation: String,
        args: BTreeMap<String, Json>,
    },
    CallbackResult {
        request_id: u64,
        callback_name: String,
        result: Result<Json, String>,
    },
    ViewInput {
        view_incarnation: ViewIncarnation,
        command_name: String,
        payload: Json,
    },
    Stimulus {
        kind: String,
        payload: Json,
    },
    StreamTick {
        stream_name: String,
    },
    Timer {
        wake_id: u64,
    },
    Overflow {
        stream_name: String,
    },
    Gap {
        stream_name: String,
        dropped_count: u64,
        first_lost_seq: u64,
        last_lost_seq: u64,
    },
    Cancel {
        request_id: u64,
    },
    DurableResult {
        durable_op_id: u64,
        idempotency_key: String,
        ok: bool,
        payload: Json,
    },
}

/// Complete closed L1 effect alphabet (8 variants, LLP 1172.008 E12).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReducerEffect {
    Reply {
        request_id: u64,
        result: Result<Json, String>,
    },
    Publish {
        name: String,
        value: Json,
    },
    EmitStream {
        stream_name: String,
        item: Json,
    },
    EndStream {
        stream_name: String,
        error: Option<String>,
    },
    InvokeCallback {
        request_id: u64,
        callback_name: String,
        args: BTreeMap<String, Json>,
    },
    ViewCommand {
        target: ViewIncarnation,
        required_mount_revision: u64,
        command_name: String,
        payload: Json,
        replay: ViewReplayPolicy,
    },
    Wake {
        wake_id: u64,
        at_ms: u64,
    },
    DurableIntent {
        durable_op_id: u64,
        idempotency_key: String,
        recovery: RecoveryKind,
        payload: Json,
    },
}

/// Pure package-owned L1 state-transition reducer (LLP 1172.008 E12).
pub trait L1Reducer {
    fn initial_state(&self) -> ReducerState;
    fn step(
        &self,
        state: &ReducerState,
        input: &ReducerInput,
        env: &StepEnv,
    ) -> (ReducerState, Vec<ReducerEffect>);
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingCallbackRecord {
    pub authority: CallbackAuthority,
    pub callback_name: String,
    pub args: BTreeMap<String, Json>,
    pub deadline_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmittedDurableIntent {
    pub durable_op_id: u64,
    pub idempotency_key: String,
    pub recovery: RecoveryKind,
    pub payload: Json,
}

/// Unified future-relevant explorer & app-verifier state snapshot (LLP 1172.008 E12).
/// Consumed identically by `DoorSubject::state_key` and `session/verify` (`Answers::state_key`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoorSnapshot {
    pub package_id: String,
    pub provider: String,
    pub binding: Binding,
    pub session_state: Json,
    pub durable_state: Json,
    pub pending_requests: BTreeSet<u64>,
    pub pending_wakes: BTreeMap<u64, u64>,
    pub stream_positions: BTreeMap<String, u64>,
    pub pending_gaps: BTreeMap<String, u64>,
    pub active_callbacks: Vec<(u64, String, u64)>,
}

impl DoorSnapshot {
    pub fn canonical_state_key(&self) -> Vec<u8> {
        let payload = packing::snapshot(self);
        let mut work = vec![0; payload.len() + 256];
        let mut digest = vec![0; 32];
        loop {
            match k::db_hash(&payload, &mut work, &mut digest).unwrap() {
                -1 => work.resize(crate::store::grow(work.len()), 0),
                32 => return digest,
                _ => unreachable!(),
            }
        }
    }
}
/// Drives an `L1Reducer` behind the single common `ModuleDoor`, tracking virtual-clock wakes,
/// streams, callbacks, view commands, and world-owned durable state across crash/relaunch (E12).
pub struct L1SessionHost<R: L1Reducer> {
    pub package_id: String,
    pub provider: String,
    pub binding: Binding,
    pub reducer: R,
    pub state: ReducerState,
    pub now_ms: u64,
    pub completed_replies: BTreeMap<u64, Result<Json, String>>,
    pub emitted_stream_items: BTreeMap<String, Vec<Json>>,
    pub ended_streams: BTreeMap<String, Option<String>>,
    pub pending_callbacks: BTreeMap<u64, PendingCallbackRecord>,
    pub pending_wakes: BTreeMap<u64, u64>,
    pub pending_gaps: BTreeMap<String, u64>,
    /// World-owned durable log surviving crash/relaunch so settled `DurableIntent`s never re-emit.
    pub durable_emitted: Vec<EmittedDurableIntent>,
    pub durable_settled: BTreeMap<String, DurableCompletion>,
}

impl<R: L1Reducer> L1SessionHost<R> {
    pub fn new(
        package_id: impl Into<String>,
        provider: impl Into<String>,
        binding: Binding,
        reducer: R,
    ) -> Self {
        let state = reducer.initial_state();
        Self {
            package_id: package_id.into(),
            provider: provider.into(),
            binding,
            reducer,
            state,
            now_ms: 0,
            completed_replies: BTreeMap::new(),
            emitted_stream_items: BTreeMap::new(),
            ended_streams: BTreeMap::new(),
            pending_callbacks: BTreeMap::new(),
            pending_wakes: BTreeMap::new(),
            pending_gaps: BTreeMap::new(),
            durable_emitted: Vec::new(),
            durable_settled: BTreeMap::new(),
        }
    }

    fn env(&self, door: &ModuleDoor) -> StepEnv {
        StepEnv {
            now_ms: self.now_ms,
            target: door.target,
            provider: self.provider.clone(),
            grants: BTreeSet::new(),
            binding: self.binding,
        }
    }

    /// Submits a call through the common `ModuleDoor` and, if admitted immediately, steps the reducer.
    #[allow(clippy::too_many_arguments)]
    pub fn call(
        &mut self,
        door: &mut ModuleDoor,
        coordinators: &mut HostCoordinatorRegistry,
        operation: &str,
        args: BTreeMap<String, Json>,
        owner: u64,
        origin: CallOrigin,
        user_activation: bool,
        foreground: bool,
        parent_lease: Option<LeaseId>,
    ) -> Result<(CallContext, Admission), DoorError> {
        let (ctx, admission) = door.admit_call(
            coordinators,
            &self.package_id,
            operation,
            &args,
            owner,
            origin,
            user_activation,
            foreground,
            false,
            parent_lease,
            None,
        )?;
        if k::db_admit(match admission {
            Admission::Acquired(_) => 1,
            Admission::Inherited(_) => 2,
            _ => 0,
        })
        .unwrap()
        {
            let input = ReducerInput::Call {
                request_id: ctx.request_id,
                operation: operation.into(),
                args,
            };
            self.apply_input(door, coordinators, input)?;
        }
        Ok((ctx, admission))
    }

    /// Feeds any closed `ReducerInput` (`CallbackResult`, `ViewInput`, `Stimulus`, `Timer`,
    /// `StreamTick`, `Overflow`, `Gap`, `Cancel`, `DurableResult`) through the reducer and door.
    pub fn apply_input(
        &mut self,
        door: &mut ModuleDoor,
        coordinators: &mut HostCoordinatorRegistry,
        input: ReducerInput,
    ) -> Result<Vec<ReducerEffect>, DoorError> {
        let code = match &input {
            ReducerInput::Cancel { .. } => 9,
            ReducerInput::Gap { .. } => 8,
            ReducerInput::DurableResult { .. } => 10,
            _ => 0,
        };
        match (k::db_pre(code).unwrap(), &input) {
            (1, ReducerInput::Cancel { request_id }) => {
                door.cancel_call(coordinators, *request_id);
                self.pending_callbacks.remove(request_id);
            }
            (
                2,
                ReducerInput::Gap {
                    stream_name,
                    dropped_count,
                    ..
                },
            ) => {
                let total = self.pending_gaps.entry(stream_name.clone()).or_default();
                *total = checked_sum(*total, k::db_gap(*total, *dropped_count).unwrap());
            }
            (
                3,
                ReducerInput::DurableResult {
                    durable_op_id,
                    idempotency_key,
                    ok,
                    payload,
                },
            ) => {
                let outcome = if *ok {
                    Ok(serde_json::to_vec(payload).unwrap_or_default())
                } else {
                    Err(DurableFailure {
                        kind: DurableFailureKind::Unavailable,
                        message: payload.to_string(),
                    })
                };
                let completion = DurableCompletion {
                    operation: *durable_op_id,
                    attempt: 1,
                    recovery: Recovery::Idempotent,
                    outcome,
                };
                self.durable_settled
                    .insert(idempotency_key.clone(), completion.clone());
                door.settle_durable(*durable_op_id, idempotency_key.clone(), completion);
            }

            _ => {}
        }
        let env = self.env(door);
        let (next, effects) = self.reducer.step(&self.state, &input, &env);
        self.state = next;
        for e in &effects {
            use ReducerEffect::*;
            let tag = match e {
                Reply { .. } => 1,
                Publish { .. } => 2,
                EmitStream { .. } => 3,
                EndStream { .. } => 4,
                InvokeCallback { .. } => 5,
                ViewCommand { .. } => 6,
                Wake { .. } => 7,
                DurableIntent { .. } => 8,
            };
            let settled = if let DurableIntent {
                idempotency_key, ..
            } = e
            {
                self.durable_settled.get(idempotency_key)
            } else {
                None
            };
            let mut auth = None;
            let mut phase = 0;
            loop {
                let cmd = k::db_next(tag, phase, auth.is_some() || settled.is_some()).unwrap();
                phase += 1;
                match (cmd, e) {
                    (0, _) => break,
                    (1, Reply { request_id, .. }) => {
                        self.pending_callbacks.remove(request_id);
                    }
                    (2, Reply { request_id, result }) => {
                        door.deliver_reply(coordinators, *request_id, result)?;
                    }
                    (3, Reply { request_id, result }) => {
                        self.completed_replies.insert(*request_id, result.clone());
                    }
                    (4, Publish { name, value }) => {
                        door.publish_value(&self.package_id, name, value.clone())
                    }
                    (5, EmitStream { stream_name, item }) => self
                        .emitted_stream_items
                        .entry(stream_name.clone())
                        .or_default()
                        .push(item.clone()),
                    (6, EndStream { stream_name, error }) => {
                        self.ended_streams
                            .insert(stream_name.clone(), error.clone());
                    }
                    (7, InvokeCallback { request_id, .. }) => {
                        auth = door.issue_callback_authority(*request_id)
                    }
                    (8, InvokeCallback { callback_name, .. }) => {
                        door.deliver_callback(auth.unwrap(), callback_name)?
                    }
                    (
                        9,
                        InvokeCallback {
                            request_id,
                            callback_name,
                            args,
                        },
                    ) => {
                        self.pending_callbacks.insert(
                            *request_id,
                            PendingCallbackRecord {
                                authority: auth.unwrap(),
                                callback_name: callback_name.clone(),
                                args: args.clone(),
                                deadline_ms: checked_sum(
                                    self.now_ms,
                                    k::db_deadline(self.now_ms).unwrap(),
                                ),
                            },
                        );
                    }
                    (
                        10,
                        ViewCommand {
                            target,
                            required_mount_revision,
                            command_name,
                            payload,
                            replay,
                        },
                    ) => {
                        door.record_view_command(
                            true,
                            *target,
                            *required_mount_revision,
                            command_name,
                            payload.clone(),
                            *replay,
                        );
                    }
                    (11, Wake { wake_id, at_ms }) => {
                        self.pending_wakes.insert(*wake_id, *at_ms);
                    }
                    (
                        12,
                        DurableIntent {
                            durable_op_id,
                            idempotency_key,
                            ..
                        },
                    ) => {
                        let completion = settled.unwrap();
                        let payload = completion
                            .outcome
                            .as_ref()
                            .ok()
                            .and_then(|b| serde_json::from_slice(b).ok())
                            .unwrap_or(Json::Null);
                        let replay = ReducerInput::DurableResult {
                            durable_op_id: *durable_op_id,
                            idempotency_key: idempotency_key.clone(),
                            ok: completion.outcome.is_ok(),
                            payload,
                        };
                        self.state = self.reducer.step(&self.state, &replay, &env).0;
                    }
                    (
                        13,
                        DurableIntent {
                            durable_op_id,
                            idempotency_key,
                            recovery,
                            payload,
                        },
                    ) => self.durable_emitted.push(EmittedDurableIntent {
                        durable_op_id: *durable_op_id,
                        idempotency_key: idempotency_key.clone(),
                        recovery: *recovery,
                        payload: payload.clone(),
                    }),
                    _ => unreachable!(),
                }
            }
        }
        Ok(effects)
    }
    pub fn advance_clock(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        to: u64,
    ) -> Result<Vec<u64>, DoorError> {
        self.now_ms = to;
        let (ids, times): (Vec<_>, Vec<_>) =
            self.pending_wakes.iter().map(|(&k, &v)| (k, v)).unzip();
        let mut order = vec![0; ids.len()];
        let n = k::db_due(&ids, &times, to, &mut order).unwrap();
        let mut fired = vec![];
        for &i in &order[..usize::try_from(n).unwrap()] {
            let wake_id = ids[usize::try_from(i).unwrap()];
            self.pending_wakes.remove(&wake_id);
            self.apply_input(door, coords, ReducerInput::Timer { wake_id })?;
            fired.push(wake_id);
        }
        Ok(fired)
    }
    pub fn crash_and_relaunch(&mut self) {
        let reset = k::db_reset_mask().unwrap();
        if reset & 1 != 0 {
            self.state.session = self.reducer.initial_state().session
        }
        if reset & 2 != 0 {
            self.completed_replies.clear()
        }
        if reset & 4 != 0 {
            self.pending_callbacks.clear()
        }
        if reset & 8 != 0 {
            self.pending_wakes.clear()
        }
        if reset & 16 != 0 {
            self.emitted_stream_items.clear()
        }
        if reset & 32 != 0 {
            self.ended_streams.clear()
        }
        if reset & 64 != 0 {
            self.pending_gaps.clear()
        }
    }

    /// Produces the unified explorer + `session/verify` state snapshot (LLP 1172.008 E12).
    pub fn snapshot(&self, door: &ModuleDoor) -> DoorSnapshot {
        let mut pending_requests = BTreeSet::new();
        for &req_id in self.pending_callbacks.keys() {
            pending_requests.insert(req_id);
        }
        let marker = k::db_pending(
            u64::try_from(door.pending_call_count()).unwrap(),
            u64::try_from(pending_requests.len()).unwrap(),
        )
        .unwrap();
        if marker != u64::MAX {
            pending_requests.insert(marker);
        }
        let stream_positions = self
            .emitted_stream_items
            .iter()
            .map(|(k, v)| (k.clone(), u64::try_from(v.len()).unwrap()))
            .collect();
        let active_callbacks = self
            .pending_callbacks
            .iter()
            .map(|(&req, rec)| (req, rec.callback_name.clone(), rec.deadline_ms))
            .collect();
        DoorSnapshot {
            package_id: self.package_id.clone(),
            provider: self.provider.clone(),
            binding: self.binding,
            session_state: self.state.session.clone(),
            durable_state: self.state.durable.clone(),
            pending_requests,
            pending_wakes: self.pending_wakes.clone(),
            stream_positions,
            pending_gaps: self.pending_gaps.clone(),
            active_callbacks,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NormalizedDoorAction {
    CallAdmitted {
        package_id: String,
        operation: String,
        inherited_lease: bool,
    },
    CallRefused {
        package_id: String,
        operation: String,
    },
    CallCompleted {
        package_id: String,
        operation: String,
    },
    CallCancelled,
    CallbackInvoked {
        callback_name: String,
    },
    CallbackDroppedStale {
        callback_name: String,
    },
    Published {
        package_id: String,
        name: String,
    },
    ViewCommandRecorded {
        command_name: String,
    },
    ViewCommandDelivered {
        command_name: String,
    },
    ViewCommandDiscarded {
        command_name: String,
    },
    DurableIssued {
        recovery: Recovery,
    },
    DurableSettled {
        ok: bool,
    },
    SessionDestroyed,
}
pub const MAX_REORDER: usize = 2;
/// Conditional protocol assumption printed in every verification receipt (`LLP 1196` D4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolAssumption {
    pub package_id: String,
    pub version: String,
    pub binding: Binding,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolCoverage {
    pub assumptions: Vec<ProtocolAssumption>,
    pub unmodeled_packages: Vec<String>,
    pub coverage_complete: bool,
}
pub fn normalize_door_trace(events: &[DoorTraceEvent]) -> Vec<NormalizedDoorAction> {
    events
        .iter()
        .filter_map(|e| {
            let (tag, input) = packing::event(e);
            let data = bytes(|d| k::db_normalize(tag, &input, d).unwrap());
            if data.is_empty() {
                None
            } else {
                Some(serde_json::from_slice(&data).unwrap())
            }
        })
        .collect()
}
pub fn compare_door_traces(
    double: &[DoorTraceEvent],
    reference: &[DoorTraceEvent],
) -> Result<(), String> {
    let a = normalize_door_trace(double);
    let b = normalize_door_trace(reference);
    if k::db_equal(
        &serde_json::to_vec(&a).unwrap(),
        &serde_json::to_vec(&b).unwrap(),
    )
    .unwrap()
    {
        Ok(())
    } else {
        Err(message(1, &format!("{a:?}"), &format!("{b:?}"), 0))
    }
}
fn message(code: u32, value: &str, second: &str, step: u32) -> String {
    String::from_utf8(bytes(|d| {
        k::db_message(code, value.as_bytes(), second.as_bytes(), step, d).unwrap()
    }))
    .unwrap()
}
pub fn bounded_reorder_schedules<T: Clone>(events: &[T], max_reorder: usize) -> Vec<Vec<T>> {
    let mut words = vec![0; events.len() + 1];
    let mut checked = true;
    let count = loop {
        let n = k::db_bounded_reorder_schedules(
            events.len().try_into().unwrap(),
            u64::try_from(max_reorder).unwrap(),
            checked,
            &mut words,
        )
        .unwrap();
        if n == -2 {
            overflow();
            checked = false;
            continue;
        }
        if n >= 0 {
            break usize::try_from(n).unwrap();
        }
        words.resize(crate::store::grow(words.len()), 0)
    };
    let mut data = &words[..count];
    let mut rows = vec![];
    while let Some((&size, rest)) = data.split_first() {
        let (row, tail) = rest.split_at(usize::try_from(size).unwrap());
        rows.push(
            row.iter()
                .map(|&i| events[usize::try_from(i).unwrap()].clone())
                .collect(),
        );
        data = tail;
    }
    rows
}
pub fn verify_reducer_purity<R: L1Reducer>(
    reducer: &R,
    schedule: &[(StepEnv, ReducerInput)],
    fork_index: usize,
) -> Result<(), String> {
    let mut trace = vec![];
    let mut state = reducer.initial_state();
    let mut checkpoint = state.clone();
    let (mut phase, mut i, mut equal) = (0, 0, true);
    // Every fork past the end skips the suffix entirely.
    let fork = u32::try_from(fork_index.min(schedule.len())).unwrap();
    loop {
        let action =
            k::db_purity(phase, i, schedule.len().try_into().unwrap(), fork, equal).unwrap();
        match action {
            3 => {
                phase = 1;
                i = 0;
                state = reducer.initial_state();
                continue;
            }
            4 => {
                phase = 2;
                i = fork;
                state = checkpoint.clone();
                continue;
            }
            5 => return Ok(()),
            6 | 7 => return Err(message(action, "", "", i - 1)),
            2 => checkpoint = state.clone(),
            _ => {}
        }
        let (env, input) = &schedule[usize::try_from(i).unwrap()];
        let entry = reducer.step(&state, input, env);
        state = entry.0.clone();
        if action == 0 {
            equal = k::db_reducer_equal(
                &serde_json::to_vec(&trace[usize::try_from(i).unwrap()]).unwrap(),
                &serde_json::to_vec(&entry).unwrap(),
            )
            .unwrap();
        } else {
            trace.push(entry)
        }
        i += 1;
    }
}
fn line(p: &str, v: &str, b: u32) -> String {
    String::from_utf8(bytes(|d| {
        k::db_line(p.as_bytes(), v.as_bytes(), b, d).unwrap()
    }))
    .unwrap()
}
impl ProtocolAssumption {
    pub fn receipt_line(&self) -> String {
        line(
            &self.package_id,
            &self.version,
            match self.binding {
                Binding::Double => 1,
                Binding::Fixture => 2,
                Binding::Real => 3,
            },
        )
    }
}
impl ProtocolCoverage {
    pub fn evaluate(
        reached: &BTreeSet<String>,
        modeled: &BTreeMap<String, (String, Binding)>,
    ) -> Self {
        let mut a = vec![];
        let mut b = vec![];
        for p in reached {
            put(&mut a, p)
        }
        for p in modeled.keys() {
            put(&mut b, p)
        }
        let flags = bytes(|d| k::db_coverage(&a, &b, d).unwrap());
        let mut result = Self {
            coverage_complete: flags[0] != 0,
            assumptions: vec![],
            unmodeled_packages: vec![],
        };
        for (p, flag) in reached.iter().zip(&flags[1..]) {
            if *flag == 0 {
                result.unmodeled_packages.push(p.clone())
            } else {
                let (version, binding) = modeled[p].clone();
                result.assumptions.push(ProtocolAssumption {
                    package_id: p.clone(),
                    version,
                    binding,
                });
            }
        }
        result
    }
    pub fn receipt_lines(&self) -> Vec<String> {
        self.assumptions
            .iter()
            .map(ProtocolAssumption::receipt_line)
            .chain(self.unmodeled_packages.iter().map(|p| line(p, "", 0)))
            .collect()
    }
}

fn checked_sum(previous: u64, total: u64) -> u64 {
    if k::db_add_refused(previous, total, true).unwrap() {
        overflow();
    }
    total
}

// K reports overflow before publication. Let this crate's own arithmetic
// policy raise the Rust panic, or permit the wrapping K result.
fn overflow() {
    let _ = std::hint::black_box(u64::MAX) + 1;
}
