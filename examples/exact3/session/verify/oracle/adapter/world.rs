// The world the walk runs in. HTTP requests stay outstanding. Each app call (LLP 1172.005
// E20) is answered by the app's carrier the first time its source and arguments are asked,
// and that answer is reused for every later ask: one fixed world.
use crate::key;
use exact_engine_api::{Call, CallFailure, CallFailureKind, Engine, Reply, Work};
use exact_engine_carrier::{Asked, Carrier, Heard};
use exact_session::Carries;
use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

/// What answers an app call.
pub trait Answers {
    fn answer(&mut self, source: &str, args: &[u8]) -> Reply;
    /// Whether `source` carries provider state whose replies depend on prior calls or
    /// external transitions (LLP 1172.008 E12). Stateful sources bypass argument-only
    /// caching in [`World`].
    fn stateful(&self, _source: &str) -> bool {
        false
    }
    /// Future-relevant provider state folded into the verifier's state key so equal
    /// visible UI with distinct provider state does not merge (LLP 1172.008 E12).
    fn state_key(&self) -> Option<Vec<u8>> {
        None
    }
    /// Reset stateful provider state before replaying a fresh fork from launch.
    fn reset(&mut self) {}
}

impl<F: FnMut(&str, &[u8]) -> Reply> Answers for F {
    fn answer(&mut self, source: &str, args: &[u8]) -> Reply {
        self(source, args)
    }
}

/// The app's carrier process, asked one call at a time.
pub struct Process {
    carrier: Carrier,
    heard: mpsc::Receiver<Heard>,
    state: [u64; 2],
}

fn text(kind: u32, count: u64, source: &str, why: &str) -> String {
    let mut buf = vec![0; 128 + source.len() + why.len()];
    let n = vfy::vfy_world_text(kind, count, source.as_bytes(), why.as_bytes(), &mut buf).unwrap();
    assert!(n > 0 && n <= buf.len() as u64);
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}
impl Process {
    pub fn start(command: Command) -> Result<Process, String> {
        let mut state = [0; 2];
        assert_eq!(vfy::vfy_process(0, 0, &mut state).unwrap(), 1);
        let (tell, heard) = mpsc::channel();
        let carrier = Carrier::start(command, move |h| drop(tell.send(h)))?;
        Ok(Process {
            carrier,
            heard,
            state,
        })
    }
}
impl Answers for Process {
    fn answer(&mut self, source: &str, args: &[u8]) -> Reply {
        let mut op = vfy::vfy_process(1, 0, &mut self.state).unwrap();
        let mut reason = String::new();
        let mut reply = None;
        loop {
            op = match op {
                2 => match self.carrier.ask(&Asked {
                    key: self.state[0],
                    source: source.into(),
                    args: args.into(),
                }) {
                    Ok(()) => vfy::vfy_process(2, 0, &mut self.state),
                    Err(e) => {
                        reason = e;
                        vfy::vfy_process(4, 0, &mut self.state)
                    }
                },
                3 => match self.heard.recv_timeout(Duration::from_secs(self.state[1])) {
                    Ok(Heard::Answered(a)) => {
                        reply = Some(a.reply);
                        vfy::vfy_process(3, a.key, &mut self.state)
                    }
                    Ok(Heard::Ended(e) | Heard::WriteFailed(e)) => {
                        reason = e;
                        vfy::vfy_process(4, 0, &mut self.state)
                    }
                    Err(_) => vfy::vfy_process(5, 0, &mut self.state),
                },
                4 => return reply.unwrap(),
                5 | 6 => {
                    return Reply::Called(Err(CallFailure {
                        kind: CallFailureKind::Unavailable,
                        message: text(op + 2, self.state[1], source, &reason),
                    }))
                }
                _ => unreachable!(),
            }
            .unwrap();
        }
    }
}
#[derive(Default)]
pub struct World {
    answers: Option<Box<dyn Answers>>,
    kept: Vec<(String, Vec<u8>, Reply)>,
    #[cfg(test)]
    pub(crate) seed_cache_stateful: bool,
    #[cfg(test)]
    pub(crate) seed_omit_state_key: bool,
}

