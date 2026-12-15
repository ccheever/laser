include!(env!("K_BINDINGS"));
mod check;
mod fixture;
mod host;
#[allow(dead_code)]
mod pack;
mod prepared;
mod storage;
mod session;
#[cfg(test)]
mod tests;

pub use check::{Comparison, Difference};
pub use fixture::{Harness, Shipping, open};
pub use host::Boundary;
pub use prepared::{CannotTake, HostPolicy, Prepared, catalogue_replays, schedules};

use exact_model::{fixtures::Fixture, *};
use host::{Effects, Host, TurnOutcome, Work};
#[cfg(test)]
use std::collections::{BTreeMap, BTreeSet};
use storage::{Bindings, Pending};

enum Driven {
    Turn(Verdict),
    Barrier(Vec<TurnOutcome>),
}

impl Driven {
    /// The step's verdict: a barrier answers with its last turn's.
    fn verdict(&self) -> Verdict {
        match self {
            Self::Turn(verdict) => *verdict,
            Self::Barrier(turns) => turns.last().map_or(Verdict::Idle, |turn| turn.verdict),
        }
    }
}

pub struct Subject<'a, E: Boundary = Shipping> {
    harness: &'a Harness,
    build: fn(&[u8], u64) -> E,
    post_activity: Option<fn(&mut E, exact_engine_api::SessionActivity) -> Verdict>,
    model: session::Session,
    press: PressMode,
    observed: Observation,
    host: Option<Host<E>>,
    senders: Vec<OwnerId>,
    bindings: Bindings<Work<E::Capability>>,
    waiting: Pending<Work<E::Capability>>,
    settled: storage::Settled,
    dropped: bool,
    queue: storage::Posts,
    records: Vec<Record>,
    problems: Vec<String>,
    not_driven: Option<&'static str>,
}

impl<'a, E: Boundary> Subject<'a, E> {
    fn open(
        harness: &'a Harness,
        mode: PressMode,
        build: fn(&[u8], u64) -> E,
        post_activity: Option<fn(&mut E, exact_engine_api::SessionActivity) -> Verdict>,
    ) -> Self {
        let model = session::Session::new(harness.app, mode);
        let observed = model.observe();
        let host = Host::new(
            build(&harness.plan, observed.session),
            ee_subject(harness.app as _, post_activity.is_some()).unwrap() & 1 != 0,
        );
        Self {
            harness,
            build,
            post_activity,
            model,
            press: mode,
            observed,
            host: Some(host),
            senders: vec![],
            bindings: Bindings::new(),
            waiting: Pending::new(),
            settled: storage::Settled::default(),
            dropped: false,
            queue: storage::Posts::new(),
            records: vec![],
            problems: vec![],
            not_driven: None,
        }
    }

    pub fn problems(&self) -> &[String] {
        &self.problems
    }

    pub fn cancelled_work(&self) -> bool {
        self.dropped
    }

