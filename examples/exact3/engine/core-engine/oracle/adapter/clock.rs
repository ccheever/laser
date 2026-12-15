    fn drive<T>(&mut self, run: impl FnOnce(&mut E, &mut P) -> T) -> T {
        let selected = self.engine.lifecycle_clock_selected();
        let mut engine = Some(&mut self.engine);
        let mut invoke = Some(run);
        let mut result = None;
        let mut before = 0;
        let mut turns: &[Turn] = &[];
        let mut token = 0;
        loop {
            token = k::ce_clock_next(token, turns.len() as u64, selected).unwrap();
            match token {
                0 => return result.unwrap(),
                1 => before = engine.as_ref().unwrap().next_turn_index(),
                2 | 3 => result = Some(invoke.take().unwrap()(engine.as_mut().unwrap(), &mut self.publisher)),
                4 => turns = engine.take().unwrap().lifecycle_turns_from_mut(before),
                _ => {
                    let turn = &turns[(token - 5) as usize];
                    let (owner, fired, step) = match &turn.cause {
                        Cause::ClockFired(firing) => (firing.arm.owner, true, firing.step),
                        _ => (0, false, None),
                    };
                    loop {
                        let needed = k::ce_clock_turn(
                            &mut self.spent_wakes,
                            owner,
                            fired,
                            step.is_some(),
                            step.is_some_and(|s| s.scheduled_ms.is_some()),
                            turn.verdict == Verdict::Accepted,
                            turn.verdict == Verdict::CommitRefused,
                        ).unwrap();
                        match needed {
                            0 => break,
                            u32::MAX => panic!("invalid wake store"),
                            n => self.spent_wakes.resize(n as usize, 0),
                        }
                    }
                }
            }
        }
    }
