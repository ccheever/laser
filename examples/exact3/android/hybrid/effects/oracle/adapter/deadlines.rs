use crate::ah_k as k;
type State = [u64; 17];

pub(crate) struct PauseableClock {
    origin: Instant,
    state: Cell<State>,
}
impl PauseableClock {
    fn sample(&self) -> [u64; 2] {
        let elapsed = self.origin.elapsed();
        let mut sample = [0; 2];
        assert!(
            k::ah_clock_sample(elapsed.as_secs(), elapsed.subsec_nanos(), &mut sample).unwrap()
        );
        sample
    }
    fn read(&self) -> u64 {
        self.sample()[0]
    }
    pub(crate) fn now_ms(&self) -> f64 {
        f64::from_bits(k::ah_deadlines_now(&self.state.get(), self.read()).unwrap())
    }
    pub(crate) fn edit<R>(&self, f: impl FnOnce(&mut State) -> R) -> R {
        let mut st = self.state.get();
        let r = f(&mut st);
        self.state.set(st);
        r
    }
}
pub(crate) struct DeadlineState {
    pub(crate) clock: Rc<PauseableClock>,
    arm: [u64; 5],
    construction: Option<exact_engine_api::Construction>,
}
impl Default for DeadlineState {
    fn default() -> Self {
        Self {
            clock: Rc::new(PauseableClock {
                origin: Instant::now(),
                state: Cell::new([0; 17]),
            }),
            arm: [0; 5],
            construction: None,
        }
    }
}
fn code(v: &Verdict) -> u64 {
    k::ah_clock_verdict(*v as u32).unwrap()
}
impl DeadlineState {
    fn release(&mut self, scheduled: u64) {
        if k::ah_alarm_release(&mut self.arm, scheduled).unwrap() {
            self.construction = None;
        }
    }
    fn take(&mut self, token: u64) -> ArmedDeadline {
        let mut words = [0; 4];
        assert!(k::ah_alarm_post(&mut self.arm, token, &mut words).unwrap());
        ArmedDeadline {
            owner: words[0],
            construction: self.construction.take().unwrap(),
            time: exact_engine_api::Deadline {
                now_ms: f64::from_bits(words[1]),
                at_ms: f64::from_bits(words[2]),
                tolerance_ms: f64::from_bits(words[3]),
            },
        }
    }
}
impl Session {
    pub fn install_live_clock(&mut self) {
        let clock = self.deadline.clock.clone();
        if !clock.edit(|st| k::ah_deadlines_install_live_clock(st, false).unwrap()) {
            return;
        }
        let accepted =
            self.engine.live_clock(Box::new(move || clock.now_ms())) == Verdict::Accepted;
        self.deadline
            .clock
            .edit(|st| k::ah_deadlines_install_live_clock(st, accepted).unwrap());
    }
    pub fn set_clock_paused(&mut self, paused: bool) {
        let clock = &self.deadline.clock;
        clock.edit(|st| k::ah_deadlines_set_clock_paused(st, paused, clock.sample()[1]).unwrap());
        let scheduled = clock.state.get()[6];
        self.deadline.release(scheduled);
    }
    pub fn set_clock_paused_for_test(&mut self, paused: bool) {
        self.set_clock_paused(paused)
    }
    pub fn set_test_clock_ms(&mut self, ms: f64) {
        self.install_live_clock();
        self.deadline
            .clock
            .edit(|st| k::ah_deadlines_set_test_clock_ms(st, ms.to_bits()).unwrap());
    }
    pub fn next_deadline(&mut self) -> Option<ScheduledDeadline> {
        let next = self.engine.armed_deadline();
        self.deadline.construction = next.map(|a| a.construction);
        let (owner, now, due, tolerance) = next.map_or((0, 0, 0, 0), |a| {
            (
                a.owner,
                a.time.now_ms.to_bits(),
                a.time.at_ms.to_bits(),
                a.time.tolerance_ms.to_bits(),
            )
        });
        assert!(k::ah_alarm_stage(
            &mut self.deadline.arm,
            next.is_some(),
            owner,
            now,
            due,
            tolerance
        )
        .unwrap());
        let mut words = [0; 3];
        let present = k::ah_alarm_read(&self.deadline.arm, &mut words).unwrap();
        let [token, now, due] = words;
        let mut out = [0; 3];
        let clock = &self.deadline.clock;
        let n = clock.edit(|st| {
            k::ah_deadlines_next_deadline(st, present, token, now, due, clock.read(), &mut out)
                .unwrap()
        });
        if n == 0 {
            return None;
        }
        Some(ScheduledDeadline {
            at_ms: f64::from_bits(out[0]),
            delay_ms: f64::from_bits(out[1]),
            token: out[2],
        })
    }
    pub fn wake_deadline(&mut self, token: u64, loader_now_ms: u64) -> WakeOutcome {
        let clock = self.deadline.clock.clone();
        let mut op =
            clock.edit(|st| k::ah_deadlines_wake_deadline(st, token, loader_now_ms).unwrap());
        loop {
            let state = clock.state.get();
            let mut verdict = None;
            let response = match op {
                0 | 8 | 9 => {
                    self.deadline.release(state[6]);
                    return match op {
                        8 => WakeOutcome::Ran,
                        9 => WakeOutcome::Refused,
                        _ => WakeOutcome::Ignored,
                    };
                }
                1 | 6 => self.engine.next_turn_index(),
                2 | 5 => {
                    verdict = Some(self.engine.run());
                    code(verdict.as_ref().unwrap())
                }
                3 => self
                    .engine
                    .deadline()
                    .map_or(state[8], |d| d.now_ms.to_bits()),
                4 => {
                    verdict = Some(
                        self.engine
                            .post_deadline(self.deadline.take(token), f64::from_bits(state[14])),
                    );
                    code(verdict.as_ref().unwrap())
                }
                7 => {
                    self.pump_loader(state[11]);
                    0
                }
                _ => unreachable!(),
            };
            op = clock
                .edit(|st| k::ah_deadline_step(st, op as u32, response, clock.read()).unwrap());
            let failure = clock.state.get()[13];
            if failure != state[13] {
                let v = verdict.unwrap();
                self.error.set(failure as u32, v as u32, "", "");
            }
        }
    }
}
