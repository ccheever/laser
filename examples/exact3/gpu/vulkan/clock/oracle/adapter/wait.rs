    fn wait(
        &mut self,
        wake: &NoticeWake,
        deadline: Option<u64>,
        bound_ns: u64,
    ) -> Result<Wait<()>, String> {
        let called = self.source.now();
        loop {
            let mut state = self.sink.0.lock().unwrap();
            let mut q = state.loan();
            q[28] = wake.interrupted() as u64;
            q[29] = self.source.now();
            q[30] = deadline.is_some() as u64;
            q[31] = deadline.unwrap_or(0);
            q[32] = self.enabled as u64;
            q[33] = match self.source_state {
                SourceState::Closed => 0,
                SourceState::Starting(_) => 1,
                SourceState::Retiring(_) => 2,
                SourceState::Running => 3,
            };
            q[34] = called;
            q[35] = bound_ns;
            q[21] = 10;
            let action = state.rows.exchange(&mut q, &[], &mut []);
            state.apply(&q);
            if action == 1 {
                return Err(state.reason(q[27]));
            }
            drop(state);
            if q[36] != 0 {
                self.source.resume()
            }
            match action {
                2 => return Ok(Wait::Wake),
                3 => return Ok(Wait::Deadline),
                4 => {
                    if let Some(delay) = self.advance_source(None)? {
                        let left = deadline.map_or(delay, |at| {
                            delay.min(Duration::from_nanos(at.saturating_sub(self.source.now())))
                        });
                        self.source.park(Some(left));
                    }
                }
                5 => {
                    return Ok(Wait::Update {
                        target: q[38],
                        period: q[39],
                        kind: TargetKind::Display,
                        binding: (),
                    });
                }
                6 => return Ok(Wait::Rest),
                7 => self.source.park(Some(Duration::from_nanos(q[37]))),
                8 => self.source.park(None),
                9 => continue,
                _ => panic!("bad wait action"),
            }
        }
    }
