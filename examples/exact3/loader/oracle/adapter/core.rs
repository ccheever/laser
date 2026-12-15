use super::*;
use crate::{
    cache::{self, Store},
    k::*,
};
use std::{cell::Cell, collections::BTreeMap, rc::Rc};
#[cfg(test)]
pub(crate) const SYNTHETIC_TICKET_BIT: u64 = 1 << 63;
#[derive(Clone, Debug)]
pub struct Exchange {
    id: u64,
    info: CapabilityInfo,
    origin: Rc<()>,
    life: Rc<Cell<Verdict>>,
}
impl Exchange {
    pub fn info(&self) -> CapabilityInfo {
        self.info.clone()
    }
    pub fn failure(&self) -> Option<Reply> {
        (self.life.get() == Verdict::Ended).then(|| Reply::Failed {
            kind: exact_engine_api::FailureKind::Refused,
            message: "loader closed: start a new loader before issuing work".into(),
        })
    }
    pub(crate) fn identity(&self) -> u64 {
        Rc::as_ptr(&self.life) as u64
    }
    pub(crate) fn same(&self, x: &Self) -> bool {
        Rc::ptr_eq(&self.life, &x.life)
    }
    pub(crate) fn live(&self) -> bool {
        self.life.get() == Verdict::Queued
    }
}
struct Packet {
    token: Exchange,
    url: String,
    reply: Option<Reply>,
    prior: Option<Reply>,
    headers: Vec<(String, String)>,
}
pub(crate) struct State<C> {
    origin: Rc<()>,
    g: Vec<u64>,
    w: Vec<u64>,
    q: Vec<u64>,
    store: Store,
    packets: BTreeMap<u32, Packet>,
    caps: BTreeMap<u64, (Exchange, C)>,
    #[cfg(test)]
    pub(crate) seed: Option<crate::tests::Seed>,
    #[cfg(test)]
    pub(crate) groups: BTreeMap<u64, View>,
    #[cfg(test)]
    pub(crate) wire_index: Option<Box<BTreeMap<u32, u64>>>,
    #[cfg(test)]
    pub(crate) ready: std::collections::VecDeque<u64>,
}
impl<C> State<C> {
    pub fn new(bound: usize) -> Self {
        Self::init(bound, 0, true)
    }
    pub fn with_cache_ceiling(bound: usize, cap: usize) -> Self {
        Self::init(bound, cap, false)
    }
    fn init(bound: usize, cap: usize, default: bool) -> Self {
        let mut g = vec![0; 32];
        let mut store = Store::default();
        store.book = vec![0; 8];
        assert!(loader_init(&mut g, &mut store.book, bound as u64, cap as u64, default).unwrap());
        Self {
            origin: Rc::new(()),
            g,
            w: vec![0; 3],
            q: vec![0; 4],
            store,
            packets: BTreeMap::new(),
            caps: BTreeMap::new(),
            #[cfg(test)]
            seed: None,
            #[cfg(test)]
            groups: BTreeMap::new(),
            #[cfg(test)]
            wire_index: None,
            #[cfg(test)]
            ready: Default::default(),
        }
    }
    fn mutation(&self) -> u32 {
        #[cfg(test)]
        {
            self.seed.map_or(0, |s| s as u32 + 1)
        }
        #[cfg(not(test))]
        {
            0
        }
    }
    fn token(&self, id: u64, info: CapabilityInfo) -> Exchange {
        Exchange {
            id,
            info,
            origin: self.origin.clone(),
            life: Rc::new(Cell::new(Verdict::Queued)),
        }
    }
    pub fn complete(&mut self, x: &Exchange, mut reply: Reply, now: Time) -> Verdict {
        let seed = self.mutation();
        let mut result = [0; 2];
        let mut merged = false;
        loop {
            let (status, size) = match &reply {
                Reply::Response { status, body, .. } => (*status as u32, body.len()),
                _ => (u32::MAX, 0),
            };
            let op = loader_complete(
                &mut self.g,
                &mut self.q,
                &mut self.store.book,
                x.id,
                Rc::ptr_eq(&self.origin, &x.origin),
                x.life.get() as u32,
                status,
                size as u64,
                now,
                merged,
                seed,
                &mut result,
            )
            .unwrap();
            let p = result[0] as u32;
            match op {
                22 => {
                    let prior = self.packets.get_mut(&p).unwrap().prior.take().unwrap();
                    let Reply::Response { headers, .. } = &reply else {
                        unreachable!()
                    };
                    reply = cache::merge(prior, headers, seed);
                    merged = true;
                }
                23 => self.q.resize(2 * self.q.len(), 0),
                1 if p != 0 => {
                    let packet = self.packets.get_mut(&p).unwrap();
                    if result[1] != 0 {
                        if let Reply::Response { headers, .. } = reply {
                            packet.headers = headers;
                        }
                        reply=Reply::Failed{kind:exact_engine_api::FailureKind::Refused,message:format!("body-ceiling: {} bytes exceeds bound {}; raise Loader::new(body_ceiling)",size,self.g[0])};
                    }
                    packet.reply = Some(reply);
                    #[cfg(test)]
                    self.observe();
                    return Verdict::Queued;
                }
                v => return Verdict::ALL[v as usize],
            }
        }
    }
    fn remember(&mut self, p: u32, delivered: bool) {
        let seed = self.mutation();
        let i = p as usize;
        let action = loader_remember(&mut self.g, p, seed, delivered).unwrap();
        let packet = &self.packets[&p];
        match action {
            1 => {
                let headers = match &packet.reply {
                    Some(Reply::Response { headers, .. }) => headers,
                    _ => &packet.headers,
                };
                self.store.invalidate(&packet.url, headers);
            }
            2 => self.store.store(
                self.g[i + 1] as u32,
                self.g[i],
                self.g[i + 5],
                self.g[i + 2] & 2 != 0,
                packet.reply.as_ref().unwrap(),
                seed,
            ),
            _ => {}
        }
    }
    fn retire(&mut self, p: u32) -> Packet {
        let key = self.g[p as usize + 1] as u32;
        loader_retire(&mut self.g, &mut self.store.book, p).unwrap();
        self.store.release_key(&self.g, key);
        self.packets.remove(&p).unwrap()
    }
    pub fn close(&mut self) {
        let end =
            loader_close(&mut self.g, &mut self.q, &mut self.w, &mut self.store.book).unwrap();
        for (_, packet) in std::mem::take(&mut self.packets) {
            packet.token.life.set(Verdict::ALL[end as usize]);
        }
        for (_, (x, _)) in std::mem::take(&mut self.caps) {
            x.life.set(Verdict::ALL[end as usize]);
        }
        self.store = Store::default();
        #[cfg(test)]
        self.observe();
    }
}
impl<C: Clone + std::fmt::Debug> State<C> {
    fn ask<T: Transport>(
        &mut self,
        transport: &mut T,
        mut info: CapabilityInfo,
        cap: C,
        mut req: Request,
        now: u64,
        cancelled: &[u64],
    ) {
        let seed = self.mutation();
        let (key, flags) = self.store.key(&req, seed);
        let mut result = [0; 6];
        let op = loop {
            let op = loader_ask(
                &mut self.g,
                &mut self.w,
                &mut self.q,
                &mut self.store.book,
                key,
                flags,
                info.ticket,
                now,
                req.forced,
                cancelled,
                seed,
                &mut result,
            )
            .unwrap();
            if op != 6 {
                break op;
            }
            self.g
                .resize(self.g.len().max(8 + 12 * (self.packets.len() + 2)), 0);
            self.w
                .resize(self.w.len().max(3 * (self.caps.len() + 1)), 0);
            self.q.resize(self.q.len().max(3 + self.q[0] as usize), 0);
        };
        if op == 0 {
            self.store.release_key(&self.g, key);
            return;
        }
        let mut p = result[0] as u32;
        let mut x = self.token(result[1], info.clone());
        self.caps.insert(result[1], (x.clone(), cap));
        if op == 2 {
            return;
        }
        if op == 3 || op == 5 {
            self.packets.insert(
                p,
                Packet {
                    token: x,
                    url: req.url.clone(),
                    reply: Some(self.store.borrow(key)),
                    prior: None,
                    headers: vec![],
                },
            );
            if op == 3 {
                return;
            }
            p = result[3] as u32;
            info.ticket = result[5];
            x = self.token(result[4], info);
        }
        let prior = (op == 4 || op == 5).then(|| self.store.conditional(key, &mut req));
        self.packets.insert(
            p,
            Packet {
                token: x.clone(),
                url: req.url.clone(),
                reply: None,
                prior,
                headers: vec![],
            },
        );
        transport.start(x, &req);
    }
    fn cancel<T: Transport>(&mut self, t: &mut T, ticket: u64) {
        let seed = self.mutation();
        let mut r = [0; 2];
        loop {
            let op = loader_cancel(&mut self.g, &mut self.w, ticket, seed, &mut r).unwrap();
            if op == 0 {
                break;
            }
            let p = r[0] as u32;
            if op == 4 {
                t.abort(&self.packets[&p].token);
                break;
            }
            self.caps
                .remove(&r[1])
                .unwrap()
                .0
                .life
                .set(Verdict::Cancelled);
            if op == 1 {
                continue;
            }
            self.remember(p, false);
            let x = self.retire(p).token;
            x.life.set(Verdict::Cancelled);
            if op == 3 {
                t.abort(&x);
            }
        }
    }
    fn deliver<E: Engine<Capability = C>>(
        &mut self,
        engine: &mut E,
        p: u32,
    ) -> (Exchange, Verdict) {
        self.remember(p, false);
        let x = self.packets[&p].token.clone();
        x.life.set(Verdict::Consumed);
        let mut prior = 22;
        let mut r = [0];
        loop {
            let op = loader_waiter(&mut self.g, &mut self.w, p, &mut r).unwrap();
            if op == 0 {
                break;
            }
            let (waiter, cap) = self.caps.remove(&r[0]).unwrap();
            waiter.life.set(Verdict::Consumed);
            let seeded = self.mutation() == 10;
            let reply = &mut self.packets.get_mut(&p).unwrap().reply;
            let payload = if op == 1 || seeded {
                reply.as_ref().unwrap().clone()
            } else {
                reply.take().unwrap()
            };
            let v = engine.deliver(&cap, payload);
            if cfg!(debug_assertions) && !loader_announced(v as u32, self.mutation()).unwrap() {
                while loader_waiter(&mut self.g, &mut self.w, p, &mut r).unwrap() != 0 {
                    self.caps.remove(&r[0]);
                }
                self.retire(p);
                debug_assert_ne!(
                    v,
                    Verdict::Suspended,
                    "receiver failed to announce suspension"
                );
            }
            if self.mutation() == 10 && model_delivered(v as u32).unwrap() {
                self.remember(p, true)
            }
            prior = loader_primary(prior, v as u32).unwrap();
        }
        self.retire(p);
        (
            x,
            if prior == 22 {
                Verdict::Accepted
            } else {
                Verdict::ALL[prior as usize]
            },
        )
    }
    pub fn pump<E: Engine<Capability = C>, T: Transport>(
        &mut self,
        e: &mut E,
        t: &mut T,
        now: Time,
    ) -> Vec<(Exchange, Verdict)> {
        self.pump_ready(e, t, now, &mut 0)
    }
    pub fn pump_ready<E: Engine<Capability = C>, T: Transport>(
        &mut self,
        e: &mut E,
        t: &mut T,
        now: Time,
        already: &mut usize,
    ) -> Vec<(Exchange, Verdict)> {
        let mut outputs = vec![];
        if self.g[3] != 0 {
            return outputs;
        }
        let seed = self.mutation();
        loader_begin(
            &mut self.q,
            *already as u64,
            *already != 0 && e.completions_held(),
        )
        .unwrap();
        let mut r = [0];
        loop {
            let cancelled = e.take_cancelled();
            for &ticket in &cancelled {
                self.cancel(t, ticket);
            }
            let held = self.q[0] != self.q[1] && e.completions_held();
            let mut progress = false;
            loop {
                let op = loader_ready(&self.g, &mut self.q, held, seed, &mut r).unwrap();
                let p = r[0] as u32;
                match op {
                    0 => break,
                    1 if held => continue,
                    2 => {
                        self.remember(p, false);
                        outputs.push((self.packets[&p].token.clone(), Verdict::Suspended));
                        continue;
                    }
                    3 => outputs.push(self.deliver(e, p)),
                    4 => {}
                    _ => {}
                }
                progress = true;
                break;
            }
            if seed == 7 && progress {
                continue;
            }
            let work = e.take_work();
            let more = loader_pump(
                &mut self.q,
                !cancelled.is_empty(),
                !work.is_empty(),
                progress,
                *already as u64,
                &mut r,
            )
            .unwrap();
            if !more {
                *already = r[0] as usize;
                break;
            }
            for w in work {
                self.ask(
                    t,
                    E::info(&w.capability),
                    w.capability,
                    Work {
                        capability: (),
                        target: w.target,
                        method: w.method,
                        url: w.url,
                        headers: w.headers,
                        body: w.body,
                        forced: w.forced,
                        cacheable: w.cacheable,
                    },
                    now,
                    &cancelled,
                );
            }
        }
        #[cfg(test)]
        self.observe();
        outputs
    }
}
// White-box tests use Rust-shaped observations and deliberately edit
// two of them. They are never used as scheduling inputs.
#[cfg(test)]
pub(crate) enum GroupPhase {
    InFlight,
    Ready {},
}
#[cfg(test)]
pub(crate) struct View {
    pub background_swr: bool,
    pub phase: GroupPhase,
}
#[cfg(test)]
impl<C> State<C> {
    fn observe(&mut self) {
        self.groups.clear();
        let mut wires = BTreeMap::new();
        for row in self.g[8..].chunks_exact(12).filter(|row| row[0] != 0) {
            let phase = if row[3] == 0 {
                GroupPhase::InFlight
            } else {
                GroupPhase::Ready {}
            };
            self.groups.insert(
                row[0],
                View {
                    background_swr: row[7] != 0,
                    phase,
                },
            );
        }
        for (i, key) in self
            .store
            .book
            .get(8..)
            .unwrap_or_default()
            .chunks_exact(12)
            .enumerate()
        {
            if key[11] != 0 {
                wires.insert((8 + 12 * i) as u32, self.g[key[11] as usize]);
            }
        }
        self.wire_index = Some(Box::new(wires));
        self.ready = self.q[2..2 + self.q[0] as usize].iter().copied().collect();
        if self.seed.is_none() {
            self.assert_invariants();
        }
    }
    pub fn assert_invariants(&self) {
        if let Some(index) = &self.wire_index {
            for id in index.values() {
                let group = self
                    .groups
                    .get(id)
                    .expect("wire_index references missing group");
                assert!(matches!(group.phase, GroupPhase::InFlight));
            }
        }
        for (i, id) in self.ready.iter().enumerate() {
            assert!(
                !self.ready.iter().skip(i + 1).any(|x| x == id),
                "duplicate id {id} in ready queue"
            );
            if let Some(group) = self.groups.get(id) {
                assert!(matches!(group.phase, GroupPhase::Ready {}));
            }
        }
        assert_eq!(self.groups.len(), self.packets.len());
        assert!(loader_valid(&self.g, &self.q, &self.w, &self.store.book).unwrap());
    }
    pub fn cache_stats(&self) -> (usize, usize) {
        (self.store.book[3] as usize, self.store.book[2] as usize)
    }
    pub fn cache_eviction_steps(&self) -> usize {
        self.store.book[6] as usize
    }
    pub fn reset_cache_eviction_steps(&mut self) {
        self.store.book[6] = 0;
    }
}
