use super::{bytes, decode, k, native_result, output, BackgroundError, SyncRegistration};
use exact_module_door::{
    lease::{Admission, HostCoordinatorRegistry, LeaseId, WaiterId},
    CallOrigin, DoorError, ModuleDoor,
};
use serde_json::{json, Value as Json};
use std::collections::BTreeMap;

pub const WEB_DECLARED_REFUSAL: &str =
    "Web does not provide OS-scheduled headless background sync wakes (LLP 1209.003 D1)";
pub type Woken = Vec<(u64, LeaseId)>;
#[derive(Clone, Debug, PartialEq)]
pub enum DoorCallOutcome {
    Settled(Json, Woken),
    Queued { request_id: u64, waiter: WaiterId },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeadlessWakeBudget {
    pub max_duration_ms: u64,
    pub max_items: usize,
}
impl Default for HeadlessWakeBudget {
    fn default() -> Self {
        let (max_duration_ms, max_items) = decode(&output(k::bg_default));
        Self {
            max_duration_ms,
            max_items,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WakeOutcome {
    Drained {
        drained_count: usize,
    },
    Unknown {
        reason: String,
        drained_before_stop: usize,
        interrupted_items: usize,
    },
    BudgetExhausted {
        drained_count: usize,
        remaining_items: usize,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountSchedule {
    pub account_id: String,
    pub registration: SyncRegistration,
}

pub struct NativeBackgroundHost {
    state: Vec<u8>,
    // Immutable public output loan. Never used as input to a transition.
    published: std::sync::OnceLock<Box<[(String, WakeOutcome)]>>,
}

fn project<T: serde::de::DeserializeOwned>(v: Json) -> T {
    serde_json::from_value(v).unwrap()
}

fn invoke(state: &[u8], cmd: &Json, completion: Option<Json>) -> (Vec<u8>, Json) {
    let a = bytes(cmd);
    let c = completion.map(bytes);
    let mut size =
        super::limits::initial_capacity(state.len(), a.len(), c.as_ref().map_or(0, Vec::len));
    loop {
        let mut tmp = vec![0; size];
        let mut dst = vec![0; size];
        let mut reply = vec![0; size];
        let pair = match &c {
            Some(c) => k::bg_door(state, &a, c, &mut tmp, &mut dst, &mut reply),
            None => k::bg_native(state, &a, &mut tmp, &mut dst, &mut reply),
        }
        .unwrap();
        if pair == u64::MAX {
            size = super::next_capacity(size);
            continue;
        }
        assert_ne!(pair, u64::MAX - 1, "invalid background transport");
        let (n, m) = super::words(pair);
        assert!(n <= size && m <= size);
        dst.truncate(n);
        if n < dst.capacity() / 4 {
            dst.shrink_to_fit();
        }
        return (
            dst,
            if m == 0 {
                Json::Null
            } else {
                decode(&reply[..m])
            },
        );
    }
}
impl NativeBackgroundHost {
    fn apply(&mut self, cmd: &Json, c: Option<Json>) -> Json {
        let (next, answer) = invoke(&self.state, cmd, c);
        if !next.is_empty() {
            // Defer the typed projection until a caller actually borrows it.
            self.published.take();
            self.state = next;
        }
        answer
    }
    fn query<T: serde::de::DeserializeOwned>(&self, cmd: Json) -> T {
        let (state, answer) = invoke(&self.state, &cmd, None);
        assert!(state.is_empty());
        project(answer)
    }
    pub fn new(session_id: u64, generation: u64, budget: HeadlessWakeBudget) -> Self {
        let mut h = Self {
            state: vec![],
            published: Default::default(),
        };
        h.apply(
            &json!([
                "new",
                session_id,
                generation,
                [budget.max_duration_ms, budget.max_items]
            ]),
            None,
        );
        h
    }
    pub fn session_id(&self) -> u64 {
        self.query(json!(["session"]))
    }
    pub fn generation(&self) -> u64 {
        self.query(json!(["generation"]))
    }
    pub fn is_destroyed(&self) -> bool {
        self.query(json!(["dead"]))
    }
    pub fn scoped_task_id(&self, id: &str) -> String {
        self.query(json!(["scoped", id]))
    }
    pub fn register_sync(
        &mut self,
        acct: &str,
        reg: SyncRegistration,
    ) -> Result<(), BackgroundError> {
        let c = reg.constraints;
        let cmd = json!(["schedule",[acct,"registerSync",{"taskId":reg.task_id,"minIntervalMs":reg.min_interval_ms,"charging":c.charging,"unmetered":c.unmetered,"discretionary":c.discretionary}]]);
        native_result::<bool>(self.apply(&cmd, None)).map(|_| ())
    }
    pub fn unregister_sync(&mut self, id: &str) -> Result<bool, BackgroundError> {
        native_result(self.apply(
            &json!(["schedule",["","unregisterSync",{"taskId":id}]]),
            None,
        ))
    }
    pub fn cancel_account_schedules(&mut self, acct: &str) -> Result<usize, BackgroundError> {
        native_result(self.apply(&json!(["cancelAccount", acct]), None))
    }
    pub fn active_task_ids(&self) -> Vec<String> {
        self.query(json!(["ids"]))
    }
    pub fn wake_history(&self) -> &[(String, WakeOutcome)] {
        let (start, end) = super::words(k::bg_history(&self.state, true).unwrap());
        let rows = self.published.get_or_init(|| {
            let (a, b) = super::words(k::bg_history(&self.state, false).unwrap());
            decode(&self.state[a..b])
        });
        &rows[start..end]
    }
    pub fn run_headless_wake(
        &mut self,
        id: &str,
        n: usize,
        cost: u64,
        stop: Option<usize>,
    ) -> Result<WakeOutcome, BackgroundError> {
        native_result(self.apply(&json!(["wake", id, n, cost, stop]), None))
    }
    pub fn destroy(&mut self) {
        self.apply(&json!(["destroy"]), None);
    }
    pub fn take_resumed(&mut self) -> Vec<(u64, Result<Json, DoorError>)> {
        project(self.apply(&json!(["resumed"]), None))
    }

    fn drive(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        mut cmd: Json,
    ) -> Json {
        loop {
            let c = match cmd[0].as_str().unwrap() {
                "done" => return cmd[1].take(),
                "admit" => {
                    let (_, op, args, owner, origin): (
                        String,
                        String,
                        BTreeMap<String, Json>,
                        u64,
                        CallOrigin,
                    ) = project(cmd[1].clone());
                    let result = door.admit_call(
                        coords,
                        cmd[2].as_str().unwrap(),
                        &op,
                        &args,
                        owner,
                        origin,
                        project(cmd[3].clone()),
                        project(cmd[4].clone()),
                        project(cmd[5].clone()),
                        None,
                        None,
                    );
                    json!(result.map(|(ctx, adm)| (
                        ctx.request_id,
                        match adm {
                            Admission::Queued(w) => Some(w),
                            _ => None,
                        }
                    )))
                }
                "deliver" => {
                    let wire = bytes(&cmd[2]);
                    let outcome = decode(&output(|b| k::bg_settled_reply(&wire, b)));
                    json!(door.deliver_reply(coords, project(cmd[1].clone()), &outcome))
                }
                "cancelLease" => json!(door.cancel_call(coords, project(cmd[1].clone()))),
                "holds" => {
                    json!(door.holds_grant(project(cmd[1][0].clone()), project(cmd[1][1].clone())))
                }
                _ => Json::Null,
            };
            cmd = self.apply(&cmd, Some(c));
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn call_through_door(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        acct: &str,
        op: &str,
        args: BTreeMap<String, Json>,
        owner: u64,
        origin: CallOrigin,
    ) -> Result<DoorCallOutcome, DoorError> {
        let reply = self.drive(d, c, json!(["call", [acct, op, args, owner, origin]]));
        project::<Result<Json, DoorError>>(reply).map(|mut tag| {
            if let Some(pair) = tag.get_mut("Settled") {
                let (value, woken) = project(pair.take());
                DoorCallOutcome::Settled(value, woken)
            } else {
                let queued = &mut tag["Queued"];
                DoorCallOutcome::Queued {
                    request_id: project(queued["request_id"].take()),
                    waiter: project(queued["waiter"].take()),
                }
            }
        })
    }
    pub fn drain_woken(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        w: Woken,
    ) -> Woken {
        project(self.drive(d, c, json!(["drain", w, [], null])))
    }
    pub fn cancel_queued(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        id: u64,
    ) -> Option<Woken> {
        project(self.drive(d, c, json!(["cancel", id])))
    }
    pub fn destroy_through_door(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
    ) -> Woken {
        project(self.drive(d, c, json!(["teardown", []])))
    }
}
