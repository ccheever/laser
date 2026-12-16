    fn run_next<const SEED: u8>(
        &mut self,
        dispatch: Option<Dispatch>,
    ) -> Result<(Verdict, bool), String> {
        let loaded = self.pending.front();
        let front = loaded.as_ref();
        let action = k::aim_run_step(
            front.is_some(),
            matches!(front, Some(Pending::Shown(..))),
            if cfg!(test) { SEED.into() } else { 0 },
        )
        .unwrap();
        if action == 0 {
            return run_captured(&mut self.base, Engine::run);
        }
        let engine = self.base.engine()?;
        let parked = if action == 3 {
            None
        } else {
            let posted = engine.engine.take_posted_events();
            #[cfg(test)]
            let duplicate = match (action, front) {
                (4, Some(Pending::Shown(_, _, event, ..))) => Some(event.clone()),
                _ => None,
            };
            #[cfg(not(test))]
            let duplicate: Option<Event> = None;
            store::Queue::park(duplicate.into_iter().chain(posted))
        };
        let result = match (action,front.unwrap()) {
            (1|3,Pending::Engine(event)) => {
                let v = engine.post(event.clone());
                if k::aim_run_posted(v as u32).unwrap() {
                    run_captured(&mut self.base, Engine::run)
                } else {
                    Err(post_error(v))
                }
            }
            (2..=4,Pending::Shown(shown, target, event, ..)) => {
                #[cfg(exact_native)]
                let Pending::Shown(_, _, _, secure) = front.unwrap() else {
                    unreachable!()
                };
                #[cfg(test)]
                if action == 3 {
                    let v = engine.post(event.clone());
                    if !k::aim_run_posted(v as u32).unwrap() {
                        return Err(post_error(v));
                    }
                    self.pending.pop_front();
                    return run_captured(&mut self.base, Engine::run);
                }
                run_captured(&mut self.base, |loaded| {
                    dispatch.unwrap()(
                        &self.images,
                        &mut loaded.engine,
                        *shown,
                        *target,
                        event.clone(),
                        #[cfg(exact_native)]
                        *secure,
                    )
                })
            }
            _=>unreachable!("inconsistent queue operation"),
        };
        if action != 3 {
            let engine = &mut self.base.engine()?.engine;
            let events = store::Queue::restore(parked, engine.take_posted_events());
            engine.restore_posted_events(events);
        }
        if k::aim_retire(result.is_ok(), result.as_ref().map_or(0, |r| r.0 as u32)).unwrap() {
            self.pending.pop_front();
        }
        result
    }
    fn run<const SEED: u8>(
        &mut self,
        dispatch: Option<Dispatch>,
        ran: &mut bool,
    ) -> Result<Verdict, String> {
        let (v, recorded) = self.run_next::<SEED>(dispatch)?;
        let op = k::aim_turn(v as u32, *ran, recorded).unwrap();
        *ran = op & 4 != 0;
        if op & 3 == 0 {
            return Err(format!("turn {v:?}; inspect the image input and queue"));
        }
        Ok(v)
    }
    #[cfg(any(not(feature = "shown-archive"), feature = "reports", test))]
    fn drain<const SEED: u8>(
        &mut self,
        dispatch: Option<Dispatch>,
        ran: &mut bool,
    ) -> Result<(), String> {
        loop {
            let count = self.pending.len();
            let posted = if k::aim_query_posted(count as u64).unwrap() {
                self.base.engine()?.engine.posted_len()
            } else {
                0
            };
            if !k::aim_drain(count.try_into().unwrap(), posted.try_into().unwrap()).unwrap() {
                return Ok(());
            }
            self.run::<SEED>(dispatch, ran)?;
        }
    }
