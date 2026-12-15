fn confirm_content(&mut self, through: Tick, seed: bool) -> Result<(), Error> {
    use grbindings::ffi::*;
    let end = self.recorder.as_ref().map(|r| r.capsule.end_tick().0);
    match gr_confirm(
        through.0,
        self.sim.tick().0,
        end.unwrap_or_default(),
        end.is_some(),
        end.is_some_and(|t| self.checkpoints.contains_key(t)),
    )
    .unwrap()
    {
        998 => return Err(refusal::unrun()),
        999 => return Err(refusal::released()),
        _ => {}
    }
    let flags =
        u32::from(fault!(self, ConfirmBeforeBudget)) | (u32::from(fault!(self, KeepLog)) << 1);
    let mut q = gr_confirmation(through.0, end.unwrap_or_default(), end.is_some(), flags).unwrap();
    let mut candidates = vec![];
    let (mut chain, mut len) = self.recorder.as_ref().map_or((0, 0), |r| (r.chain, r.len));
    loop {
        match q.request {
            0 => return Ok(()),
            1 => crate::recorder::validate_content(
                self.frames
                    .iter()
                    .filter(|(tick, _)| gr_in_span(*tick, q.tick, q.through + 1).unwrap())
                    .flat_map(|(_, frames)| frames)
                    .flat_map(Frame::events),
                seed,
            )?,
            2 => {
                let recorder = self.recorder.as_mut().unwrap();
                let frames = self.frames.get(q.tick).cloned().unwrap_or_default();
                let state = self
                    .checkpoints
                    .get(q.tick + 1)
                    .expect("post-tick checkpoint")
                    .open();
                let grown = recorder.grow((Tick(q.tick), chain, len), frames, &state)?;
                recorder.admit(&grown)?;
                chain = grown.chain;
                len = grown.len;
                candidates.push(Some(grown));
            }
            3 => self.sim.confirm(through).map_err(cause::call)?,
            4 => self
                .recorder
                .as_mut()
                .unwrap()
                .keep(candidates[q.index as usize].take().unwrap()),
            5 => self.sim.release_inputs(through),
            6 => {
                self.frames
                    .retain(|tick, _| gr_history_retain(tick, q.through).unwrap());
                self.checkpoints
                    .retain(|tick, _| gr_history_retain(tick, q.through).unwrap());
            }
            7 => self
                .checkpoints
                .for_each_mut(|_, checkpoint| checkpoint.release_inputs(through)),
            _ => unreachable!(),
        }
        q = gr_confirmed(&q, 0).unwrap();
    }
}
