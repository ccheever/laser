// Keep the Boundary doctest at the original line so rustdoc reports the same test name.
use crate::ffi::*;
use exact_engine_api::*;
use exact_model::{Answer, Completion, State};
use exact_scene::{Snapshot, Text};

/// The capabilities used after fixture construction.
///
/// ```compile_fail,E0599
/// use exact_explore_engine::Boundary;
/// fn read_private_slots(engine: &impl Boundary) {
///     engine.state(&["p0".into()]);
/// }
/// ```
pub trait Boundary: Engine + Calls + Deadlines + ShownInputs {}
impl<E: Engine + Calls + Deadlines + ShownInputs> Boundary for E {}

#[derive(Clone, Debug)]
pub(crate) enum Work<C> {
    Source(Call<C>),
    Clock { arm: ArmedDeadline, serial: u64 },
}

#[derive(Debug)]
pub(crate) struct Table {
    pub rows: Vec<EeEffect>,
    pub data: Vec<u8>,
}
impl Default for Table {
    fn default() -> Self {
        Self {
            rows: vec![EeEffect::default()],
            data: vec![],
        }
    }
}
impl Table {
    fn push(&mut self, write: bool, target: &str, value: &str, args: &[u8]) {
        loop {
            match ee_effect(
                &mut self.rows,
                &mut self.data,
                write,
                target.as_bytes(),
                value.as_bytes(),
                args,
            )
            .unwrap()
            {
                1 => return,
                0 => {
                    self.rows
                        .resize(crate::capacity::grow(self.rows.len()), EeEffect::default());
                    self.data
                        .resize((crate::capacity::grow(self.data.len())).max(64), 0)
                }
                _ => unreachable!("invalid effect"),
            }
        }
    }
}

// The private test compares the observed ordered rows to its own map.
#[cfg(test)]
impl PartialEq<std::collections::BTreeMap<String, Vec<String>>> for Table {
    fn eq(&self, other: &std::collections::BTreeMap<String, Vec<String>>) -> bool {
        self.rows[1..][..self.rows[0].start as usize]
            .iter()
            .map(|r| {
                (
                    &self.data[r.start as usize..r.key_end as usize],
                    &self.data[r.key_end as usize..r.value_end as usize],
                )
            })
            .eq(other
                .iter()
                .flat_map(|(k, vs)| vs.iter().map(move |v| (k.as_bytes(), v.as_bytes()))))
    }
}

#[derive(Debug, Default)]
pub(crate) struct Effects {
    pub calls: Table,
    pub writes: Table,
    pub deadline: Option<u64>,
    /// Settled turns whose writes changed a rendered slot: the revisions they advance.
    pub changes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TurnOutcome {
    pub verdict: Verdict,
    pub writes: Vec<u64>,
}

pub(crate) struct Controls {
    rows: Vec<u32>,
    bytes: Vec<u8>,
}
impl Controls {
    fn new() -> Self {
        Self {
            rows: vec![0; 32],
            bytes: vec![0; 256],
        }
    }
    fn clear(&mut self) {
        assert_eq!(
            ee_display(&mut self.rows, &mut self.bytes, &[], 0, true).unwrap(),
            1
        )
    }
    fn get(&self, name: &str) -> Option<Node> {
        ee_node(&self.rows, &self.bytes, name.as_bytes())
            .unwrap()
            .checked_sub(1)
            .map(|x| x as Node)
    }
    #[cfg(test)]
    pub(crate) fn contains_key(&self, name: &str) -> bool {
        self.get(name).is_some()
    }
    fn insert(&mut self, name: &str, node: Node) {
        loop {
            match ee_display(
                &mut self.rows,
                &mut self.bytes,
                name.as_bytes(),
                node,
                false,
            )
            .unwrap()
            {
                1 => return,
                0 => {
                    self.rows.resize(crate::capacity::grow(self.rows.len()), 0);
                    self.bytes
                        .resize(crate::capacity::grow(self.bytes.len()), 0);
                }
                _ => unreachable!("invalid UTF-8 control name"),
            }
        }
    }
}

pub(crate) struct Host<E: Boundary> {
    engine: E,
    shown: Snapshot,
    identity: ShownIdentity,
    pub(super) controls: Controls,
    clock: bool,
    timer: [u64; 4],
    pub content: String,
    pub turn: u64,
    pub effects: Effects,
}

impl<E: Boundary> Host<E> {
    pub(crate) fn new(mut engine: E, clock: bool) -> Self {
        engine.open("/").expect("open fixture");
        let identity = engine.shown_identity();
        let mut host = Self {
            engine,
            shown: Snapshot::default(),
            identity,
            controls: Controls::new(),
            clock,
            timer: [0; 4],
            content: String::new(),
            turn: 0,
            effects: Effects::default(),
        };
        host.present();
        host
    }