/// Released work carried in one fork. Tickets of the last input are in release order.
pub struct Released<C> {
    pub pending: BTreeMap<u64, Work<C>>,
    pub latest: Vec<u64>,
    pub retired: BTreeMap<u64, Work<C>>,
    pub earlier: BTreeMap<u64, u64>,
    pub calls: CallReleases<C>,
    last_by_target: History,
    last: Option<u64>,
}

pub struct CallReleases<C> {
    pub latest: Vec<u64>,
    pub all: BTreeMap<u64, Call<C>>,
    pub cancelled: BTreeSet<u64>,
    pub cancelled_at_release: BTreeSet<u64>,
    pub held: BTreeSet<u64>,
    pub earlier: BTreeMap<u64, u64>,
    last_by_target: History,
    stop_at: Option<u64>,
    stopped: bool,
    hold: Option<u64>,
    #[cfg(test)]
    pub answered: u64,
}

impl<C> Default for CallReleases<C> {
    fn default() -> Self {
        Self {
            latest: vec![],
            all: BTreeMap::new(),
            cancelled: BTreeSet::new(),
            cancelled_at_release: BTreeSet::new(),
            held: BTreeSet::new(),
            earlier: BTreeMap::new(),
            last_by_target: History::default(),
            stop_at: None,
            stopped: false,
            hold: None,
            #[cfg(test)]
            answered: 0,
        }
    }
}

impl<C> CallReleases<C> {
    /// Replay with carrier answers up to the batch that releases this call.
    pub fn stop_at(ticket: u64) -> Self {
        Self {
            stop_at: Some(ticket),
            ..Self::default()
        }
    }

    pub fn holding(ticket: u64, earlier: Option<u64>) -> Self {
        Self {
            hold: earlier,
            ..Self::stop_at(ticket)
        }
    }

    fn record(&mut self, ticket: u64, call: Call<C>, sibling: Option<u64>) {
        let prior = self.last_by_target.insert(&call.target, ticket);
        let mask = vfy::vfy_outstanding(
            1,
            prior.is_some(),
            sibling.is_some(),
            self.cancelled.contains(&ticket),
        )
        .unwrap();
        if mask & 1 != 0 {
            self.earlier.insert(ticket, prior.unwrap());
        }
        if mask & 2 != 0 {
            self.earlier.insert(ticket, sibling.unwrap());
        }
        if mask & 4 != 0 {
            self.cancelled_at_release.insert(ticket);
        }
        self.latest.push(ticket);
        self.all.insert(ticket, call);
    }
}
pub fn same_call<A, B>(a: &Call<A>, b: &Call<B>) -> bool {
    vfy::vfy_same_call(
        a.target.as_bytes(),
        b.target.as_bytes(),
        a.source.as_bytes(),
        b.source.as_bytes(),
        &a.args,
        &b.args,
    )
    .unwrap()
}

impl<C> Default for Released<C> {
    fn default() -> Self {
        Self {
            pending: BTreeMap::new(),
            latest: vec![],
            retired: BTreeMap::new(),
            earlier: BTreeMap::new(),
            calls: CallReleases::default(),
            last_by_target: History::default(),
            last: None,
        }
    }
}

