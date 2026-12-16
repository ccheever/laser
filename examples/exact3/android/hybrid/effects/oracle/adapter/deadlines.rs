use crate::ah_k as k;
use exact_engine_api::{reply_authority::ReplyStamp, Construction, Deadline};
type State = [u64; 21];

pub(crate) struct PauseableClock {
    origin: Instant,
    state: Cell<State>,
}
impl PauseableClock {
    fn read(&self) -> [u64; 2] {
        let d = self.origin.elapsed();
        let mut sample = [0; 2];
        assert!(k::ah_clock_sample(d.as_secs(), d.subsec_nanos(), &mut sample).unwrap());
        sample
    }
    pub(crate) fn now_ms(&self) -> f64 {
        f64::from_bits(k::ah_deadlines_now(&self.state.get(), self.read()[0]).unwrap())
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
    stamp: Option<ReplyStamp>,
}
impl Default for DeadlineState {
    fn default() -> Self {
        Self {
            clock: Rc::new(PauseableClock {
                origin: Instant::now(),
                state: Cell::new({
                    let mut words = [0; 21];
                    words[20] = cfg!(target_arch = "aarch64") as u64;
                    words
                }),
            }),
            stamp: None,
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
        clock.edit(|st| k::ah_deadlines_set_clock_paused(st, paused, clock.read()[1]).unwrap());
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
        let arm = self.engine.armed_deadline();
        self.deadline.stamp = arm.map(|a| a.construction.stamp);
        let (token, now, due) = arm.as_ref().map_or((0, 0, 0), |a| {
            (a.owner, a.time.now_ms.to_bits(), a.time.at_ms.to_bits())
        });
        let mut out = [0; 3];
        let clock = &self.deadline.clock;
        let n = clock.edit(|st| {
            k::ah_deadlines_next_deadline(
                st,
                arm.is_some(),
                token,
                now,
                due,
                clock.read()[0],
                arm.map_or(0, |a| a.construction.session),
                arm.map_or(0, |a| a.construction.generation),
                arm.map_or(0, |a| a.time.tolerance_ms.to_bits()),
                &mut out,
            )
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
                    return match op {
                        8 => WakeOutcome::Ran,
                        9 => WakeOutcome::Refused,
                        _ => WakeOutcome::Ignored,
                    };
                }
                1 | 6 => self.engine.next_turn_index(),
                2 | 5 => {
                    verdict = Some(self.engine.run());
                    k::ah_clock_verdict(verdict.unwrap() as u32).unwrap()
                }
                3 => self
                    .engine
                    .deadline()
                    .map_or(state[8], |d| d.now_ms.to_bits()),
                4 => {
                    let mut arm = [0; 4];
                    clock.edit(|st| {
                        assert!(k::ah_alarm_post(&mut st[6..11], token, &mut arm).unwrap())
                    });
                    verdict = Some(self.engine.post_deadline(
                        ArmedDeadline {
                            construction: Construction {
                                session: state[17],
                                generation: state[18],
                                stamp: self.deadline.stamp.unwrap(),
                            },
                            owner: arm[0],
                            time: Deadline {
                                now_ms: f64::from_bits(arm[1]),
                                at_ms: f64::from_bits(arm[2]),
                                tolerance_ms: f64::from_bits(arm[3]),
                            },
                        },
                        f64::from_bits(state[14]),
                    ));
                    k::ah_clock_verdict(verdict.unwrap() as u32).unwrap()
                }
                7 => {
                    self.pump_loader(state[11]);
                    0
                }
                _ => unreachable!(),
            };
            op = clock
                .edit(|st| k::ah_deadline_step(st, op as u32, response, clock.read()[0]).unwrap());
            let failure = clock.state.get()[13];
            if failure != state[13] {
                let v = verdict.unwrap();
                self.error.set(failure as u32, v as u32, "", "");
            }
        }
    }
}
