    fn apply(&mut self, state: &State, pages: bool) {
        let active = self.trace.borrow().active;
        let count = self.world.capabilities.len();
        assert_eq!(count, state.capabilities.len());
        let mut replaced = None;
        let mut resources = None;
        let mut queued = None;
        let mut args = None;
        let mut content = None;
        let (mut phase, mut slot) = (0, 0);
        loop {
            let effect = k::gc_history_apply_next(phase, slot, count as u64, pages, active, true).unwrap();
            (phase, slot) = (effect.phase, effect.slot);
            match phase {
                1 => replaced = Some(self.world.store.install(&state.store)),
                2 => {
                    let mut old = std::mem::take(&mut self.queued);
                    if self.world.store.work().fault(Fault::ReleaseBeforeState) {
                        replaced = None;
                        old.clear();
                    }
                    queued = Some(old);
                }
                3 => {
                    let revision = self.world.store.mark();
                    resources = Some(self.world.resources.restore(&state.resources, revision));
                    self.world.scratch.begin();
                    self.world.tick = state.tick;
                    self.world.seed = state.seed;
                    *self.world.outbox.get_mut() = state.outbox.clone();
                    self.world.breaks.get_mut().clear();
                    self.world.hier.resume();
                    self.epochs.start_over(revision, &self.world.hier);
                }
                4 => {
                    self.input = Input::resume(state.input.clone());
                    self.input.moves = state.moves.clone();
                    self.input.anchors = state.anchors.clone();
                    self.queued = state.queued.clone();
                    content = Some(std::mem::replace(&mut self.content, state.content.clone()));
                    #[cfg(debug_assertions)]
                    if self.world.resources.fault(crate::ContentFault::ResolveOnRestore) {
                        for (id, digest) in self.content_digests() {
                            self.resolve_content(id, digest).unwrap();
                        }
                    }
                }
                5 => {
                    self.args_paused = state.args_paused;
                    self.folded = state.folded;
                    self.refresh_pause();
                }
                6 => {
                    let log = state.queued_log.clone();
                    #[cfg(test)]
                    let log = if self.trace_fault == 2 {
                        let mut old = self.trace.borrow().log.clone();
                        Rc::make_mut(&mut old).truncate(log.len());
                        old
                    } else { log };
                    self.trace.borrow_mut().log = log;
                    Rc::make_mut(&mut self.trace.borrow_mut().log)
                        .retain(|(_, tick, _)| k::gc_history_restore_input(tick.0, self.confirmed).unwrap());
                }
                7 => {
                    args = Some(std::mem::replace(&mut self.args, state.args.clone()));
                    self.content_args = state.content_args.clone();
                }
                8 => self.world.capabilities[slot as usize].restore(&*state.capabilities[slot as usize]),
                9 => {
                    self.looks.clear();
                    self.scopes.stale = true;
                    self.world.posed = self.world.store.revision();
                    self.world.boundary();
                    break;
                }
                _ => panic!("restore stopped before publication"),
            }
        }
        let mut resources = ManuallyDrop::new(resources);
        let mut args = ManuallyDrop::new(args);
        let mut queued = ManuallyDrop::new(queued);
        let mut content = ManuallyDrop::new(content);
        loop {
            let effect = k::gc_history_apply_next(phase, slot, count as u64, pages, active, true).unwrap();
            phase = effect.phase;
            match phase {
                10 => drop(replaced.take().unwrap()),
                11 => drop(resources.take().unwrap()),
                12 => drop(args.take().unwrap()),
                13 => drop(queued.take().unwrap()),
                14 => drop(content.take().unwrap()),
                15 => break,
                _ => panic!("restore stopped"),
            }
        }
    }