impl<C> Released<C> {
    fn release(&mut self, ticket: u64, work: Work<C>) {
        let prior = self.last_by_target.insert(&work.target, ticket);
        match vfy::vfy_outstanding(1, prior.is_some(), self.last.is_some(), false).unwrap() {
            1 => {
                self.earlier.insert(ticket, prior.unwrap());
            }
            2 => {
                self.earlier.insert(ticket, self.last.unwrap());
            }
            0 => (),
            _ => unreachable!(),
        }
        self.last = Some(ticket);
        self.latest.push(ticket);
        self.pending.insert(ticket, work);
    }
    fn cancel(&mut self, ticket: u64, provider: bool) {
        let mask =
            vfy::vfy_outstanding(3, self.pending.contains_key(&ticket), provider, false).unwrap();
        if mask & 1 != 0 {
            self.retired
                .insert(ticket, self.pending.remove(&ticket).unwrap());
        }
        if mask & 2 != 0 {
            self.calls.cancelled.insert(ticket);
        }
        if mask & 4 != 0 {
            self.calls.held.remove(&ticket);
        }
    }
    pub fn get(&self, ticket: u64) -> Option<&Work<C>> {
        match vfy::vfy_outstanding(
            2,
            self.pending.contains_key(&ticket),
            self.retired.contains_key(&ticket),
            false,
        )
        .unwrap()
        {
            1 => self.pending.get(&ticket),
            2 => self.retired.get(&ticket),
            0 => None,
            _ => unreachable!(),
        }
    }
    pub fn key(&self) -> key::Work {
        let mut out = key::Work::new();
        let mut buf = Vec::new();
        for (active, rows) in [(true, &self.pending), (false, &self.retired)] {
            for (&id, w) in rows {
                let mut cuts = [0; 4];
                let need = w.method.len() + w.url.len() + w.target.len() + w.body.len();
                buf.resize(need, 0);
                match vfy::vfy_pending(
                    active,
                    w.method.as_bytes(),
                    w.url.as_bytes(),
                    w.target.as_bytes(),
                    &w.body,
                    &mut cuts,
                    &mut buf,
                )
                .unwrap()
                {
                    0 => (),
                    1 => {
                        let [a, b, c, d] = cuts.map(|x| x as usize);
                        let string = |i, j| String::from_utf8(buf[i..j].to_vec()).unwrap();
                        out.insert(
                            id,
                            (string(0, a), string(a, b), string(b, c), buf[c..d].to_vec()),
                        );
                    }
                    _ => unreachable!(),
                }
            }
        }
        out
    }
}

#[derive(Default)]
struct History {
    meta: [u64; 4],
    names: Vec<u8>,
    ends: Vec<u32>,
    tickets: Vec<u64>,
}
impl History {
    fn insert(&mut self, name: &str, ticket: u64) -> Option<u64> {
        loop {
            match vfy::vfy_history(
                &mut self.meta,
                &mut self.names,
                &mut self.ends,
                &mut self.tickets,
                name.as_bytes(),
                ticket,
            )
            .unwrap()
            {
                1 => return None,
                2 => return Some(self.meta[1]),
                3 => {
                    let n = u32::try_from(self.meta[2]).unwrap() as usize;
                    let m = u32::try_from(self.meta[3]).unwrap() as usize;
                    self.names.resize(n, 0);
                    self.ends.resize(m, 0);
                    self.tickets.resize(m, 0);
                }
                _ => unreachable!(),
            }
        }
    }
}