    pub fn not_driven(&self) -> Option<&'static str> {
        self.not_driven
    }

    pub fn can_step(&self, command: &Command) -> Result<(), CannotTake> {
        let obs = pack::observation(&self.observed);
        let after = if matches!(command, Command::Retire(_) | Command::Life { .. })
            && !self.senders.is_empty()
        {
            pack::observation(&self.model.clone().step(command.clone()).observation)
        } else {
            vec![]
        };
        let code = ffi::ee_gate(
            &obs,
            &after,
            &pack::pack(command),
            &self.senders,
            self.harness.app as u32,
            self.queue.len() as _,
            self.queue.0[1] != 0,
            self.post_activity.is_some(),
        )
        .unwrap();
        if code == 0 {
            return Ok(());
        }
        let mut text = [0; 256];
        let n = ffi::ee_reason(code, &mut text).unwrap();
        Err(CannotTake {
            transition: command.to_text(),
            lacks: String::from_utf8(text[..n as usize].to_vec()).unwrap(),
        })
    }
    pub fn try_step(&mut self, command: Command) -> Result<Response, CannotTake> {
        self.can_step(&command)?;
        let before = self.observed.clone();
        let mut response = self.model.step(command.clone());
        self.not_driven = None;
        self.dropped = false;
        self.problems.clear();
        if let Some(host) = &mut self.host {
            host.effects = Effects::default();
        }
        let barrier = match self.drive(&command, &before, &response) {
            Ok(driven) => {
                response.verdict = driven.verdict();
                match driven {
                    Driven::Turn(_) => None,
                    Driven::Barrier(turns) => Some(turns),
                }
            }
            Err(reason) => {
                self.not_driven = Some(reason);
                None
            }
        };
        self.project(&mut response, &before, barrier.as_deref());
        let record = response.records.last_mut().expect("witness record");
        record.verdict = response.verdict;
        record.waited = response
            .waited
            .iter()
            .flat_map(|waited| waited.records.clone())
            .collect();
        self.records.push(record.clone());
        Ok(response)
    }

    fn drive(
        &mut self,
        command: &Command,
        before: &Observation,
        witness: &Response,
    ) -> Result<Driven, &'static str> {
        let cmd = pack::pack(command);
        let request = ffi::ee_drive(
            &pack::observation(before),
            &pack::observation(&witness.observation),
            &cmd,
            &self.senders,
            self.harness.app as _,
            witness.verdict as _,
            self.host.is_some(),
        )
        .unwrap();
        match request {
            1 => {
                self.host = None;
                self.senders.clear();
                self.queue.clear();
                self.waiting.clear();
                self.settled.clear();
                self.bindings.end(self.harness.host);
                return Err("host destruction has no engine entry");
            }
            2 => {
                self.host = Some(Host::new(
                    (self.build)(&self.harness.plan, witness.observation.session),
                    ee_subject(self.harness.app as _, self.post_activity.is_some()).unwrap() & 1
                        != 0,
                ));
                return Ok(Driven::Turn(Verdict::Accepted));
            }
            3 | 4 => {
                if request == 3 {
                    self.senders
                        .push(witness.observation.owners.last().unwrap().id)
                }
                return Err("fixture owner creation is a witness step");
            }
            32 => return Err("no live engine receiver"),
            33 => return Err("no live engine receiver, and the model answers other than Ended"),
            34 => return Err("no shown control for that owner"),
            35 => return Err("no fixture sender"),
            36 => return Err("no change to a fixture sender's visibility"),
            37 => return Err("command supplies only the schedule witness"),
            _ => {}
        }
        let host = self.host.as_mut().unwrap();
        let verdict = match request {
            5 | 14 => {
                let flags = ffi::ee_press(
                    self.queue.len() as _,
                    before.refuse_next,
                    self.press == PressMode::Synchronous,
                    cmd[2],
                )
                .unwrap();
                let refuse = flags & 1 != 0;
                let action = cmd[3] as u16;
                let posted = host
                    .action(action, refuse, request == 14)
                    .ok_or("no shown control for that action")?;
                if posted == Verdict::Queued {
                    self.queue.push_back((cmd[1], action, refuse));
                    if flags & 2 != 0 {
                        return Ok(match host.barrier() {
                            Ok(turns) => {
                                self.queue.clear();
                                Driven::Barrier(turns)
                            }
                            Err(v) => Driven::Turn(v),
                        });
                    }
                }
                posted
            }
            6 | 15 => {
                use exact_engine_api::SessionActivity::*;
                host.post_activity(
                    if request == 6 { Suspended } else { Running },
                    self.post_activity.unwrap(),
                )
            }
            7 => {
                let v = host.run();
                if ffi::ee_dequeue(v as _).unwrap() {
                    self.queue.pop_front();
                }
                v
            }
            8 => {
                let Command::Deliver { ticket, completion } = *command else {
                    unreachable!()
                };
                let (session, work) = self
                    .bindings
                    .get(&ticket)
                    .ok_or("no retained issued capability for this ticket")?;
                let current = session == before.session;
                let v = host.deliver(work, completion, before.refuse_next, current);
                if ffi::ee_settle(current, v as _).unwrap()
                    && let Work::Source(call) = work
                {
                    self.settled.insert(E::info(&call.capability).ticket);
                }
                v
            }
            9 => {
                let Command::ForeignDelivery {
                    session,
                    completion,
                    ..
                } = *command
                else {
                    unreachable!()
                };
                let mut foreign = Host::new((self.build)(&self.harness.foreign, session), false);
                if foreign.action(0, false, false) == Some(Verdict::Queued) {
                    foreign.run();
                }
                let work = foreign
                    .deliveries()
                    .pop()
                    .ok_or("foreign engine issued no capability")?;
                host.deliver(&work, completion, false, false)
            }
            10 => Verdict::Suspended,
            11 => {
                let (session, work) = self
                    .bindings
                    .get(&cmd[1])
                    .ok_or("no held work for the authored cancellation")?;
                let (clock, ticket, target) = match work {
                    Work::Source(c) => (false, E::info(&c.capability).ticket, c.target.as_bytes()),
                    Work::Clock { .. } => (true, 0, &[][..]),
                };
                let current = session == before.session;
                let id = ffi::ee_drop(
                    current,
                    clock,
                    current && clock && host.holds_timer(work),
                    self.settled.contains(&ticket),
                    target,
                )
                .unwrap();
                let name = match id {
                    1 => "cancelPrimary",
                    2 => "cancelSecondary",
                    3 => "cancelAgain",
                    4 => "disarm",
                    38 => return Err("the prior session has no cancellation receiver"),
                    39 => return Err("the arm has already retired"),
                    40 => return Err("issued call has already settled"),
                    41 => return Err("no authored control for this cancellation"),
                    _ => unreachable!(),
                };
                let v = host.control(name);
                let cancelled = host.cancelled();
                self.dropped = ffi::ee_cancelled(
                    v as _,
                    clock,
                    cancelled.contains(&ticket),
                    clock && v == Verdict::Accepted && host.holds_timer(work),
                )
                .unwrap();
                self.settled.extend(cancelled);
                v
            }
            12 => host.control("activate"),
            13 => host.control("retire"),
            _ => unreachable!(),
        };
        Ok(Driven::Turn(verdict))
    }

    fn project(
        &mut self,
        response: &mut Response,
        before: &Observation,
        barrier: Option<&[TurnOutcome]>,
    ) {
        if let Some(host) = &mut self.host {
            self.waiting.extend(host.deliveries());
            self.settled.extend(host.cancelled());
        }
        self.project_collected(response, before, barrier);
    }

    /// Projects the step onto the witness. `barrier` holds the turns a synchronous
    /// press drained, its own turn last; each earlier one fills a waited response.
    fn project_collected(
        &mut self,
        response: &mut Response,
        before: &Observation,
        barrier: Option<&[TurnOutcome]>,
    ) {
        if self.host.is_some() {
            let tickets: Vec<_> = response
                .waited
                .iter()
                .filter_map(|w| w.records.last())
                .chain(response.records.last())
                .flat_map(|r| r.released.iter().copied())
                .collect();
            let mut missing = vec![0; tickets.len()];
            let status = ffi::ee_project(
                &tickets,
                self.waiting.len() as _,
                response.observation.held.len() as _,
                &mut missing,
            )
            .unwrap();
            for &ticket in &tickets[..((status >> 32) & 0x7fff_ffff) as usize] {
                self.bindings.insert(
                    ticket,
                    (
                        response.observation.session,
                        self.waiting.pop_front().unwrap(),
                    ),
                );
            }
            missing.truncate(status as u32 as usize);
            let missing_ticket = |ticket: &u64| ffi::ee_missing(&missing, *ticket).unwrap();
            for r in response
                .waited
                .iter_mut()
                .filter_map(|w| w.records.last_mut())
                .chain(response.records.last_mut())
            {
                r.released.retain(|id| !missing_ticket(id));
            }
            if !missing.is_empty() {
                self.problems.push(format!(
                    "Engine issued no work for {:?}",
                    missing.iter().collect::<std::collections::BTreeSet<_>>()
                ));
                for observation in response
                    .waited
                    .iter_mut()
                    .map(|waited| &mut waited.observation)
                    .chain(std::iter::once(&mut response.observation))
                {
                    observation
                        .outbox
                        .retain(|w| !missing_ticket(&w.identity.ticket));
                    observation
                        .capabilities
                        .retain(|w| !missing_ticket(&w.work.identity.ticket));
                }
            }
            if status >> 63 != 0 {
                self.problems
                    .push("Engine issued work without a released fixture intent".into());
            }
        }
        if let Some(turns) = barrier {
            let mut state = self.observed.state.clone();
            let mut revision = self.observed.revision;
            let drained = turns.len().saturating_sub(1);
            for (index, turn) in turns[..drained].iter().enumerate() {
                storage::turn(&mut state, &turn.writes, turn.verdict, &mut revision);
                if let Some(waited) = response.waited.get_mut(index) {
                    waited.verdict = turn.verdict;
                    waited.observation.state = state.clone();
                    waited.observation.revision = revision;
                    waited.observation.queued =
                        before.queued.get(index + 1..).unwrap_or_default().to_vec();
                    waited
                        .records
                        .last_mut()
                        .expect("waited witness record")
                        .verdict = waited.verdict;
                }
            }
        }
        let observed = &mut response.observation;
        if let Some(host) = &self.host {
            observed.state = host.state();
        } else {
            observed.state.clone_from(&self.observed.state);
        }
        observed.queued = self.queue.iter().collect();
        // Each settled turn that changed a rendered slot advances the revision,
        // the turns a barrier drained among them.

        let turns = self.host.as_ref().map_or(0, |host| host.effects.changes);
        observed.revision = ffi::ee_revision(
            self.observed.revision,
            turns,
            &slots(&self.observed.state),
            &slots(&observed.state),
        )
        .unwrap();
        self.observed = observed.clone();
    }
}

fn slots(s: &State) -> Vec<u64> {
    s.iter().flat_map(|(&k, &v)| [k as u64, v as u64]).collect()
}
#[cfg(test)]
fn owner_live(obs: &Observation, id: OwnerId, hidden: Option<OwnerId>) -> bool {
    ffi::ee_live(
        &pack::observation(obs),
        id,
        hidden.is_some(),
        hidden.unwrap_or_default(),
    )
    .unwrap()
}
impl<E: Boundary> DoorSubject for Subject<'_, E> {
    fn step(&mut self, command: Command) -> Response {
        self.try_step(command)
            .unwrap_or_else(|reason| panic!("{reason}"))
    }

    fn observe(&self) -> Observation {
        self.observed.clone()
    }

    fn records(&self) -> Vec<Record> {
        self.records.clone()
    }

    fn state_key(&self) -> Vec<u8> {
        let inputs: Vec<_> = self
            .records
            .iter()
            .flat_map(|r| r.input.to_text().into_bytes().into_iter().chain([0]))
            .collect();
        let mut dst = vec![0; inputs.len()];
        let n = ffi::ee_state_key(&inputs, &mut dst).unwrap();
        dst.truncate(n as usize);
        dst
    }
}
