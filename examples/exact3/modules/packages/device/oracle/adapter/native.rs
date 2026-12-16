use crate::kernel::*;
use crate::pieces;
include!("storage.rs");

use crate::{
    read_host_device_info, ConnectionKind, DeviceMonitorSession, NetworkSnapshot, StaticDeviceInfo,
    PACKAGE_ID,
};
use exact_module_door::lease::{Admission, HostCoordinatorRegistry, LeaseId};
use exact_module_door::streams::HostClockMode;
use exact_module_door::{CallOrigin, DoorError, ModuleDoor};
use serde_json::{json, Value as Json};
use std::collections::BTreeMap;

pub trait DeviceEdge: Send {
    fn read_info(&self) -> StaticDeviceInfo;
    fn push_network(&mut self, now_ms: u64, snapshot: NetworkSnapshot);

    fn settled_network(&self, now_ms: u64) -> Option<NetworkSnapshot>;
    fn poll_network_change(&mut self, now_ms: u64) -> Option<NetworkSnapshot>;
    fn destroy(&mut self);
    fn is_destroyed(&self) -> bool;
}

pub struct RealDeviceEdge(DeviceMonitorSession);
impl RealDeviceEdge {
    pub fn new(mode: HostClockMode, start: u64) -> Self {
        Self(DeviceMonitorSession::new(mode, start))
    }
}
impl DeviceEdge for RealDeviceEdge {
    fn read_info(&self) -> StaticDeviceInfo {
        read_host_device_info()
    }
    fn push_network(&mut self, t: u64, v: NetworkSnapshot) {
        self.0.push_network(t, v)
    }
    fn settled_network(&self, t: u64) -> Option<NetworkSnapshot> {
        self.0.settled_network(t)
    }
    fn poll_network_change(&mut self, t: u64) -> Option<NetworkSnapshot> {
        self.0.poll_network_clock(t)
    }
    fn destroy(&mut self) {
        self.0.destroy()
    }
    fn is_destroyed(&self) -> bool {
        self.0.is_destroyed()
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum HostReply {
    Done(Json),
    Pending { request_id: u64 },
}
type Reply = Result<Json, DoorError>;
type Wakes = Vec<(u64, LeaseId)>;
pub fn network_state_json(v: &NetworkSnapshot) -> Json {
    let mut dst = [0; 128];
    let n = dev_network_state_json(
        v.connection as u32,
        v.is_internet_reachable.map_or(0, |x| 1 + x as u32),
        v.save_data,
        &mut dst,
    )
    .unwrap();
    serde_json::from_slice(&dst[..n as usize]).unwrap()
}
pub fn device_info_json(v: &StaticDeviceInfo) -> Json {
    if v.os.len().max(v.arch.len()) > pieces::PART {
        let mut dst = [0; 128];
        let n = dev_device_info_json(b"~", b"^", v.logical_cpus as u64, &mut dst).unwrap();
        let bytes = pieces::render(&dst[..n as usize], &[&v.os, &v.arch], Some(base_quote));
        return serde_json::from_slice(&bytes).unwrap();
    }
    let [os, arch] = [v.os.as_bytes(), v.arch.as_bytes()];
    let mut dst = vec![0; 128 + 6 * (os.len() + arch.len())];
    let n = dev_device_info_json(os, arch, v.logical_cpus as u64, &mut dst).unwrap();
    serde_json::from_slice(&dst[..n as usize]).unwrap()
}
pub struct DeviceNativeHost<E: DeviceEdge = RealDeviceEdge> {
    edge: E,
    clock: [u64; 2],
    queued: Vec<u64>,
    waiting: Vec<u64>,
    event_rows: Vec<Box<[DevEvent; 128]>>,
    events: Vec<Json>,
    slots: Vec<u64>,
    replies: Vec<Reply>,
}
impl DeviceNativeHost<RealDeviceEdge> {
    pub fn new_real(mode: HostClockMode, start: u64) -> Self {
        Self::new(RealDeviceEdge::new(mode, start), start)
    }
}
impl<E: DeviceEdge> DeviceNativeHost<E> {
    pub fn new(edge: E, now: u64) -> Self {
        Self {
            edge,
            clock: [now, 0],
            queued: vec![0; 9],
            waiting: vec![0; 9],
            event_rows: vec![],
            events: vec![],
            slots: vec![0; 9],
            replies: vec![],
        }
    }
    pub fn advance_clock(&mut self, t: u64) {
        dev_event(&mut self.clock, 0, t).unwrap();
        if let Some(v) = self.edge.poll_network_change(self.clock[0]) {
            let reading = DevReading {
                connection: v.connection as u32,
                reachable: v.is_internet_reachable.map_or(0, |b| b as u32 + 1),
                save: v.save_data as u32,
                expensive: v.expensive as u32,
                ..Default::default()
            };
            let mut dst = [0; 128];
            loop {
                let page = self.event_rows.len().wrapping_sub(1);
                let rows = self
                    .event_rows
                    .last_mut()
                    .map_or(&mut [][..], |p| &mut p[..]);
                let code =
                    dev_append(&mut self.clock, rows, page as u64, &reading, &mut dst).unwrap();
                if code > u32::MAX as u64 {
                    assert_eq!(code - (1 << 32), self.event_rows.len() as u64);
                    self.event_rows.push(Box::new([DevEvent::default(); 128]));
                    continue;
                }
                self.events
                    .push(serde_json::from_slice(&dst[..code as usize]).unwrap());
                break;
            }
        }
    }
    pub fn observe_network(&mut self, t: u64, v: NetworkSnapshot) {
        dev_event(&mut self.clock, 0, t).unwrap();
        self.edge.push_network(self.clock[0], v)
    }
    pub fn emitted_network_changes(&self) -> &[Json] {
        &self.events[..self.clock[1] as usize]
    }
    pub fn is_destroyed(&self) -> bool {
        self.edge.is_destroyed()
    }
    pub fn awaiting_count(&self) -> usize {
        self.waiting[0] as usize
    }
    pub fn take_reply(&mut self, id: u64) -> Option<Reply> {
        take(&mut self.slots, &mut self.replies, id)
    }
    pub fn get_info(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
    ) -> Result<HostReply, DoorError> {
        self.call(d, c, owner, 1)
    }
    pub fn get_network(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
    ) -> Result<HostReply, DoorError> {
        self.call(d, c, owner, 2)
    }
    fn call(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        action: u64,
    ) -> Result<HostReply, DoorError> {
        let (id, answer) = self.execute(d, c, owner, 0, action)?;
        let Some((r, w)) = answer else {
            return Ok(HostReply::Pending { request_id: id });
        };
        let resumed = self.resume(d, c, w);
        for (request, result) in resumed {
            publish(&mut self.slots, &mut self.replies, request, result);
        }
        r.map(HostReply::Done)
    }
    fn execute(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        mut id: u64,
        action: u64,
    ) -> Result<(u64, Option<(Reply, Wakes)>), DoorError> {
        let mut frame = [0; 3];
        let mut result = None;
        let mut failure = None;
        let mut completion = 0;
        let mut value = None;
        loop {
            let cmd = dev_request(
                &mut frame,
                &mut self.queued,
                &mut self.waiting,
                id,
                action,
                completion,
            )
            .unwrap();
            if cmd == 11 {
                self.queued.resize(pieces::grow(self.queued.len(), 0), 0);
                self.waiting.resize(pieces::grow(self.waiting.len(), 0), 0);
                continue;
            }
            completion = 0;
            match cmd {
                1 => match d.admit_call(
                    c,
                    PACKAGE_ID,
                    &command(action, ""),
                    &BTreeMap::new(),
                    owner,
                    CallOrigin::App,
                    false,
                    true,
                    false,
                    None,
                    None,
                ) {
                    Ok((ctx, a)) => {
                        id = ctx.request_id;
                        completion = matches!(a, Admission::Queued(_)) as u32;
                    }
                    Err(e) => {
                        failure = Some(e);
                        completion = 2;
                    }
                },
                2 => value = Some(device_info_json(&self.edge.read_info())),
                3 => {
                    value = self
                        .edge
                        .settled_network(self.clock[0])
                        .as_ref()
                        .map(network_state_json);
                    completion = value.is_none() as u32;
                }
                4 => result = Some(deliver(d, c, frame[1], value.take().unwrap())),
                5 | 6 => return Ok((frame[1], result)),
                7 => return Err(failure.unwrap()),
                8 => {
                    dev_shift(&mut self.slots, true).unwrap();
                    self.replies.clear();
                }
                9 => self.edge.destroy(),
                10 => {
                    let _ = d.destroy(c);
                }
                _ => unreachable!(),
            }
        }
    }
    pub fn settle_pending(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
    ) -> Vec<(u64, Reply)> {
        let mut answers = vec![];
        let snapshot = self.edge.settled_network(self.clock[0]);
        let mut ids = vec![0; self.waiting.len()];
        if dev_batch(&mut self.waiting, &mut ids, snapshot.is_some()).unwrap() == 1 {
            let v = snapshot.unwrap();
            while ids[0] > 0 {
                let id = dev_shift(&mut ids, false).unwrap();
                let (r, w) = deliver(d, c, id, network_state_json(&v));
                answers.push((id, r));
                answers.extend(self.resume(d, c, w));
            }
        }
        answers
    }
    pub fn resume(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        w: Wakes,
    ) -> Vec<(u64, Reply)> {
        let mut answers = vec![];
        let mut ready = Grants(vec![0; 10]);
        ready.extend(w);
        while let Some((id, _)) = ready.next() {
            if let Some((r, w)) = self.execute(d, c, 0, id, 3).unwrap().1 {
                answers.push((id, r));
                ready.extend(w)
            }
        }
        answers
    }
    pub fn destroy(&mut self, d: &mut ModuleDoor, c: &mut HostCoordinatorRegistry) {
        self.execute(d, c, 0, 0, 4).unwrap();
    }
    pub fn run_canonical_scenario(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
    ) -> Result<(Json, Json), DoorError> {
        let mut data = [0; 2];
        let mut replies = [None, None];
        for step in 0.. {
            match dev_script(step, &mut data).unwrap() {
                1 => replies[0] = Some(self.get_info(d, c, data[0])?),
                2 => self.observe_network(data[0], crate::unpack(data[1])),
                3 => self.advance_clock(data[0]),
                4 => replies[1] = Some(self.get_network(d, c, data[0])?),
                5 => {
                    self.destroy(d, c);
                    break;
                }
                _ => unreachable!(),
            }
        }
        let [a, b] = replies.map(Option::unwrap);
        let (pair, fields, conn) = pair_input(&a, &b);
        let mut message = String::new();
        for (j, s) in fields.into_iter().enumerate() {
            message.push_str(&pieces::render_parts(s, |part, first, last, dst| {
                dev_finish(&pair, j == 1, first, last, part, conn, dst).unwrap()
            }));
        }
        if !message.is_empty() {
            return Err(DoorError::Custom {
                code: command(3, ""),
                message,
            });
        }
        let (HostReply::Done(x), HostReply::Done(y)) = (a, b) else {
            unreachable!()
        };
        Ok((x, y))
    }
}
fn deliver(
    d: &mut ModuleDoor,
    c: &mut HostCoordinatorRegistry,
    id: u64,
    v: Json,
) -> (Reply, Wakes) {
    let (r, w) = d.deliver_reply_waking(c, id, &Ok(v.clone()));
    (r.map(|()| v), w)
}

// Rust lends the incoming grants. K owns the order and removal of each grant.
struct Grants(Vec<u64>);
impl Grants {
    fn extend(&mut self, w: Vec<(u64, LeaseId)>) {
        for (id, lease) in w {
            while dev_wakes(&mut self.0, true, id, lease.0).unwrap() == 1 {
                self.0.resize(pieces::grow(self.0.len(), 4), 0)
            }
        }
    }
    fn next(&mut self) -> Option<(u64, LeaseId)> {
        let i = dev_wakes(&mut self.0, false, 0, 0).unwrap() as usize;
        (i != 0).then(|| (self.0[i], LeaseId(self.0[i + 1])))
    }
}

fn command(op: u64, s: &str) -> String {
    if s.len() > pieces::PART {
        let mut dst = [0; 128];
        let n = dev_command(op, b"~", &mut dst).unwrap();
        return String::from_utf8(pieces::render(&dst[..n as usize], &[s], None)).unwrap();
    }
    let mut dst = vec![0; 64 + s.len()];
    let n = dev_command(op, s.as_bytes(), &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
