// Both doors are real. The second one records external completions separately
// from the host result so the same script can run without callbacks in Pilot.
use exact_module_door::{
    lease::{Admission, HostCoordinatorRegistry},
    Binding, CallOrigin, ModuleDoor, PermissionState, SessionGrants,
};
use exact_module_schema::Target;
use exact_pkg_background::{native::*, schema, PACKAGE_ID};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const FLAGS: (bool, bool, bool) = (false, true, false);
struct Door(ModuleDoor, HostCoordinatorRegistry);
impl Door {
    fn new(session: u64) -> Self {
        let mut grants = SessionGrants::default();
        grants.allow_capability("background.sync");
        let mut d =
            ModuleDoor::new(session, 1, Target::Ios, vec![schema()], grants, false).unwrap();
        d.bind_package(
            PACKAGE_ID,
            "default",
            Binding::Real,
            ["sync".into()].into(),
            true,
            PermissionState::Granted,
        )
        .unwrap();
        Self(d, Default::default())
    }
    fn admit(
        &mut self,
        op: &str,
        args: &BTreeMap<String, Value>,
        owner: u64,
    ) -> Result<(u64, Option<u64>), exact_module_door::DoorError> {
        self.0
            .admit_call(
                &mut self.1,
                PACKAGE_ID,
                op,
                args,
                owner,
                CallOrigin::App,
                FLAGS.0,
                FLAGS.1,
                FLAGS.2,
                None,
                None,
            )
            .map(|(ctx, adm)| {
                (
                    ctx.request_id,
                    match adm {
                        Admission::Queued(w) => Some(w.0),
                        _ => None,
                    },
                )
            })
    }
    fn release(&mut self, id: u64) -> Woken {
        self.0
            .deliver_reply(&mut self.1, id, &Ok(json!(true)))
            .unwrap()
    }
    fn cancel(&mut self, id: u64) -> Woken {
        self.0.cancel_call(&mut self.1, id)
    }
}
fn args(id: &str) -> BTreeMap<String, Value> {
    BTreeMap::from([
        ("taskId".into(), json!(id)),
        ("minIntervalMs".into(), json!(60000)),
    ])
}
struct Trace {
    host: NativeBackgroundHost,
    steps: Vec<Value>,
}
impl Trace {
    fn new(id: u64) -> Self {
        let b = HeadlessWakeBudget::default();
        Self {
            host: NativeBackgroundHost::new(id, 1, b),
            steps: vec![json!([
                ["new", id, 1, [b.max_duration_ms, b.max_items]],
                null
            ])],
        }
    }
    fn observe(&mut self) {
        self.steps
            .push(json!([["ids"], self.host.active_task_ids()]));
        self.steps
            .push(json!([["resumed"], self.host.take_resumed()]));
        self.steps.push(json!([["dead"], self.host.is_destroyed()]));
    }
    fn emit(mut self) {
        self.observe();
        println!("{}", json!(["host", self.steps]));
    }
    fn call(
        &mut self,
        d: &mut Door,
        mirror: &mut Door,
        acct: &str,
        op: &str,
        args: BTreeMap<String, Value>,
        owner: u64,
    ) -> u64 {
        let cmd = json!(["call", [acct, op, args, owner, "app"]]);
        let result = self.host.call_through_door(
            &mut d.0,
            &mut d.1,
            acct,
            op,
            args.clone(),
            owner,
            CallOrigin::App,
        );
        let mut effects = vec![json!(["call", null])];
        let mut id = 0;
        if !self.host.is_destroyed() {
            let admission = mirror.admit(op, &args, owner);
            let request = json!(["admit", cmd[1], PACKAGE_ID, FLAGS.0, FLAGS.1, FLAGS.2]);
            effects.push(json!(["admit", admission, request]));
            if let Ok((req, waiter)) = admission {
                id = req;
                if waiter.is_none() {
                    let answer = match &result {
                        Ok(DoorCallOutcome::Settled(val, _)) => Ok(val.clone()),
                        Err(e) => Err(format!("{e:?}")),
                        _ => panic!(),
                    };
                    let delivered = mirror.0.deliver_reply(&mut mirror.1, id, &answer);
                    effects.push(json!(["run", null]));
                    effects.push(json!(["deliver", delivered]));
                    if delivered.is_ok() {
                        effects.push(json!(["drain", null]));
                    }
                }
            }
        }
        let value = match result {
            Ok(DoorCallOutcome::Queued { request_id, waiter }) => {
                json!({"Ok":{"Queued":{"request_id":request_id,"waiter":waiter}}})
            }
            Ok(DoorCallOutcome::Settled(v, w)) => json!({"Ok":{"Settled":[v,w]}}),
            Err(e) => json!({"Err":e}),
        };
        self.steps.push(json!([cmd, ["done", value], effects]));
        self.steps
            .push(json!([["ids"], self.host.active_task_ids()]));
        id
    }
    fn drain(&mut self, d: &mut Door, mirror: &mut Door, w: Woken, local: bool) {
        let cmd = json!(["drain", w, [], null]);
        let effects = flow(mirror, w.clone(), local);
        let result = self.host.drain_woken(&mut d.0, &mut d.1, w);
        self.steps.push(json!([cmd, ["done", result], effects]));
    }
}
fn flow(mirror: &mut Door, w: Woken, local: bool) -> Vec<Value> {
    let mut events = vec![];
    let mut pending = std::collections::VecDeque::from(w);
    while let Some((id, lease)) = pending.pop_front() {
        events.push(json!(["drain", null]));
        if local {
            events.push(json!(["run", null]));
            let more = mirror.release(id);
            events.push(json!(["deliver",{"Ok":more}]));
            pending.extend(more);
        } else {
            events.push(json!(["holds", mirror.0.holds_grant(id, lease)]));
        }
    }
    events.push(json!(["drain", null]));
    events
}

