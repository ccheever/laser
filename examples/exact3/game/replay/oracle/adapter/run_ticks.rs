fn step_inner(&mut self, target: Tick, attempted: &mut Tick) -> Result<(), Error> {
    use grbindings::ffi::*;
    self.bounds(target)?;
    let mut q = gr_run(self.sim.tick().0, target.0, self.ticks_stepped).unwrap();
    let mut record = None;
    loop {
        let mut code = 0;
        match q.request {
            0 => {
                return match q.halted {
                    0 => Ok(()),
                    981 => Err(refusal::before_playback()),
                    982 => Err(refusal::hash_differs(q.tick)),
                    _ => unreachable!(),
                }
            }
            1 => {
                *attempted = Tick(q.tick);
                let r = self.capsule.record(*attempted);
                for e in r.frames.iter().flat_map(crate::Frame::events) {
                    self.sim.input(e.clone()).map_err(cause::call)?;
                }
                record = Some(r);
            }
            2 => self.step_tick()?,
            3 => {
                let r = record.as_ref().unwrap();
                code = gr_boundary(
                    r.hash.is_some(),
                    r.hash.unwrap_or_default(),
                    r.hash.map_or(0, |_| self.sim.hash()),
                    r.emitted.is_some(),
                    r.emitted.unwrap_or_default(),
                    r.emitted.map_or(0, |_| self.sim.emitted_digest()),
                    false,
                )
                .unwrap();
            }
            4 => {
                self.good = self.sim.checkpoint();
                self.keeper.thins = !fault!(self, KeepReplayCheckpoints);
                let (tick, sim) = (self.sim.tick(), &mut self.sim);
                self.keeper.offer(tick, || sim.checkpoint());
            }
            _ => unreachable!(),
        }
        q = gr_run_result(
            &q,
            self.sim.tick().0,
            record.as_ref().is_some_and(|r| r.hash.is_some()),
            false,
            code,
        )
        .unwrap();
        self.ticks_stepped = q.steps;
    }
}
