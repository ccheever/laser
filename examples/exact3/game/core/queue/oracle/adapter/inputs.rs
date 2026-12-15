use super::*;
use crate::queue as k;

fn tag(kind: &InputKind) -> u8 {
    match kind {
        InputKind::Pressed(_) => 0,
        InputKind::Released(_) => 1,
        InputKind::Axis(..) => 2,
        InputKind::Pointer(_) => 3,
        InputKind::Arguments(_) => 4,
        InputKind::Message(_) => 5,
        InputKind::Content { .. } => 6,
        #[cfg(exact_game_two_contacts)]
        InputKind::Contact(..) => 7,
    }
}
impl Sim {
    fn queue_fault(&self) -> u32 {
        #[cfg(debug_assertions)]
        if let Some(f) = self.input.fault {
            return f as u32 + 1;
        }
        0
    }

    pub fn input(&mut self, event: InputEvent) -> Result<(), Refused> {
        self.whole();
        let mut encoded = data::encode(&event);
        // Trace clones preserve raw axis words even when saves canonicalize NaNs.
        if let InputKind::Axis(_, words) = &event.kind {
            let at = encoded.len() - 8;
            for (dst, word) in encoded[at..].chunks_exact_mut(4).zip(words) {
                dst.copy_from_slice(&word.to_bits().to_le_bytes());
            }
        }
        let mut buffered = Writer::new();
        if matches!(event.kind, InputKind::Pressed(_)) {
            self.input.pending.presses.encode(&mut buffered);
            self.input.pending.queue.encode(&mut buffered);
        }
        let t = self.trace.borrow();
        let request = k::gc_sim_input(
            &encoded,
            self.world.tick,
            t.active,
            t.capsule,
            crate::development::DELIVERY,
            buffered.as_bytes(),
            self.queue_fault(),
        )
        .unwrap();
        drop(t);
        let mut args = None;
        match request {
            1 => {
                return Err(Refused::InputBeforeNow {
                    at: event.at,
                    now: self.tick(),
                })
            }
            2 => {
                if let InputKind::Pressed(action) = event.kind {
                    return Err(Refused::PressLimit {
                        player: event.player,
                        action,
                    });
                } else {
                    unreachable!()
                }
            }
            760 => return Err(Refused::Content(crate::development::delivery())),
            761 => return Err(Refused::Content(crate::development::recording())),
            4 => {
                let InputKind::Arguments(bytes) = &event.kind else {
                    unreachable!()
                };
                let decoded = self.decode_args(bytes, &Wire::default());
                match k::gc_queue_finish(
                    request,
                    decoded.is_ok(),
                    self.world.store.work().fault(Fault::AcceptAnyArguments),
                    0,
                )
                .unwrap()
                {
                    10 => return Ok(()),
                    3 => return Err(Refused::Arguments(decoded.err().unwrap())),
                    0 => {
                        let a = decoded.unwrap();
                        args = Some((event.at, a.clone(), self.pause_value(&*a)));
                    }
                    _ => unreachable!(),
                }
            }
            6 => {
                let InputKind::Content { resource, digest } = event.kind else {
                    unreachable!()
                };
                let ops = self.world.schema.registration.content_ops;
                let result = match k::gc_queue_content(ops.is_some()).unwrap() {
                    0 => {
                        (ops.unwrap().edit)(self, resource, digest, event.at).map_err(Refused::from)
                    }
                    496 => Err(Refused::Content(crate::content::not_content(
                        resource,
                        self.world.schema.name(resource).unwrap_or("unknown"),
                    ))),
                    _ => unreachable!(),
                };
                if k::gc_queue_finish(request, false, false, u32::from(result.is_err())).unwrap()
                    != 0
                {
                    return result;
                }
            }
            0 => (),
            _ => panic!("invalid event loan"),
        }
        self.trace_input(&encoded);
        self.install_input(event, &encoded, args);
        let (ticks, bits): (Vec<_>, Vec<_>) =
            self.queued.iter().map(|(t, _, p)| (t.0, *p as u8)).unzip();
        let state = k::gc_queue_pause(
            self.world.tick,
            self.args_paused,
            self.folded,
            &ticks,
            &bits,
        )
        .unwrap();
        self.paused = state.paused;
        self.folded = state.folded;
        Ok(())
    }

    fn install_input(&mut self, event: InputEvent, encoded: &[u8], args: Option<QueuedArgs>) {
        let fault = self.queue_fault();
        let queue = &mut self.input.pending.queue;
        let (ticks, tags): (Vec<_>, Vec<_>) = queue.iter().map(|e| (e.at.0, tag(&e.kind))).unzip();
        let slot = k::gc_queue_position(&ticks, &tags, event.at.0).unwrap();
        self.input
            .moves
            .retain(|held| !k::gc_queue_consume(encoded, &data::encode(held), fault).unwrap());
        queue.insert(slot as u32 as usize, event);
        if let Some(row) = args {
            self.queued.insert((slot >> 32) as usize, row)
        }
    }

