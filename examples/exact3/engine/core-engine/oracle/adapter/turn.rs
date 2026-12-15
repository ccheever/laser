    fn record_with_arrival(
        &mut self,
        cause: Cause,
        verdict: Verdict,
        writes: Vec<Write>,
        arrival: Option<Arrival>,
    ) {
        let mut input = Some((cause, writes));
        let mut effects = None;
        let mut index = None;
        #[cfg(all(feature = "development", not(exact_core_no_std), not(exact_core_product)))]
        let mut count = None;
        let mut step = 0;
        loop {
            step = ce_bindings::ce_turn_next(
                step, cfg!(not(exact_core_no_std)), cfg!(feature = "development"),
                cfg!(exact_core_product), verdict == Verdict::Accepted,
                verdict == Verdict::CommitRefused,
            ).unwrap();
            match step {
                0 => return,
                1 => effects = Some(self.work_events()),
                2 => index = Some(self.recorded()),
                #[cfg(all(feature = "development", not(exact_core_no_std), not(exact_core_product)))]
                3 => count = Some(input.as_ref().unwrap().1.len()),
                4 => {
                    let (cause, writes) = input.take().unwrap();
                    journal::record_with_arrival(
                        &mut self.log.turns, index.unwrap(), &self.url, cause, verdict,
                        writes, effects.take().unwrap(), arrival,
                    );
                }
                #[cfg(all(feature = "development", not(exact_core_no_std), not(exact_core_product)))]
                5 => self.record_dev_detail(index.unwrap(), None, None, count.unwrap()),
                #[cfg(not(exact_core_no_std))]
                6 => self.timing.arm.commit_arrival(arrival),
                #[cfg(not(exact_core_no_std))]
                7 => self.retire_clock_arm(),
                other => panic!("invalid turn action {other}"),
            }
        }
    }
