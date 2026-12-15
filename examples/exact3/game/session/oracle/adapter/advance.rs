    fn advance_by(&mut self, n: u64) -> Result<(), Refusal> {
        self.run_steps(n, None).map(drop)
    }

    fn run_steps(
        &mut self,
        n: u64,
        effects: Option<(
            fn(&mut Self, u64) -> u64,
            fn(&mut Self, u64) -> Result<u64, Refusal>,
        )>,
    ) -> Result<u64, Refusal> {
        let timed = effects.is_some();
        let mut req =
            ffi::gs_advance(n, timed, self.staged, self.arriving, self.arrive.is_some()).unwrap();
        let mut ns = 0;
        let mut failure = None;
        loop {
            let before = self.sim.as_ref().unwrap().tick();
            let result = match req {
                0 => return Ok(ns),
                1 => (self.arrive.as_ref().unwrap().0)(self),
                2 => self.follow(devices::DeviceTurn::advancing(n)),
                3 => self.settle(),
                4 => {
                    self.sync(n);
                    Ok(())
                }
                5 => (self.taped.unwrap().0)(self, n),
                6 => {
                    ns = (effects.unwrap().0)(self, n);
                    Ok(())
                }
                7 => (effects.unwrap().1)(self, n).map(|value| ns = value),
                8 => self.withdraw_if_paused(),
                9 => {
                    self.nudged = ffi::gs_after_advance(self.nudged, n).unwrap();
                    self.deliver();
                    Ok(())
                }
                10 => return Err(reload::staged_advance_refused()),
                11 => return Err(failure.unwrap()),
                _ => unreachable!(),
            };
            failure = result.err();
            let changed = self.sim.as_ref().unwrap().tick() != before;
            let keep = self.seeded(Seed::TimedClockSettled);
            req = ffi::gs_complete(
                &mut self.clock.state,
                req,
                n,
                timed,
                self.taped.is_some(),
                changed,
                failure.is_some(),
                keep,
            )
            .unwrap();
        }
    }