    pub(crate) fn post(&mut self, id: &str, text: Option<String>) -> Option<Verdict> {
        let node = self.controls.get(id)?;
        let item = self.shown.item(node).expect("displayed control");
        let input = text.map_or(Event::Press { node }, |text| Event::Text { node, text });
        Some(self.engine.post_shown(
            self.identity,
            self.shown.header.revision,
            item.node.generation,
            input,
        ))
    }

    pub(crate) fn action(&mut self, action: u16, refuse: bool, second: bool) -> Option<Verdict> {
        let mut dst = [0; 32];
        let n = ee_action(action as _, refuse, second, &mut dst).unwrap();
        self.post(std::str::from_utf8(&dst[..n as usize]).unwrap(), None)
    }
    pub(crate) fn control(&mut self, id: &str) -> Verdict {
        let posted = self.post(id, None).expect("authored fixture control");
        self.run_if_posted(posted)
    }

    pub(crate) fn post_activity(
        &mut self,
        activity: SessionActivity,
        post: fn(&mut E, SessionActivity) -> Verdict,
    ) -> Verdict {
        let verdict = post(&mut self.engine, activity);

        ee_activity(
            &mut self.timer,
            activity == SessionActivity::Suspended,
            verdict as _,
        )
        .unwrap();
        self.present();
        verdict
    }

    pub(crate) fn run(&mut self) -> Verdict {
        let verdict = self.engine.run();
        self.present();
        verdict
    }

    pub(crate) fn barrier(&mut self) -> Result<Vec<TurnOutcome>, Verdict> {
        self.engine.sync(Question::Find {
            test_id: "ask".into(),
        })?;
        Ok(self.present())
    }

    #[cfg(test)]
    pub(crate) fn barrier_verdicts(&mut self) -> Result<Vec<Verdict>, Verdict> {
        self.barrier()
            .map(|turns| turns.into_iter().map(|turn| turn.verdict).collect())
    }

    fn run_if_posted(&mut self, verdict: Verdict) -> Verdict {
        match verdict {
            Verdict::Queued => self.run(),
            verdict => verdict,
        }
    }

    pub(crate) fn deliveries(&mut self) -> Vec<Work<E::Capability>> {
        let calls = self.engine.take_calls();
        self.effects.calls = Table::default();
        for call in &calls {
            self.effects
                .calls
                .push(false, &call.target, &call.source, &call.args);
        }
        let mut output: Vec<_> = calls.into_iter().map(Work::Source).collect();
        assert!(self.engine.take_work().is_empty(), "unexpected HTTP work");

        if self.clock && ee_configure(&self.timer, true).unwrap() {
            let arm = self.current_arm();
            let (due, serial) = arm.map_or((0, 0), |(a, s)| (a.time.at_ms.to_bits(), s));
            if ee_timer(&mut self.timer, arm.is_some(), due, serial).unwrap() {
                output.push(Work::Clock {
                    arm: arm.unwrap().0,
                    serial,
                });
            }
        }
        self.effects.deadline = (self.timer[1] != 0).then_some(self.timer[2]);
        output
    }

    pub(crate) fn cancelled(&mut self) -> Vec<Ticket> {
        self.engine.take_cancelled()
    }

    fn current_arm(&mut self) -> Option<(ArmedDeadline, u64)> {
        let arm = self.engine.armed_deadline()?;

        for node in self.shown.reading_order() {
            if let Some((_, text)) = self.shown.row::<Text>(node) {
                let mut id = [0];
                match ee_serial(text.as_bytes(), &mut id).unwrap() {
                    1 => return Some((arm, id[0])),
                    2 => panic!("timer serial"),
                    _ => {}
                }
            }
        }
        panic!("timer fixture renders its serial")
    }
    pub(crate) fn holds_timer(&mut self, work: &Work<E::Capability>) -> bool {
        let Work::Clock { arm, serial } = work else {
            return true;
        };
        self.current_arm().is_some_and(|(current, id)| {
            ee_holds(
                current.time.at_ms.to_bits(),
                id,
                arm.time.at_ms.to_bits(),
                *serial,
            )
            .unwrap()
        })
    }

