use crate::{
    LocalNotification, LocalTrigger, NotificationActionEvent, NotificationCenterCore,
    NotificationError, PACKAGE_ID,
};
use exact_module_door::lease::{Admission, HostCoordinatorRegistry, LeaseId, WaiterId};
use exact_module_door::{CallOrigin, DoorError, ModuleDoor};
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use std::collections::BTreeMap;

/// Outcome of calling an operation through `ModuleDoor` without discarding queued admissions.
#[derive(Clone, Debug, PartialEq)]
pub enum DoorCallOutcome {
    /// The call ran. The second field holds the calls its release woke that other hosts
    /// queued on the same door; each goes to its own host's `drain_woken`.
    Settled(Json, Woken),
    Queued {
        request_id: u64,
        waiter: WaiterId,
    },
}

/// Calls the door granted a lease to, by request ID, in wake order.
pub type Woken = Vec<(u64, LeaseId)>;

/// Local reminder with an optional validated tap-to-URL route for Notes entry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalReminder {
    pub id: String,
    pub channel_id: String,
    pub title: String,
    pub body: String,
    pub trigger: LocalTrigger,
    pub tap_url: Option<String>,
    pub data: Json,
}
use crate::{
    bytes, check, k,
    store::{fields, Fifo, Indexed},
};
fn list(values: &[String]) -> Vec<u8> {
    let mut data = vec![];
    for v in values {
        data.extend(u32::try_from(v.len()).unwrap().to_le_bytes());
        data.extend(v.as_bytes())
    }
    data
}
pub fn validate_tap_url(
    raw: &str,
    schemes: &[String],
    hosts: &[String],
) -> Result<String, NotificationError> {
    let data =
        bytes(|d| k::nt_validate_tap_url(raw.as_bytes(), &list(schemes), &list(hosts), d).unwrap());
    let s = String::from_utf8(data[1..].to_vec()).unwrap();
    if data[0] == b'Y' {
        Ok(s)
    } else {
        Err(NotificationError::InvalidTapUrl(s))
    }
}
pub struct NativeNotificationsHost {
    session_id: u64,
    generation: u64,
    allowed_schemes: Vec<String>,
    allowed_hosts: Vec<String>,
    core: NotificationCenterCore,
    scheduled: Indexed<Json>,
    routed: Fifo<NotificationActionEvent>,
    queued: Indexed<BTreeMap<String, Json>>,
    resumed: Fifo<(u64, Result<Json, DoorError>)>,
}
impl NativeNotificationsHost {
    pub fn new(
        session_id: u64,
        generation: u64,
        allowed_schemes: Vec<String>,
        allowed_hosts: Vec<String>,
    ) -> Self {
        Self {
            session_id,
            generation,
            allowed_schemes,
            allowed_hosts,
            core: Default::default(),
            scheduled: Default::default(),
            routed: Default::default(),
            queued: Default::default(),
            resumed: Default::default(),
        }
    }
    pub fn session_id(&self) -> u64 {
        self.session_id
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn is_destroyed(&self) -> bool {
        self.core.destroyed
    }
    pub fn scoped_identifier(&self, id: &str) -> String {
        String::from_utf8(bytes(|dst| {
            k::nt_scoped_identifier(self.session_id, self.generation, id.as_bytes(), dst).unwrap()
        }))
        .unwrap()
    }
    pub fn upsert_channel(
        &mut self,
        id: &str,
        name: &str,
        importance: u8,
        sound: Option<String>,
        apply_hatch: bool,
    ) -> Result<(), NotificationError> {
        self.core
            .upsert_channel(id, name, importance, sound, apply_hatch)
            .map(|_| ())
    }
    fn route(&self, url: &str) -> Result<String, NotificationError> {
        validate_tap_url(url, &self.allowed_schemes, &self.allowed_hosts)
    }
    pub fn schedule_reminder(&mut self, r: LocalReminder) -> Result<(), NotificationError> {
        check(5, self.is_destroyed(), &r.id, "", 0, 0, false)?;
        if let Some(url) = &r.tap_url {
            self.route(url)?;
        }
        let route = list(r.tap_url.as_slice());
        self.core.schedule_local(LocalNotification {
            id: r.id.clone(),
            channel_id: r.channel_id,
            title: r.title,
            body: r.body,
            trigger: r.trigger,
            attachment_uri: None,
            data: r.data.clone(),
        })?;
        self.scheduled.put(r.id.as_bytes(), &route, r.data);
        Ok(())
    }
    pub fn cancel_reminder(&mut self, id: &str) -> Result<bool, NotificationError> {
        check(0, self.is_destroyed(), "", "", 0, 0, false)?;
        Ok(k::nt_transition(
            4,
            self.scheduled.remove(id.as_bytes()).is_some(),
            self.core.clear_delivered(id),
        )
        .unwrap()
            == 1)
    }
    pub fn scheduled_ids(&self) -> Vec<String> {
        self.scheduled
            .keys()
            .into_iter()
            .map(|v| String::from_utf8(v).unwrap())
            .collect()
    }
    pub fn deliver_tap(
        &mut self,
        id: &str,
        action_id: &str,
        foreground: bool,
        navigate_override: Option<String>,
    ) -> Result<Option<String>, NotificationError> {
        check(0, self.is_destroyed(), "", "", 0, 0, false)?;
        let r = self.scheduled.get(id.as_bytes());
        let saved = r
            .as_ref()
            .and_then(|(image, _)| fields(image).next())
            .map(|v| std::str::from_utf8(v).unwrap());
        let navigate =
            match k::nt_transition(2, saved.is_some(), navigate_override.is_some()).unwrap() {
                4 => saved,
                8 => navigate_override.as_deref(),
                _ => None,
            }
            .map(|url| self.route(url))
            .transpose()?;
        let e = NotificationActionEvent {
            notification_id: id.into(),
            action_id: action_id.into(),
            foreground,
            navigate: navigate.clone(),
            data: r.map_or(Json::Null, |(_, data)| data.clone()),
        };
        self.core.handle_tap_or_action(e.clone())?;
        self.routed.push(e);
        Ok(navigate)
    }
    pub fn drain_actions(&mut self) -> Vec<Json> {
        self.core.drain_actions()
    }
    pub fn routed_taps(&self) -> &[NotificationActionEvent] {
        self.routed.view()
    }
    fn destroyed_error(&self) -> DoorError {
        DoorError::SessionDestroyed {
            session_id: self.session_id,
        }
    }
    pub fn call_through_door(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        operation: &str,
        args: BTreeMap<String, Json>,
        owner: u64,
        origin: CallOrigin,
    ) -> Result<DoorCallOutcome, DoorError> {
        let mut origin = Some(origin);
        let (mut completed, mut id) = (0, 0);
        let (mut outcome, mut failure, mut waiting) = (None, None, None);
        let mut woken = vec![];
        loop {
            completed = k::nt_dispatch(
                completed,
                self.is_destroyed(),
                waiting.is_some(),
                failure.is_some(),
            )
            .unwrap();
            match completed {
                1 => match door.admit_call(
                    coords,
                    PACKAGE_ID,
                    operation,
                    &args,
                    owner,
                    origin.take().unwrap(),
                    false,
                    true,
                    false,
                    None,
                    None,
                ) {
                    Ok((ctx, admission)) => {
                        id = ctx.request_id;
                        if let Admission::Queued(waiter) = admission {
                            waiting = Some(waiter)
                        }
                    }
                    Err(e) => failure = Some(e),
                },
                2 => outcome = Some(self.run(operation, &args)),
                3 => return Err(self.destroyed_error()),
                4 => {
                    self.queued
                        .put(&id.to_be_bytes(), operation.as_bytes(), args);
                    return Ok(DoorCallOutcome::Queued {
                        request_id: id,
                        waiter: waiting.unwrap(),
                    });
                }
                5 => match door.deliver_reply(coords, id, &reply(outcome.as_ref().unwrap())) {
                    Ok(v) => woken = v,
                    Err(e) => failure = Some(e),
                },
                6 => woken = self.drain_woken(door, coords, woken),
                7 => return outcome.unwrap().map(|v| DoorCallOutcome::Settled(v, woken)),
                8 => return Err(failure.unwrap()),
                _ => unreachable!(),
            }
        }
    }
    pub fn drain_woken(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        woken: Woken,
    ) -> Woken {
        let mut pending = WakeQueue::default();
        let mut others = vec![];
        for pair in woken {
            pending.push(pair)
        }
        while let Some(pair) = pending.pop() {
            let (id, lease) = pair;
            let key = id.to_be_bytes();
            let saved = self.queued.remove(&key);
            let action = k::nt_door(
                1,
                self.is_destroyed(),
                saved.is_some(),
                door.holds_grant(id, lease),
            )
            .unwrap();
            match action {
                0 => continue,
                1 => others.push(pair),
                _ => {
                    let result = if action == 3 {
                        Err(self.destroyed_error())
                    } else {
                        let (op, args) = saved.unwrap();
                        self.run(std::str::from_utf8(&op).unwrap(), &args)
                    };
                    let result = match door.deliver_reply(coords, id, &reply(&result)) {
                        Ok(more) => {
                            for w in more {
                                pending.push(w)
                            }
                            result
                        }
                        Err(e) => Err(e),
                    };
                    self.resumed.push((id, result));
                }
            }
        }
        others
    }
    pub fn take_resumed(&mut self) -> Vec<(u64, Result<Json, DoorError>)> {
        self.resumed.drain()
    }
    pub fn cancel_queued(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        id: u64,
    ) -> Option<Woken> {
        if k::nt_door(
            2,
            self.is_destroyed(),
            self.queued.remove(&id.to_be_bytes()).is_some(),
            false,
        )
        .unwrap()
            != 5
        {
            return None;
        }
        let w = door.cancel_call(coords, id);
        Some(self.drain_woken(door, coords, w))
    }
    pub fn destroy_through_door(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
    ) -> Woken {
        let mut w = vec![];
        for key in self.queued.keys() {
            self.queued.remove(&key);
            w.extend(door.cancel_call(coords, u64::from_be_bytes(key.try_into().unwrap())));
        }
        self.destroy();
        w.retain(|&(id, l)| k::nt_door(1, true, false, door.holds_grant(id, l)).unwrap() == 1);
        w
    }
    fn run(&mut self, op: &str, args: &BTreeMap<String, Json>) -> Result<Json, DoorError> {
        let arg = |k: &str| {
            args.get(k)
                .and_then(Json::as_str)
                .unwrap_or_default()
                .into()
        };
        let image = bytes(|d| k::nt_real(op.as_bytes(), d).unwrap());
        let mut request = fields(&image).map(|f| std::str::from_utf8(f).unwrap());
        let command = request.next().unwrap();
        if command != "schedule" {
            return Err(DoorError::Custom {
                code: command.into(),
                message: request.next().unwrap().into(),
            });
        }
        self.schedule_reminder(LocalReminder {
            id: arg(request.next().unwrap()),
            title: arg(request.next().unwrap()),
            channel_id: request.next().unwrap().into(),
            body: String::new(),
            trigger: LocalTrigger::Immediate,
            tap_url: None,
            data: Json::Null,
        })
        .map(|_| Json::Null)
        .map_err(|e| DoorError::Custom {
            code: request.next().unwrap().into(),
            message: format!("{e:?}"),
        })
    }
    pub fn destroy(&mut self) {
        if k::nt_transition(3, true, false).unwrap() & 64 != 0 {
            self.scheduled.clear();
            self.routed.drain();
        }
        self.core.destroy()
    }
}
fn reply(r: &Result<Json, DoorError>) -> Result<Json, String> {
    r.clone().map_err(|e| format!("{e:?}"))
}

// The allocation is an opaque loan. K alone publishes and consumes rows.
#[derive(Default)]
struct WakeQueue(Vec<u64>);
impl WakeQueue {
    fn push(&mut self, (request, lease): (u64, LeaseId)) {
        loop {
            match k::nt_wake_queue(&mut self.0, true, request, lease.0).unwrap() {
                1 => return,
                -1 => self
                    .0
                    .resize(self.0.len().checked_mul(2).unwrap().max(8), 0),
                _ => unreachable!("invalid wake queue"),
            }
        }
    }
    fn pop(&mut self) -> Option<(u64, LeaseId)> {
        match k::nt_wake_queue(&mut self.0, false, 0, 0).unwrap() {
            0 | -1 => None,
            1 => Some((self.0[2], LeaseId(self.0[3]))),
            _ => unreachable!("invalid wake queue"),
        }
    }
}
