    fn unpaused_steps(&mut self, n: u64) -> u64 {
        #[cfg(debug_assertions)]
        let backlog = self.pause_backlog;
        #[cfg(not(debug_assertions))]
        let backlog: Option<u64> = None;
        let r = k::gc_history_steps(n, self.is_paused(), backlog.is_some(), backlog.unwrap_or(0)).unwrap();
        assert!(!r.full, "attempt to add with overflow");
        #[cfg(debug_assertions)]
        if let Some(b) = &mut self.pause_backlog {
            *b = r.deferred;
        }
        r.steps
    }

    pub fn step(&mut self, n: u64) {
        self.whole();
        for _ in 0..self.unpaused_steps(n) {
            let r = k::gc_history_admit(self.is_paused(), self.fork.is_some(), self.fork.unwrap_or(0)).unwrap();
            if r.status == 8 { break; }
            assert!(r.status == 0, "this fork has run the ticks its budget gave it; fork with a larger `ForkBudget::ticks`");
            self.fork = self.fork.map(|_| r.value);
            self.begin();
            self.changing("`tick`", |sim| {
                let mut phase = 0;
                let supplied = sim.world.schema.registration.supplied_ops;
                loop {
                    phase = k::gc_history_effect(1, phase, supplied.is_some(), true).unwrap();
                    match phase {
                        3 => {
                            let tick = Tick(sim.world.tick);
                            if let Some((_, args, paused)) = sim.input.admit(tick, sim.folded, &mut sim.queued) {
                                sim.args = args;
                                sim.args_paused = paused;
                            }
                        }
                        4 => (supplied.unwrap().admit)(&mut sim.content, &mut sim.world),
                        5 => sim.world.scratch.begin(),
                        7 => (sim.calls.tick)(&mut sim.world, &sim.input, &*sim.args),
                        8 => sim.input.finish_tick(),
                        9 => sim.propagate(),
                        10 => {
                            let clock = k::gc_history_publish(sim.world.tick, sim.confirmed, sim.holding).unwrap();
                            assert!(!clock.full, "attempt to add with overflow");
                            sim.world.tick = clock.next;
                            sim.folded = false;
                            sim.refresh_pause();
                            sim.confirmed = clock.confirmed;
                        }
                        11 => sim.world.boundary(),
                        15 => break,
                        _ => panic!("tick interrupted"),
                    }
                }
            });
            self.noted(true);
            if self.world.store.work().fault(Fault::HashInStep) { self.hash(); }
        }
    }

