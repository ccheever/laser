// Typed decoders from model/oracle/adapter/wire.rs and model/oracle/subject.rs.
// Temporary typed rows for crossing the ABI. K owns parsing, formatting,
// validation, session storage and mutation. This module holds no session.
use exact_model::*;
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
    pub fn current(&self, input: &Command) -> Record {
        self.get_records(52, input).pop().unwrap()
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
    pub fn get_state(&self, p: usize) -> State {
        self.read(p, |s, j| (s[j] as u16, s[j + 1] as i64))
            .into_iter()
            .collect()
    }
    fn get_answer(&self, p: usize) -> Answer {
        if self[p] == 0 {
            Answer::Value(self[p + 1] as i64)
        } else {
            Answer::Failed(self[p + 1] as u16)
        }
    }
    fn get_completion(&self, p: usize) -> Completion {
        Completion {
            sequence: self[p],
            answer: self.get_answer(p + 1),
        }
    }
    fn get_source(&self, p: usize) -> Source {
        Source {
            file: self[p] as u32,
            start: self[p + 1] as u32,
            end: self[p + 2] as u32,
        }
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
    fn get_command(&self, p: usize, input: &Command) -> Command {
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
            // This is the opaque image supplied by the caller. Only the
            // current command can restore. Waited turn inputs are presses.
            15 if matches!(input, Command::RestoreFrom(_)) => input.clone(),
            15 => {
                let text: Vec<u8> = self[owner as usize..][..k]
                    .iter()
                    .map(|&v| v as u8)
                    .collect();
                Command::RestoreFrom(Box::new(
                    DurableState::from_text(std::str::from_utf8(&text).unwrap()).unwrap(),
                ))
            }
            _ => unreachable!("invalid command tag"),
        }
    }
    fn get_records(&self, p: usize, input: &Command) -> Vec<Record> {
        self.read(p, |s, j| Record {
            index: s[j + 11],
            input: s.get_command(s[j] as usize + 1, input),
            reads: s.get_state(j + 1),
            proposal: s.get_proposal(j + 2),
            verdict: Verdict::ALL[s[j + 4] as usize],
            released: s.read(j + 5, |s, k| s[k]),
            waited: s.get_records(j + 6, input),
            cancelled: s.read(j + 7, |s, k| s[k]),
        })
    }
}

use std::str::FromStr;
fn read<T: FromStr>(t: &mut std::str::SplitWhitespace<'_>) -> T {
    t.next().unwrap().parse().ok().unwrap()
}
fn intent(t: &mut std::str::SplitWhitespace<'_>) -> Intent {
    let owner = read(t);
    let kind = match t.next().unwrap() {
        "one" => Kind::OneShot,
        "stream" => Kind::Subscription,
        "recover" => Kind::Durable(Recovery::Idempotent),
        "unknown" => Kind::Durable(Recovery::Unknown),
        _ => panic!(),
    };
    let handler = read(t);
    let order = t.next().unwrap();
    let k = read(t);
    let ordering = match order {
        "independent" if k == 0 => Ordering::Independent,
        "read" => Ordering::Read(k),
        "send" => Ordering::Send(k),
        _ => panic!(),
    };
    let source = Source {
        file: read(t),
        start: read(t),
        end: read(t),
    };
    Intent {
        owner,
        kind,
        handler,
        ordering,
        source,
    }
}
fn work(t: &mut std::str::SplitWhitespace<'_>) -> Work {
    let ticket = read(t);
    let session = read(t);
    let generation = read(t);
    let operation = read(t);
    let intent = intent(t);
    let identity = CapabilityInfo {
        ticket,
        session,
        generation,
        owner: intent.owner,
        kind: intent.kind,
    };
    Work {
        identity,
        intent,
        operation,
    }
}
fn flag(t: &mut std::str::SplitWhitespace<'_>) -> bool {
    match read::<u32>(t) {
        0 => false,
        1 => true,
        _ => panic!(),
    }
}
fn observation(s: &str) -> Observation {
    let (header, s) = s.split_once('\n').unwrap();
    let mut t = header.split_whitespace();
    let session = read(&mut t);
    let generation = read(&mut t);
    let ended = flag(&mut t);
    let suspended = flag(&mut t);
    let revision = read(&mut t);
    let refuse_next = flag(&mut t);
    assert!(t.next().is_none());
    let (pairs, s) = s.split_once('\n').unwrap();
    let mut state = State::new();
    let mut t = pairs.split_whitespace();
    while let Some(k) = t.next() {
        assert!(state.insert(k.parse().unwrap(), read(&mut t)).is_none());
    }
    let (data, s) = s.split_once("exact-requests 2").unwrap();
    let mut t = data.split_whitespace();
    let owners = (0..read::<usize>(&mut t))
        .map(|_| {
            let id = read(&mut t);
            let parent = read(&mut t);
            let kind = [
                OwnerKind::Session,
                OwnerKind::Visit,
                OwnerKind::Component,
                OwnerKind::Argument,
            ][read::<usize>(&mut t)];
            let key = read(&mut t);
            let life = [
                Life::Active,
                Life::HiddenKept,
                Life::HiddenPaused,
                Life::Inactive,
                Life::Retired,
            ][read::<usize>(&mut t)];
            Owner {
                id,
                parent: (id != 0).then_some(parent),
                kind,
                key,
                life,
            }
        })
        .collect();
    let capabilities = (0..read::<usize>(&mut t))
        .map(|_| {
            let work = work(&mut t);
            let k = read::<u32>(&mut t);
            let next = read(&mut t);
            let status = match k {
                0 => Status::Pending { next },
                1 if next == 0 => Status::Consumed,
                2 if next == 0 => Status::Cancelled,
                _ => panic!(),
            };
            CapabilityView {
                work,
                status,
                transport_pending: flag(&mut t),
            }
        })
        .collect();
    let outbox = (0..read::<usize>(&mut t)).map(|_| work(&mut t)).collect();
    let held = (0..read::<usize>(&mut t))
        .map(|_| HeldWork {
            operation: read(&mut t),
            intent: intent(&mut t),
        })
        .collect();
    let queued = (0..read::<usize>(&mut t))
        .map(|_| (read(&mut t), read(&mut t)))
        .collect();
    assert!(t.next().is_none());
    let requests = parse_requests(&format!("exact-requests 2\n{}", s.trim())).unwrap();
    Observation {
        session,
        generation,
        ended,
        suspended,
        state,
        revision,
        owners,
        capabilities,
        outbox,
        requests,
        held,
        queued,
        refuse_next,
    }
}

