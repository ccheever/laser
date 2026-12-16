pub fn step(&mut self, ticks: u64) -> Result<AdvanceOutcome, PlaytestError> {
    self.advance(None, ticks)
}
pub fn run_until(
    &mut self,
    stop: &StopOn,
    max_ticks: u64,
) -> Result<AdvanceOutcome, PlaytestError> {
    self.advance(Some(stop), max_ticks)
}
fn advance(&mut self, stop: Option<&StopOn>, limit: u64) -> Result<AdvanceOutcome, PlaytestError> {
    use crate::clock;
    if !pt::pt_budget(limit, self.max_step_budget).unwrap() {
        return Err(PlaytestError::BudgetExceeded {
            requested: limit,
            limit: self.max_step_budget,
        });
    }
    let mut rows = Vec::new();
    let mut nodes = Vec::new();
    if let Some(s) = stop {
        clock::nodes(s, &mut nodes, &mut rows, 0);
    }
    let needs = clock::validate(&nodes, self.max_step_budget)?;
    let start_tick = self.tick();
    let mut stepped = 0;
    let mut baseline = OrderedMap::new();
    if needs {
        self.adapter.observe_facts(&self.sim.world(), &mut baseline);
    }
    let initial = clock::facts(&baseline);
    let mut current = None;
    let mut encoded: Option<Vec<u8>> = None;
    let mut events = Vec::new();
    let stopped_by = loop {
        match pt::pt_advance(
            &nodes,
            &initial,
            encoded.as_deref().unwrap_or(&initial),
            &events,
            stepped,
            limit,
            self.sim.is_paused(),
        )
        .unwrap()
        {
            0 => {
                events = self.step_one_tick(&nodes);
                if needs {
                    let mut now = OrderedMap::new();
                    self.adapter.observe_facts(&self.sim.world(), &mut now);
                    encoded = Some(clock::facts(&now));
                    current = Some(now);
                }
                stepped += 1;
            }
            1 => break StopReason::CompletedSteps,
            2 => break StopReason::Paused,
            3 => break StopReason::BudgetReached { max_ticks: limit },
            i => {
                let now = current.as_ref().unwrap_or(&baseline);
                break match rows[i as usize - 4] {
                    StopOn::Ticks(_) => StopReason::CompletedSteps,
                    StopOn::PausedIs(v) => StopReason::PausedBecame(*v),
                    StopOn::Event(name) => StopReason::Event {
                        name: name.clone(),
                        tick: self.tick(),
                    },
                    StopOn::FactChanged(key) => StopReason::FactChanged {
                        key: key.clone(),
                        before: baseline.get(key).cloned(),
                        after: now.get(key).cloned(),
                    },
                    StopOn::FactThreshold { key, .. } => StopReason::FactThreshold {
                        key: key.clone(),
                        value: now.get(key).unwrap().clone(),
                    },
                    StopOn::Any(_) => unreachable!(),
                };
            }
        }
    };
    let end_tick = self.tick();
    Ok(AdvanceOutcome {
        start_tick,
        end_tick,
        ticks_run: pt::pt_elapsed(start_tick.0, end_tick.0).unwrap(),
        stopped_by,
        world_hash: self.world_hash(),
    })
}

fn step_one_tick(&mut self, nodes: &[u8]) -> Vec<u8> {
    self.sim.step(1);
    pt::pt_session(&mut self.clock, 1, 0).unwrap();
    self.looks_dirty = true;
    let tick = self.tick();
    let outbound = self
        .sim
        .deliver(&mut self.delivery, Policy::Live)
        .unwrap_or_default();
    let mut events = Vec::new();
    self.adapter
        .tick_events(&self.sim.world(), tick, &outbound, &mut events);
    let mut hits = vec![0; nodes.len()];
    let mut matched = 0;
    for name in events {
        let used = self.events_ring.len();
        // K stores at most 64 KiB inline and selects the handle slot.
        self.events_ring
            .resize(used + name.len().min(65536) + 16, 0);
        let prefix = &name.as_bytes()[..name.len().min(nodes.len().max(65536))];
        let stored = pt::pt_enqueue(
            tick.0,
            name.len() as u64,
            prefix,
            nodes,
            used as u32,
            matched,
            &mut self.clock,
            &mut self.events_ring,
            &mut hits,
        )
        .unwrap();
        let n = usize::try_from(stored.used).unwrap();
        assert!(n <= self.events_ring.len());
        self.events_ring.truncate(n);
        self.event_handles[stored.slot as usize] = (stored.external != 0).then_some(name);
        matched = stored.matched;
    }
    hits.truncate(matched as usize);
    hits
}

pub(crate) fn admit_events(&mut self, events: Vec<InputEvent>) -> Result<(), PlaytestError> {
    let mut cp = None;
    let mut done = 0usize;
    let mut failure = None;
    let enqueue = self.sim.tick();
    loop {
        let req = pt::pt_admit(
            events.len() as u64,
            done as u64,
            cp.is_some(),
            failure.is_some(),
            Rc::get_mut(&mut self.input_log).is_some(),
        )
        .unwrap();
        match req {
            0 => return Ok(()),
            1 => cp = Some(self.sim.checkpoint()),
            2 => {
                #[cfg(test)]
                if self.seed_fail_admit_at == Some(done) {
                    self.seed_fail_admit_at = None;
                    failure = Some(format!("seeded mid-sequence admit refusal at event {done}"));
                    continue;
                }
                failure = self
                    .sim
                    .input(events[done].clone())
                    .err()
                    .map(|e| format!("{e:?}"));
                done += 1;
            }
            3 => {
                let _ = self.sim.restore(cp.as_ref().unwrap());
                self.looks_dirty = true;
                return Err(PlaytestError::InputRefused(failure.unwrap()));
            }
            4 | 5 => {
                let inputs = events
                    .into_iter()
                    .map(|event| RecordedInput { enqueue, event });
                if req == 4 {
                    Rc::get_mut(&mut self.input_log)
                        .unwrap()
                        .inputs
                        .extend(inputs);
                } else {
                    self.input_log = Rc::new(InputLog {
                        previous: Some(self.input_log.clone()),
                        inputs: inputs.collect(),
                    });
                }
                return Ok(());
            }
            _ => unreachable!(),
        }
    }
}
