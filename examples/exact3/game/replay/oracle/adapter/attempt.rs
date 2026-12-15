fn accept(&mut self, tick: Tick, frames: Vec<Frame>, advance: bool) -> Result<u64, Error> {
    let before = self.sim.checkpoint();
    let previous = self.frames.insert(tick.0, frames);
    let mut staged = Vec::new();
    let flags = u32::from(fault!(self, SkipRestore))
        | (u32::from(fault!(self, SpinOnPause)) << 1)
        | (u32::from(fault!(self, UnboundedStall)) << 2)
        | (u32::from(fault!(self, KeepRefusedCatchUp)) << 3)
        | (u32::from(fault!(self, KeepRefusedFrame)) << 4);
    let mut state = grbindings::ffi::gr_attempt(
        self.sim.tick().0,
        self.frontier.0,
        tick.0,
        self.frames.len() as u64,
        self.window,
        advance,
        flags,
    )
    .unwrap();
    let mut failure = None;
    loop {
        let effect = match state.request {
            1 => self
                .sim
                .restore(
                    self.checkpoints
                        .get(state.begin)
                        .expect("rollback checkpoint"),
                )
                .map_err(cause::call),
            2 => self.step(&mut staged),
            3 => {
                self.sim.restore(&before).map_err(cause::call)?;
                if state.undo_frame != 0 {
                    match previous {
                        Some(saved) => self.frames.set(tick.0, saved),
                        None => self.frames.erase(tick.0),
                    }
                }
                break;
            }
            4 => {
                if state.rewind != 0 {
                    self.checkpoints.retain(|t, _| t <= state.begin);
                }
                for c in staged {
                    self.checkpoints.set(c.tick().0, c);
                }
                break;
            }
            _ => unreachable!(),
        };
        failure = effect.err();
        state = grbindings::ffi::gr_attempt_result(
            &state,
            self.sim.tick().0,
            failure
                .as_ref()
                .map_or(0, |e| e.code()[1..].parse().unwrap()),
        )
        .unwrap();
    }
    self.frontier = Tick(state.frontier);
    match state.code {
        0 => Ok(state.steps),
        _ if failure.is_some() => Err(failure.unwrap()),
        993 => Err(refusal::stalled(state.failed_tick, state.failed_end)),
        994 => Err(refusal::window_full()),
        _ => unreachable!(),
    }
}
