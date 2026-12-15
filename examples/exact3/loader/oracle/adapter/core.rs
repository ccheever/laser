use super::*;
use crate::{
    cache::{self, Store},
    k::*,
};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};
#[cfg(test)]
pub(crate) const SYNTHETIC_TICKET_BIT: u64 = 1 << 63;
#[derive(Clone, Debug)]
pub struct Exchange {
    info: CapabilityInfo,
    _origin: Rc<()>,
    life: Rc<RefCell<[u64; 4]>>,
}
fn failure(closed: bool, size: u64, bound: u64) -> Reply {
    let mut dst = vec![0; 128];
    let len = loader_failure(closed, size, bound, &mut dst).unwrap();
    dst.truncate(len as usize);
    Reply::Failed {
        kind: exact_engine_api::FailureKind::Refused,
        message: String::from_utf8(dst).unwrap(),
    }
}
impl Exchange {
    fn transition(&self, event: u32) {
        assert!(loader_token(&mut *self.life.borrow_mut(), event, 0, 0, 0).unwrap());
    }
    pub fn info(&self) -> CapabilityInfo {
        let mut info = self.info.clone();
        info.ticket = self.life.borrow()[1];
        info
    }
    pub fn failure(&self) -> Option<Reply> {
        (loader_life(u32::try_from(self.life.borrow()[3]).expect("K index out of range")).unwrap()
            == 2)
            .then(|| failure(true, 0, 0))
    }
    pub(crate) fn identity(&self) -> u64 {
        Rc::as_ptr(&self.life) as u64
    }
    #[cfg(test)]
    pub(crate) fn same(&self, x: &Self) -> bool {
        Rc::ptr_eq(&self.life, &x.life)
    }
    pub(crate) fn live(&self) -> bool {
        loader_life(u32::try_from(self.life.borrow()[3]).expect("K index out of range")).unwrap()
            == 1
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
        let mut cell = [0; 4];
        assert!(loader_token(
            &mut cell,
            0,
            id,
            info.ticket,
            Rc::as_ptr(&self.origin) as u64
        )
        .unwrap());
        Exchange {
            info,
            _origin: self.origin.clone(),
            life: Rc::new(RefCell::new(cell)),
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
                x.life.borrow()[0],
                loader_session(&*x.life.borrow(), Rc::as_ptr(&self.origin) as u64).unwrap(),
                u32::try_from(x.life.borrow()[3]).expect("K index out of range"),
                status,
                size as u64,
                now,
                merged,
                seed,
                &mut result,
            )
            .unwrap();
            let p = u32::try_from(result[0]).expect("K index out of range");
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
                        reply = failure(false, size as u64, self.g[0]);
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
                u32::try_from(self.g[i + 1]).expect("K index out of range"),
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
        let key = u32::try_from(self.g[p as usize + 1]).expect("K index out of range");
        loader_retire(&mut self.g, &mut self.store.book, p).unwrap();
        self.store.release_key(&self.g, key);
        self.packets.remove(&p).unwrap()
    }
    pub fn close(&mut self) {
        let end =
            loader_close(&mut self.g, &mut self.q, &mut self.w, &mut self.store.book).unwrap();
        for (_, packet) in std::mem::take(&mut self.packets) {
            packet.token.transition(end);
        }
        for (_, (x, _)) in std::mem::take(&mut self.caps) {
            x.transition(end);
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
        let mut p = u32::try_from(result[0]).expect("K index out of range");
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
            p = u32::try_from(result[3]).expect("K index out of range");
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
            let p = u32::try_from(r[0]).expect("K index out of range");
            if op == 4 {
                t.abort(&self.packets[&p].token);
                break;
            }
            self.caps.remove(&r[1]).unwrap().0.transition(1);
            if op == 1 {
                continue;
            }
            self.remember(p, false);
            let x = self.retire(p).token;
            x.transition(1);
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
        x.transition(2);
        let mut prior = 22;
        let mut r = [0];
        loop {
            let op = loader_waiter(&mut self.g, &mut self.w, p, &mut r).unwrap();
            if op == 0 {
                break;
            }
            let (waiter, cap) = self.caps.remove(&r[0]).unwrap();
            waiter.transition(2);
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
        (x, Verdict::ALL[loader_final(prior).unwrap() as usize])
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
        let seed = self.mutation();
        let mut drive = [0, *already as u64, 0, 0, 0];
        let mut cancelled = vec![];
        let mut work = vec![];
        let mut event = false;
        loop {
            let command = loader_dispatch(&self.g, &mut self.q, seed, event, &mut drive).unwrap();
            let slot = u32::try_from(drive[4]).expect("K index out of range");
            match command {
                0 => {
                    *already = drive[1] as usize;
                    break;
                }
                1 | 3 => event = e.completions_held(),
                2 => {
                    cancelled = e.take_cancelled();
                    for &ticket in &cancelled {
                        self.cancel(t, ticket);
                    }
                    event = !cancelled.is_empty();
                }
                4 => {
                    self.remember(slot, false);
                    outputs.push((self.packets[&slot].token.clone(), Verdict::Suspended));
                }
                5 => outputs.push(self.deliver(e, slot)),
                6 => {
                    work = e.take_work();
                    event = !work.is_empty();
                }
                7 => {
                    for w in work.drain(..) {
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
                _ => unreachable!(),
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
    words: [u64; 9],
}
#[cfg(test)]
impl<C> State<C> {
    fn observe(&mut self) {
        self.groups.clear();
        let mut wires = BTreeMap::new();
        for (i, row) in self.g[8..]
            .chunks_exact(12)
            .enumerate()
            .filter(|(_, row)| row[0] != 0)
        {
            let at = 8 + 12 * i;
            let live = self
                .w
                .chunks_exact(3)
                .filter(|w| w[0] == at as u64)
                .all(|w| self.caps.get(&w[1]).is_some_and(|(x, _)| x.live()));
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
                    words: [
                        row[0],
                        row[1],
                        row[3],
                        row[8],
                        row[4],
                        row[7],
                        row[10],
                        u64::from(live),
                        row[0],
                    ],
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
                wires.insert(
                    u32::try_from(8 + 12 * i).expect("K index out of range"),
                    self.g[key[11] as usize],
                );
            }
        }
        self.wire_index = Some(Box::new(wires));
        self.ready = self.q[2..2 + self.q[0] as usize].iter().copied().collect();
        if self.seed.is_none() {
            self.assert_invariants();
        }
    }
    pub fn assert_invariants(&self) {
        let index = self
            .wire_index
            .iter()
            .flat_map(|m| m.iter())
            .flat_map(|(k, id)| [u64::from(*k), *id])
            .collect::<Vec<_>>();
        let groups = self
            .groups
            .iter()
            .flat_map(|(id, v)| {
                let mut row = v.words;
                row[0] = *id;
                row[2] = u64::from(matches!(v.phase, GroupPhase::Ready {}));
                row[5] = u64::from(v.background_swr);
                row
            })
            .collect::<Vec<_>>();
        let ready = self.ready.iter().copied().collect::<Vec<_>>();
        let mut reason = [0];
        let tag = loader_view(&index, &groups, &ready, &mut reason).unwrap();
        let id = reason[0];
        match tag {
            0 => {}
            1 => panic!("wire_index references missing group"),
            2 => panic!("wire_index key disagrees with group key"),
            3 => panic!("wire_index references non-InFlight group"),
            4 => panic!("from_cache group must never occupy wire_index"),
            5 => panic!("duplicate id {id} in ready queue"),
            6 => panic!("ready queue references non-Ready group {id}"),
            7 => panic!("group wire_id disagrees with map key"),
            8 => panic!("from_cache group must be Ready and remembered"),
            9 => panic!("InFlight non-SWR group must have at least one waiter"),
            10 => panic!("InFlight group contains non-live waiter exchange"),
            _ => panic!("invalid observation shape"),
        }
        if !self.store.book.is_empty() {
            match loader_cache_check(&self.store.book).unwrap() {
                0 => {}
                1 => panic!("cache entries and recency index diverged"),
                2 => panic!("recency index missing or mismatched for cached entry"),
                _ => panic!("cache used_bytes diverged"),
            }
        }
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