pub fn vectors() {
    let (mut d, mut mirror) = (Door::new(2), Door::new(2));
    let mut t = Trace::new(2);
    let mut a = args("notes.outbox.drain");
    a.insert("unmetered".into(), json!(true));
    t.call(&mut d, &mut mirror, "acct-1", "registerSync", a, 1);
    t.call(
        &mut d,
        &mut mirror,
        "acct-1",
        "unregisterSync",
        BTreeMap::from([("taskId".into(), json!("notes.outbox.drain"))]),
        1,
    );
    t.call(&mut d, &mut mirror, " ", "registerSync", args("bad"), 1);
    t.call(&mut d, &mut mirror, "a", "invalid", args("x"), 1);
    t.host.destroy();
    t.steps.push(json!([["destroy"], null]));
    t.call(&mut d, &mut mirror, "a", "registerSync", args("retired"), 1);
    t.emit();
    for (task, next, mode, foreign, session) in [
        ("must-wait", "", 0, false, 1),
        ("must-wait", "", 0, false, 2),
        ("withdrawn", "", 1, false, 1),
        ("dropped", "", 2, false, 1),
        ("cancelled", "successor", 3, false, 1),
        ("destroyed", "", 4, false, 1),
        ("cancelled-3", "successor-3", 3, true, 1),
        ("destroyed-4", "successor-4", 4, true, 1),
        ("first", "second", 0, false, 19),
        ("destroyed", "", 5, false, 1),
        ("double", "teardown", 4, false, 1),
    ] {
        let (mut d, mut mirror) = (Door::new(session), Door::new(session));
        let mut t = Trace::new(session);
        let mut other = Trace::new(2);
        let (acct, owner, hold) = if session == 19 {
            ("a", 1, "hold")
        } else {
            ("acct-1", 10, "holder")
        };
        let holder = d.admit("registerSync", &args(hold), owner).unwrap().0;
        assert_eq!(
            mirror.admit("registerSync", &args(hold), owner).unwrap().0,
            holder
        );
        let id = t.call(
            &mut d,
            &mut mirror,
            acct,
            "registerSync",
            args(task),
            owner + 1,
        );
        if !next.is_empty() {
            let h = if foreign { &mut other } else { &mut t };
            h.call(
                &mut d,
                &mut mirror,
                acct,
                "registerSync",
                args(next),
                if session == 19 { 3 } else { 11 },
            );
        }
        let mut w = vec![];
        if mode != 1 && mode != 2 {
            w = d.release(holder);
            assert_eq!(w, mirror.release(holder));
        }
        let mut elsewhere = vec![];
        if mode == 1 || mode == 3 {
            let result = t.host.cancel_queued(&mut d.0, &mut d.1, id);
            let wake = mirror.cancel(id);
            let mut effects = vec![json!(["cancel", null]), json!(["cancelLease", wake])];
            effects.extend(flow(&mut mirror, wake, !foreign));
            t.steps
                .push(json!([["cancel", id], ["done", result], effects]));
            elsewhere = result.unwrap();
            let absent = t.host.cancel_queued(&mut d.0, &mut d.1, id);
            t.steps.push(json!([
                ["cancel", id],
                ["done", absent],
                [["cancel", null]]
            ]));
        }
        if mode == 2 || mode == 4 {
            elsewhere = t.host.destroy_through_door(&mut d.0, &mut d.1);
            let mut effects = vec![];
            let mut wake = vec![];
            for req in id..=if task == "double" { id + 1 } else { id } {
                let more = mirror.cancel(req);
                effects.extend([json!(["teardown", null]), json!(["cancelLease", more])]);
                wake.extend(more);
            }
            effects.push(json!(["teardown", null]));
            effects.extend(flow(&mut mirror, wake, false));
            t.steps
                .push(json!([["teardown", []], ["done", elsewhere], effects]));
        }
        if mode == 5 {
            t.host.destroy();
            t.steps.push(json!([["destroy"], null]));
        }
        if mode == 1 || mode == 2 {
            w = d.release(holder);
            assert_eq!(w, mirror.release(holder));
        }
        t.drain(&mut d, &mut mirror, w, mode == 0 || mode == 5);
        if foreign {
            other.drain(&mut d, &mut mirror, elsewhere, true);
            other.emit();
        }
        t.emit();
    }
}