#[derive(Clone)]
pub(crate) struct Session(Rows);
impl Session {
    pub fn new(app: fixtures::Fixture, press: PressMode) -> Self {
        let mut m = Self(Rows::session());
        m.invoke(1, "", app as _, press as _);
        m
    }
    fn invoke(&mut self, mode: u32, text: &str, app: u32, press: u32) -> String {
        loop {
            let n = self.0.len();
            let mut scratch = vec![0; n];
            let mut output = vec![0; n];
            let status = crate::ffi::model_session(
                &mut self.0,
                &mut scratch,
                text.as_bytes(),
                &mut output,
                mode,
                app,
                press,
                100,
                0,
                0,
                0,
            )
            .unwrap();
            if status >> 32 == 1 {
                self.0.resize(crate::capacity::grow(n), 0);
                continue;
            }
            assert_eq!(status >> 32, 0, "model session {mode}, input {text}");
            output.truncate(status as u32 as usize);
            return String::from_utf8(output).unwrap();
        }
    }
    pub fn observe(&self) -> Observation {
        observation(&self.clone().invoke(11, "", 0, 0))
    }
    pub fn publish(&mut self, response: &mut Response, missing: &[u64]) {
        let waits: Vec<_> = response.waited.iter().map(|w| w.verdict as u64).collect();
        assert!(
            crate::ffi::ee_publish(&mut self.0, missing, &waits, response.verdict as _).unwrap()
        );
        let record = self.0.current(&response.records.last().unwrap().input);
        for (w, projected) in response.waited.iter_mut().zip(&record.waited) {
            w.records[0].clone_from(projected);
        }
        response.records[0] = record;
    }
    fn materialize(&self, cursor: &[u64], key: bool) -> (Rows, Vec<u8>) {
        let mut size = self.0.len();
        loop {
            let mut copy = self.0.clone();
            copy.resize(size, 0);
            let mut dst = vec![0; if key { size } else { 0 }];
            let n = crate::ffi::ee_history(
                &mut copy,
                cursor,
                key,
                &mut vec![0; cursor.len() / 2],
                &mut vec![0; dst.len()],
                &mut dst,
            )
            .unwrap();
            assert_ne!(n, u32::MAX);
            if n != 0 {
                dst.truncate(n as usize - 1);
                return (copy, dst);
            }
            size = crate::capacity::grow(size);
        }
    }
    pub fn history(&self, cursor: &[u64]) -> Vec<Record> {
        self.materialize(cursor, false)
            .0
            .get_records(34, &Command::Drain)
    }
    pub fn key(&self, cursor: &[u64]) -> Vec<u8> {
        self.materialize(cursor, true).1
    }
    pub fn step(&mut self, c: Command) -> Response {
        let snapshots = self.invoke(2, &c.to_text(), 0, 0);
        let r = self.0.current(&c);
        let mut obs = snapshots.trim_end().rsplit("\n\n");
        let last = observation(obs.next().unwrap());
        let mut waited = r
            .waited
            .iter()
            .rev()
            .map(|w| Response {
                verdict: w.verdict,
                observation: observation(obs.next().unwrap()),
                records: vec![w.clone()],
                waited: vec![],
            })
            .collect::<Vec<_>>();
        assert!(obs.next().is_none());
        waited.reverse();
        Response {
            verdict: r.verdict,
            records: vec![r],
            observation: last,
            waited,
        }
    }
}