impl World {
    pub fn new(answers: Option<Box<dyn Answers>>) -> World {
        World {
            answers,
            ..World::default()
        }
    }
    pub fn reset(&mut self) {
        match vfy::vfy_provider(1, self.answers.is_some(), false, false, 0, 0).unwrap() {
            5 => self.answers.as_mut().unwrap().reset(),
            7 => (),
            _ => unreachable!(),
        }
    }
    pub fn state_key(&self) -> Option<Vec<u8>> {
        #[cfg(test)]
        let omit = self.seed_omit_state_key;
        #[cfg(not(test))]
        let omit = false;
        match vfy::vfy_provider(2, self.answers.is_some(), omit, false, 0, 0).unwrap() {
            6 => self.answers.as_ref().unwrap().state_key(),
            7 => None,
            _ => unreachable!(),
        }
    }
    pub fn settle<E: Engine + Carries>(
        &mut self,
        engine: &mut E,
        work: &mut Released<E::Capability>,
    ) -> Result<(), String> {
        let stop = work.calls.stop_at;
        let hold = work.calls.hold;
        let mut job = [0; 2];
        let initial = work.calls.stopped;
        let step = |job: &mut [u64], phase, present, ticket, cancelled| {
            vfy::vfy_settle(
                phase,
                present,
                initial,
                stop.is_some(),
                hold.is_some(),
                cancelled,
                ticket,
                stop.unwrap_or_default(),
                hold.unwrap_or_default(),
                job,
            )
            .unwrap()
        };
        let mut batch = Vec::new();
        let mut op = step(&mut job, 0, false, 0, false);
        loop {
            match op {
                1 => {
                    for w in engine.take_work() {
                        work.release(E::info(&w.capability).ticket, w);
                    }
                    op = step(&mut job, 1, false, 0, false);
                }
                2 => {
                    for id in engine.take_cancelled() {
                        work.cancel(id, self.answers.is_some());
                    }
                    op = step(&mut job, 2, false, 0, false);
                }
                3 => {
                    batch = engine.take_calls();
                    op = step(&mut job, 3, !batch.is_empty(), 0, false);
                }
                4 => {
                    for call in &batch {
                        let id = E::info(&call.capability).ticket;
                        assert_eq!(step(&mut job, 4, true, id, false), 4);
                    }
                    work.calls.stopped = job[1] != 0;
                    op = step(&mut job, 4, false, 0, false);
                }
                5 => {
                    let mut sibling = None;
                    for call in batch.drain(..) {
                        let id = E::info(&call.capability).ticket;
                        match step(&mut job, 5, true, id, work.calls.cancelled.contains(&id)) {
                            6 => (),
                            7 => {
                                work.calls.held.insert(id);
                            }
                            8 => {
                                let reply = self.answer(&call)?;
                                engine.deliver(&call.capability, reply);
                                #[cfg(test)]
                                {
                                    work.calls.answered += 1;
                                }
                            }
                            _ => unreachable!(),
                        }
                        work.calls.record(id, call, sibling);
                        sibling = Some(id);
                    }
                    op = step(&mut job, 6, false, 0, false);
                }
                9 => return Ok(()),
                10 => return Err(text(9, 0, "", "")),
                _ => unreachable!(),
            }
        }
    }
    pub fn answer<C>(&mut self, call: &Call<C>) -> Result<Reply, String> {
        #[cfg(test)]
        let seed = self.seed_cache_stateful;
        #[cfg(not(test))]
        let seed = false;
        let mut cursor = 0;
        let (mut phase, mut stateful) = (3, false);
        loop {
            match vfy::vfy_provider(
                phase,
                self.answers.is_some(),
                seed,
                stateful,
                self.kept.len().try_into().unwrap(),
                cursor,
            )
            .unwrap()
            {
                1 => {
                    stateful = self.answers.as_ref().unwrap().stateful(&call.source);
                    phase = 4;
                }
                op @ (2 | 3) => {
                    let r = self
                        .answers
                        .as_mut()
                        .unwrap()
                        .answer(&call.source, &call.args);
                    if op == 3 {
                        self.kept
                            .push((call.source.clone(), call.args.clone(), r.clone()));
                    }
                    return Ok(r);
                }
                4 => return Err(text(6, 0, &call.source, "")),
                8 => {
                    let (s, a, r) = &self.kept[cursor as usize];
                    if vfy::vfy_same_call(
                        &[],
                        &[],
                        s.as_bytes(),
                        call.source.as_bytes(),
                        a,
                        &call.args,
                    )
                    .unwrap()
                    {
                        return Ok(r.clone());
                    }
                    cursor += 1;
                }
                _ => unreachable!(),
            }
        }
    }
    pub fn fixed(&self) -> Vec<String> {
        let n = vfy::vfy_provider(5, self.answers.is_some(), false, false, 0, 0).unwrap();
        (1..=n)
            .map(|i| text(i, self.kept.len() as u64, "", ""))
            .collect()
    }
}