    pub(crate) fn deliver(
        &mut self,
        work: &Work<E::Capability>,
        completion: Completion,
        refuse: bool,
        current: bool,
    ) -> Verdict {
        let (value, failed) = match completion.answer {
            Answer::Value(n) => (n, false),
            Answer::Failed(_) => (0, true),
        };
        let mut arm = match work {
            Work::Clock { arm, .. } => Some(*arm),
            Work::Source(_) => None,
        };
        let mut held = false;
        let mut verdict = Verdict::Idle;
        let mut done = 0;
        loop {
            done = ee_delivery_request(
                &self.timer,
                arm.is_some(),
                current,
                held,
                done,
                verdict as _,
            )
            .unwrap();
            match done {
                0 => return verdict,
                1 => {
                    let Work::Source(call) = work else {
                        unreachable!()
                    };
                    let mut bytes = vec![0; 27];
                    let n =
                        ee_reply(value, completion.sequence, failed, refuse, &mut bytes).unwrap();
                    bytes.truncate(n as usize);
                    verdict = self
                        .engine
                        .deliver(&call.capability, Reply::Called(Ok(bytes)));
                }
                2 => {
                    self.present();
                }
                3 => held = self.holds_timer(work),
                4 => {
                    let mut id = [0; 32];
                    let len = ee_timer_name(failed, refuse, &mut id).unwrap();
                    let mut buf = [0; 24];
                    let n = base_digits(value as u64, true, &mut buf).unwrap();
                    verdict = self
                        .post(
                            std::str::from_utf8(&id[..len as usize]).unwrap(),
                            Some(String::from_utf8(buf[..n as usize].to_vec()).unwrap()),
                        )
                        .expect("authored payload control");
                }
                5 | 8 => verdict = self.run(),
                6 => arm = Some(self.current_arm().expect("configuration keeps the timer").0),
                7 => {
                    let captured = arm.unwrap();
                    verdict = self.engine.post_deadline(captured, captured.time.at_ms);
                }
                _ => unreachable!(),
            }
        }
    }

    pub(crate) fn state(&self) -> State {
        let mut slots = [0; 3];
        assert!(
            ee_state(self.content.as_bytes(), &mut slots).unwrap(),
            "fixture renders numeric slots"
        );
        (0..).zip(slots.map(|x| x as i64)).collect()
    }
    fn present(&mut self) -> Vec<TurnOutcome> {
        let turns = self.engine.turns(self.turn);
        self.turn += turns.len() as u64;
        let mut outcomes = Vec::with_capacity(turns.len());
        let mut slots = vec![0; 6];
        let n = ee_initial_slots(self.content.as_bytes(), &mut slots).unwrap();
        assert_ne!(n, u32::MAX);
        slots.truncate(n as usize);
        for turn in turns {
            let mut slot_writes = vec![0; 1 + 2 * turn.writes.len()];
            for write in turn.writes {
                let Table { rows, data } = &mut self.effects.writes;
                loop {
                    match ee_write_effect(
                        rows,
                        data,
                        write.slot.as_bytes(),
                        write.value.as_bytes(),
                        &mut slot_writes,
                    )
                    .unwrap()
                    {
                        1 => break,
                        0 => {
                            rows.resize(crate::capacity::grow(rows.len()), EeEffect::default());
                            data.resize((crate::capacity::grow(data.len())).max(64), 0);
                        }
                        _ => unreachable!("invalid effect"),
                    }
                }
            }
            crate::storage::turn(
                &mut slots,
                &slot_writes,
                Verdict::Accepted,
                &mut self.effects.changes,
            );
            outcomes.push(TurnOutcome {
                verdict: turn.verdict,
                writes: slot_writes,
            });
        }
        if let Some(revision) = self.engine.take_revision().expect("take fixture revision") {
            let header = revision.header;
            self.shown.apply(&revision).expect("apply fixture revision");
            let ack = Acknowledgement::new(header.session, header.revision, header.generation);
            assert_eq!(self.engine.acknowledge(ack), Verdict::Accepted);
            self.controls.clear();
            self.content.clear();
            for node in self.shown.reading_order() {
                if self.shown.takes_input(node)
                    && let Some(name) = self.shown.name(node)
                {
                    self.controls.insert(&name, node);
                }
                if let Some((_, text)) = self.shown.row::<Text>(node)
                    && ee_content(text.as_bytes()).unwrap()
                {
                    self.content.clone_from(text);
                }
            }
            assert!(!self.content.is_empty(), "fixture renders p0/p1/p2/valid");
        }
        outcomes
    }
}
