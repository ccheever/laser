// Temporary typed rows for crossing the ABI. K owns parsing, formatting,
// validation, session storage and mutation. This module holds no session.
use crate::*;
use std::ops::{Deref, DerefMut};
#[derive(Clone)]
pub(crate) struct Rows(Vec<u64>);
impl Deref for Rows {
    type Target = Vec<u64>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for Rows {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl Rows {
    pub fn session() -> Self {
        Self(vec![0; 1024])
    }
    pub fn current(&self) -> Record {
        self.get_records(52).pop().unwrap()
    }
    fn strings(&mut self, values: &[&str]) {
        self.list(46, values, 1, |s, j, v| {
            let a = s.len();
            s.extend(v.as_bytes().iter().map(|&x| x as u64));
            s[j] = a as u64 | ((s.len() as u64) << 32);
        })
    }
    pub fn slots_json(values: &[&str]) -> String {
        let mut m = Self::new();
        m.strings(values);
        m.encode(17)
    }
    pub fn instance_json(v: &InstanceKey) -> String {
        let mut m = Self::new();
        m[44] = v.parent_instance;
        m[45] = v.use_or_slot_site as u64;
        m[47] = v.mount_incarnation;
        m.strings(
            &v.keyed_row_path
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
        );
        m.encode(16)
    }
    pub fn instance_from_json(data: &str) -> InstanceKey {
        let m = Self::parse(data, 16).unwrap();
        let p = m[44] as usize;
        let path = m.read(p + 2, |s, j| {
            let span = s[j];
            String::from_utf8(
                s[span as u32 as usize..(span >> 32) as usize]
                    .iter()
                    .map(|&x| x as u8)
                    .collect(),
            )
            .unwrap()
        });
        InstanceKey::new(m[p], m[p + 1] as u32, path, m[p + 3])
    }

    pub fn new() -> Self {
        Self(vec![0; 64])
    }
    fn alloc(&mut self, n: usize) -> usize {
        let p = self.len();
        self.resize(p + n, 0);
        p
    }
    fn list<T>(
        &mut self,
        mut link: usize,
        items: &[T],
        size: usize,
        put: impl Fn(&mut Self, usize, &T),
    ) {
        for item in items {
            let p = self.alloc(size + 1);
            self[link] = p as u64;
            put(self, p + 1, item);
            link = p;
        }
    }
    pub fn read<T>(&self, link: usize, get: impl Fn(&Self, usize) -> T) -> Vec<T> {
        let mut out = Vec::new();
        let mut p = self[link] as usize;
        while p != 0 {
            out.push(get(self, p + 1));
            p = self[p] as usize
        }
        out
    }
    fn put(&mut self, p: usize, values: &[u64]) {
        self[p..p + values.len()].copy_from_slice(values)
    }
    pub fn encode(&mut self, mode: u32) -> String {
        let top = self.len();
        self[0] = top as u64;
        let mut n = top * 8 + 128;
        loop {
            self.resize(n, 0);
            let mut dst = vec![0; if mode < 22 { n } else { 0 }];
            let r = model_k::model_encode(self, &mut dst, mode).unwrap();
            if r >> 32 == 1 {
                self[0] = top as u64;
                self[1] = 0;
                assert!(n < 8_388_608, "wire loan limit");
                n *= 2;
                continue;
            }
            dst.truncate(r as u32 as usize);
            return String::from_utf8(dst).unwrap();
        }
    }
    fn parse(data: &str, mode: u32) -> Result<Self, String> {
        let mut n = 1024 + data.len() * 4;
        loop {
            let mut rows = Self(vec![0; n]);
            let mut dst = vec![0; n];
            let r = model_k::model_run(&mut rows, data.as_bytes(), &mut dst, mode, 0, 0).unwrap();
            if r >> 32 == 1 {
                assert!(n < 8_388_608, "wire loan limit");
                n *= 2;
                continue;
            }
            if r >> 32 != 0 {
                dst.truncate(r as u32 as usize);
                return Err(String::from_utf8(dst).unwrap());
            }
            return Ok(rows);
        }
    }
    pub fn state(&mut self, p: usize, state: &State) {
        self.list(p, &state.iter().collect::<Vec<_>>(), 2, |s, j, (k, v)| {
            s.put(j, &[**k as u64, **v as u64])
        })
    }
    pub fn get_state(&self, p: usize) -> State {
        self.read(p, |s, j| (s[j] as u16, s[j + 1] as i64))
            .into_iter()
            .collect()
    }
    fn answer(&mut self, p: usize, a: Answer) {
        let pair = match a {
            Answer::Failed(v) => [1, v as u64],
            Answer::Value(v) => [0, v as u64],
        };
        self.put(p, &pair)
    }
    fn get_answer(&self, p: usize) -> Answer {
        if self[p] == 0 {
            Answer::Value(self[p + 1] as i64)
        } else {
            Answer::Failed(self[p + 1] as u16)
        }
    }
    fn completion(&mut self, p: usize, c: &Completion) {
        self[p] = c.sequence;
        self.answer(p + 1, c.answer)
    }
    fn get_completion(&self, p: usize) -> Completion {
        Completion {
            sequence: self[p],
            answer: self.get_answer(p + 1),
        }
    }
    fn source(&mut self, p: usize, s: Source) {
        self.put(p, &[s.file as u64, s.start as u64, s.end as u64])
    }
    fn get_source(&self, p: usize) -> Source {
        Source {
            file: self[p] as u32,
            start: self[p + 1] as u32,
            end: self[p + 2] as u32,
        }
    }
    pub fn kind_tag(kind: Kind) -> u64 {
        match kind {
            Kind::OneShot => 0,
            Kind::Subscription => 1,
            Kind::Durable(Recovery::Idempotent) => 2,
            Kind::Durable(Recovery::Unknown) => 3,
        }
    }
    pub fn intent(&mut self, p: usize, i: &Intent) {
        let q = self.alloc(8);
        self[p] = q as u64;
        let kind = Self::kind_tag(i.kind);
        let (order, k) = match i.ordering {
            Ordering::Independent => (0, 0),
            Ordering::Read(x) => (1, x),
            Ordering::Send(x) => (2, x),
        };
        self.put(q, &[i.owner, kind, i.handler as u64, order, k as u64]);
        self.source(q + 5, i.source)
    }
    fn get_intent(&self, p: usize) -> Intent {
        let j = self[p] as usize;
        let kind = [
            Kind::OneShot,
            Kind::Subscription,
            Kind::Durable(Recovery::Idempotent),
            Kind::Durable(Recovery::Unknown),
        ][self[j + 1] as usize];
        let k = self[j + 4] as u16;
        let ordering =
            [Ordering::Independent, Ordering::Read(k), Ordering::Send(k)][self[j + 3] as usize];
        Intent {
            owner: self[j],
            kind,
            handler: self[j + 2] as u16,
            ordering,
            source: self.get_source(j + 5),
        }
    }
    fn proposal(&mut self, p: usize, a: &Proposal) {
        self.list(p, &a.writes, 5, |s, j, w| {
            s.put(j, &[w.key as u64, w.value as u64]);
            s.source(j + 2, w.source)
        });
        self.list(p + 1, &a.effects, 1, Self::intent)
    }
    pub fn get_proposal(&self, p: usize) -> Proposal {
        Proposal {
            writes: self.read(p, |s, j| Write {
                key: s[j] as u16,
                value: s[j + 1] as i64,
                source: s.get_source(j + 2),
            }),
            effects: self.read(p + 1, Self::get_intent),
        }
    }
    fn numbers(&mut self, p: usize, v: &[u64]) {
        self.list(p, v, 1, |s, j, v| s[j] = *v)
    }
    fn requests(&mut self, p: usize, r: &[RequestRecord]) {
        self.list(p, r, 10, |s, j, r| {
            s.put(j, &[r.operation, r.issued_turn]);
            s.source(j + 2, r.source);
            s.numbers(j + 5, &r.tickets);
            s.list(j + 6, &r.accepted, 3, Self::completion);
            s[j + 7] = match r.outcome {
                Outcome::Pending => 0,
                Outcome::Unknown => 1,
                Outcome::Landed(a) => {
                    s.answer(j + 8, a);
                    2
                }
                Outcome::Refused(v) => {
                    s[j + 8] = v as u64;
                    3
                }
            };
        })
    }
    fn get_requests(&self, p: usize) -> Vec<RequestRecord> {
        self.read(p, |s, j| RequestRecord {
            operation: s[j],
            issued_turn: s[j + 1],
            source: s.get_source(j + 2),
            tickets: s.read(j + 5, |s, k| s[k]),
            accepted: s.read(j + 6, Self::get_completion),
            outcome: match s[j + 7] {
                0 => Outcome::Pending,
                1 => Outcome::Unknown,
                2 => Outcome::Landed(s.get_answer(j + 8)),
                _ => Outcome::Refused(Verdict::ALL[s[j + 8] as usize]),
            },
        })
    }
    pub fn caps(&mut self, p: usize, v: &[CapabilityView]) {
        self.list(p, v, 8, |s, j, c| {
            let id = &c.work.identity;
            let (status, next) = match c.status {
                Status::Pending { next } => (0, next),
                Status::Consumed => (1, 0),
                Status::Cancelled => (2, 0),
            };
            s.put(
                j,
                &[
                    id.ticket,
                    id.session,
                    id.generation,
                    c.work.operation,
                    status,
                    next,
                    c.transport_pending as u64,
                ],
            );
            s.intent(j + 7, &c.work.intent)
        })
    }
    fn durable(&mut self, p: usize, d: &DurableState) {
        self.put(p, &[d.session, d.next_ticket, d.next_operation]);
        self.state(p + 3, &d.state);
        self.caps(p + 4, &d.capabilities);
        self.requests(p + 5, &d.requests);
        self.list(p + 6, &d.held, 2, |s, j, h| {
            s[j] = h.operation;
            s.intent(j + 1, &h.intent)
        })
    }
    pub fn get_cap(&self, j: usize) -> CapabilityView {
        let intent = self.get_intent(j + 7);
        let identity = CapabilityInfo {
            ticket: self[j],
            session: self[j + 1],
            generation: self[j + 2],
            owner: intent.owner,
            kind: intent.kind,
        };
        CapabilityView {
            work: Work {
                identity,
                intent,
                operation: self[j + 3],
            },
            status: [
                Status::Pending { next: self[j + 5] },
                Status::Consumed,
                Status::Cancelled,
            ][self[j + 4] as usize]
                .clone(),
            transport_pending: self[j + 6] != 0,
        }
    }
    pub fn saved_durable(&self) -> DurableState {
        self.get_durable(self[35] as usize)
    }
    fn get_durable(&self, p: usize) -> DurableState {
        DurableState {
            session: self[p],
            next_ticket: self[p + 1],
            next_operation: self[p + 2],
            state: self.get_state(p + 3),
            capabilities: self.read(p + 4, Self::get_cap),
            requests: self.get_requests(p + 5),
            held: self.read(p + 6, |s, j| HeldWork {
                operation: s[j],
                intent: s.get_intent(j + 1),
            }),
        }
    }
    fn command(&mut self, p: usize, c: &Command) {
        use Command::*;
        self[p] = match c {
            Call {
                call,
                owner,
                action,
            } => {
                self.put(
                    p + 1,
                    &[
                        *owner,
                        match call {
                            crate::Call::Posted => 0,
                            crate::Call::Sync(m) => 1 + *m as u64,
                        },
                        *action as u64,
                    ],
                );
                0
            }
            Drain => 1,
            Deliver { ticket, completion } => {
                self[p + 1] = *ticket;
                self.completion(p + 4, completion);
                2
            }
            ForeignDelivery {
                ticket,
                session,
                completion,
            } => {
                self[p + 1] = *ticket;
                self[p + 3] = *session;
                self.completion(p + 4, completion);
                3
            }
            Delay => 4,
            Drop(t) => {
                self[p + 1] = *t;
                5
            }
            Retire(o) => {
                self[p + 1] = *o;
                6
            }
            Life { owner, life } => {
                self.put(p + 1, &[*owner, *life as u64]);
                7
            }
            Create { parent, kind, key } => {
                self.put(p + 1, &[*parent, *kind as u64, *key]);
                8
            }
            Suspend => 9,
            Resume => 10,
            Reload => 11,
            RefuseNext => 12,
            End => 13,
            Restore => 14,
            RestoreFrom(d) => {
                let q = self.alloc(7);
                self[p + 7] = q as u64;
                self.durable(q, d);
                15
            }
        }
    }
    pub fn commands(&mut self, p: usize, v: &[Command]) {
        self.list(p, v, 8, Self::command)
    }
    fn get_command(&self, p: usize) -> Command {
        let owner = self[p + 1];
        let k = self[p + 2] as usize;
        let v = self[p + 3];
        match self[p] {
            0 => Command::Call {
                call: if k == 0 {
                    Call::Posted
                } else {
                    Call::Sync(SyncCall::ALL[k - 1])
                },
                owner,
                action: v as u16,
            },
            1 => Command::Drain,
            2 => Command::Deliver {
                ticket: owner,
                completion: self.get_completion(p + 4),
            },
            3 => Command::ForeignDelivery {
                ticket: owner,
                session: v,
                completion: self.get_completion(p + 4),
            },
            4 => Command::Delay,
            5 => Command::Drop(owner),
            6 => Command::Retire(owner),
            7 => Command::Life {
                owner,
                life: [
                    Life::Active,
                    Life::HiddenKept,
                    Life::HiddenPaused,
                    Life::Inactive,
                    Life::Retired,
                ][k],
            },
            8 => Command::Create {
                parent: owner,
                kind: [
                    OwnerKind::Session,
                    OwnerKind::Visit,
                    OwnerKind::Component,
                    OwnerKind::Argument,
                ][k],
                key: v,
            },
            9 => Command::Suspend,
            10 => Command::Resume,
            11 => Command::Reload,
            12 => Command::RefuseNext,
            13 => Command::End,
            14 => Command::Restore,
            _ => Command::RestoreFrom(Box::new(self.get_durable(self[p + 7] as usize))),
        }
    }
    fn records(&mut self, p: usize, v: &[Record], parent: usize) {
        self.list(p, v, 12, |s, j, r| {
            s.commands(j, std::slice::from_ref(&r.input));
            s.state(j + 1, &r.reads);
            s.proposal(j + 2, &r.proposal);
            s[j + 4] = r.verdict as u64;
            s.numbers(j + 5, &r.released);
            s.records(j + 6, &r.waited, j - 1);
            s.numbers(j + 7, &r.cancelled);
            s[j + 9] = parent as u64;
            s[j + 11] = r.index
        })
    }
    fn get_records(&self, p: usize) -> Vec<Record> {
        self.read(p, |s, j| Record {
            index: s[j + 11],
            input: s.get_command(s[j] as usize + 1),
            reads: s.get_state(j + 1),
            proposal: s.get_proposal(j + 2),
            verdict: Verdict::ALL[s[j + 4] as usize],
            released: s.read(j + 5, |s, k| s[k]),
            waited: s.get_records(j + 6),
            cancelled: s.read(j + 7, |s, k| s[k]),
        })
    }
}
impl Command {
    pub fn from_text(t: &str) -> Result<Self, String> {
        let m = Rows::parse(t, 5)?;
        Ok(m.get_command(m[37] as usize + 1))
    }
    pub fn to_text(&self) -> String {
        let mut m = Rows::new();
        m.commands(37, std::slice::from_ref(self));
        m.encode(5)
    }
}
impl Schedule {
    pub fn from_text(t: &str) -> Result<Self, String> {
        let m = Rows::parse(t, 1)?;
        Ok(Self {
            scenario: m[39] as u16,
            seed: m[38],
            commands: m.read(37, Rows::get_command),
        })
    }
    pub fn to_text(&self) -> String {
        let mut m = Rows::new();
        m[39] = self.scenario as u64;
        m[38] = self.seed;
        m.commands(37, &self.commands);
        m.encode(1)
    }
}
impl DurableState {
    pub fn from_text(t: &str) -> Result<Self, String> {
        let m = Rows::parse(t, 4)?;
        Ok(m.get_durable(m[44] as usize))
    }
    pub fn to_text(&self) -> String {
        let mut m = Rows::new();
        m.durable(44, self);
        m.encode(4)
    }
}
pub fn trace_text(v: &[Record]) -> String {
    let mut m = Rows::new();
    m.records(34, v, 0);
    m.encode(2)
}
pub fn request_text(v: &[RequestRecord]) -> String {
    let mut m = Rows::new();
    m.requests(27, v);
    m.encode(3)
}
pub fn parse_trace(t: &str) -> Result<Vec<Record>, String> {
    Ok(Rows::parse(t, 2)?.get_records(34))
}
pub fn parse_requests(t: &str) -> Result<Vec<RequestRecord>, String> {
    Ok(Rows::parse(t, 3)?.get_requests(27))
}