    pub fn set_args<A: Data + 'static>(&mut self, args: A) {
        self.whole();
        let same = self.args.is::<A>();
        let payload = if same {
            data::encode(&args)
        } else {
            Vec::new()
        };
        let mut bytes = vec![0; payload.len() + 17];
        let n = k::gc_sim_set_args(&mut bytes, self.world.tick, same, &payload).unwrap();
        assert_ne!(n, u32::MAX, "`set_args` takes the game's own `Args` type");
        let event = data::decode(&bytes[..n as usize]).unwrap();
        if self.world.store.work().fault(Fault::KeepGivenArguments) {
            return self.install_input(event, &bytes, Some((self.tick(), Rc::new(args), false)));
        }
        match self.input(event) {
            Err(Refused::Arguments(error))=>panic!("`set_args` was given a value that `Args::decode` refuses ({error}): make it read what `Args::encode` writes"),
            admitted=>admitted.expect("an event for the next tick is admitted"),
        }
    }

    pub fn send(&mut self, topic: &str, value: impl Data) -> Result<(), Refused> {
        self.whole();
        let payload = data::encode(&value);
        let mut bytes = vec![0; topic.len() + payload.len() + 21];
        let n = k::gc_sim_send(&mut bytes, self.world.tick, topic.as_bytes(), &payload).unwrap();
        self.input(data::decode(&bytes[..n as usize]).unwrap())
    }

    pub fn is_paused(&self) -> bool {
        self.whole();
        let bits = k::gc_sim_is_paused(self.paused, self.queue_fault()).unwrap();
        if bits & 2 != 0 {
            let _ = self.pause_value(&*self.args);
        }
        bits & 1 != 0
    }
    #[cfg(debug_assertions)]
    pub fn inject_input_fault(&mut self, fault: crate::input::InputFault) {
        self.whole();
        match k::gc_sim_inject_input_fault(fault as u32 + 1).unwrap() {
            1 => self.input.volatile = Some(Vec::new()),
            2 => self.pause_backlog = Some(0),
            _ => self.input.fault = Some(fault),
        }
    }

    pub fn record_inputs(&self) -> InputRecording {
        self.install_lease(false, &[]).unwrap()
    }
    pub(super) fn install_lease(
        &self,
        capsule: bool,
        pending: &[u8],
    ) -> Result<InputRecording, Refused> {
        let reuse = false;
        #[cfg(all(test, debug_assertions))]
        let reuse = self.trace_fault == 6;
        match k::gc_queue_begin(&mut self.trace.borrow_mut().live, capsule, pending, reuse).unwrap()
        {
            2 => Ok(InputRecording::new(self.trace.clone())),
            4 => panic!("input recording already owned; finish that recorder first"),
            761 => Err(Refused::Content(crate::development::recording())),
            _ => panic!("recordings exhausted"),
        }
    }
    fn trace_input(&self, event: &[u8]) {
        let mut t = self.trace.borrow_mut();
        let active = t.active;
        #[cfg(test)]
        let active = active || self.trace_fault == 1;
        let used = t.log.len().try_into().unwrap();
        let serial = t.live.serial;
        let plan =
            k::gc_queue_reserve(active, serial, used, event.len().try_into().unwrap()).unwrap();
        assert_eq!(plan.status, 0, "input cursor exhausted");
        if plan.used == used {
            return;
        }
        let log = Rc::make_mut(&mut t.log);
        log.resize(plan.used as usize, 0);
        let result = k::gc_queue_trace(log, used, active, serial, self.world.tick, event).unwrap();
        assert_eq!(result.status, 0);
        t.live.serial = result.serial;
    }
    pub fn input_cursor(&self) -> usize {
        k::gc_sim_input_cursor(&self.trace.borrow().log)
            .unwrap()
            .try_into()
            .unwrap()
    }
    #[cfg(debug_assertions)]
    pub fn input_log_usage(&self) -> (usize, usize) {
        log_usage(&self.trace.borrow().log)
    }
    pub fn inputs_queued(&self, since: usize) -> Result<Vec<(Tick, InputEvent)>, &'static str> {
        self.whole();
        let t = self.trace.borrow();
        let view = k::gc_sim_inputs_queued(&t.log, since as u64).unwrap();
        if view.status == 7 {
            #[cfg(test)]
            if self.trace_fault == 3 {
                panic!("stale cursor")
            }
            return Err("stale input cursor; start again from the log's beginning (0)");
        }
        assert_eq!(view.status, 0);
        let mut r = Reader::new(&t.log[view.first as usize..]);
        let mut rows = Vec::with_capacity(view.count as usize);
        for _ in 0..view.count {
            let _ = r.u64().unwrap();
            rows.push((
                Tick(r.u64().unwrap()),
                data::decode(r.bytes().unwrap()).unwrap(),
            ));
        }
        Ok(rows)
    }
    pub fn release_inputs(&self, through: Tick) {
        let skip = false;
        #[cfg(test)]
        let skip = skip || self.trace_fault == 4;
        let mut t = self.trace.borrow_mut();
        let plan = k::gc_sim_release_inputs(&t.log, through.0, self.confirmed, skip).unwrap();
        assert_eq!(plan.status, 0, "confirm input before releasing its log");
        Rc::make_mut(&mut t.log).drain(..plan.at as usize);
    }
}
