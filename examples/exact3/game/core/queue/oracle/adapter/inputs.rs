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
// A provider lends just the tick selected by K. The decoded table
// has the same stable order as the argument subset of pending events.
fn position(n: usize, at: Tick, tick: impl Fn(usize) -> Tick) -> usize {
    let mut search = k::gc_queue_search(n.try_into().unwrap()).unwrap();
    while search.lo != search.hi {
        let reply = tick(search.probe.try_into().unwrap());
        assert!(k::gc_queue_reply(&mut search, reply.0, at.0).unwrap());
    }
    search.lo.try_into().unwrap()
}

fn same_name(a: &str, b: &str) -> bool {
    let mut left = a.as_bytes().chunks(65536);
    let mut right = b.as_bytes().chunks(65536);
    loop {
        match (left.next(), right.next()) {
            (None, None) => return true,
            (a, b) => {
                if !k::gc_queue_name_part(a.unwrap_or_default(), b.unwrap_or_default()).unwrap() {
                    return false;
                }
            }
        }
    }
}

fn press_request(pending: &Pending, player: Player, name: &str, fault: u32) -> u32 {
    let mut names: Vec<&str> = Vec::new();
    let buffered = pending.presses.iter().map(|p| (p.0, p.1.as_str()));
    let queued = pending.queue.iter().filter_map(|e| match &e.kind {
        InputKind::Pressed(n) => Some((e.player, n.as_str())),
        _ => None,
    });
    for (owner, n) in buffered.chain(queued) {
        let same = same_name(name, n);
        let duplicate = names.iter().any(|old| same_name(old, n));
        match k::gc_queue_press_note(
            player.0,
            owner.0,
            same,
            duplicate,
            names.len().try_into().unwrap(),
        )
        .unwrap()
        {
            10 => return 0,
            1 => names.push(n),
            0 => (),
            _ => unreachable!(),
        }
    }
    k::gc_queue_press_limit(names.len().try_into().unwrap(), fault).unwrap()
}

fn stamped(stamp: k::GcQueueStamp, topic: &str, payload: Vec<u8>) -> InputEvent {
    let kind = match stamp.tag {
        4 => InputKind::Arguments(payload),
        5 => InputKind::Message(Inbound {
            topic: topic.into(),
            payload,
        }),
        _ => unreachable!(),
    };
    InputEvent {
        at: Tick(stamp.at),
        player: Player(stamp.player),
        kind,
    }
}

impl Sim {
    fn queue_seed(&self) -> u8 {
        #[cfg(test)]
        {
            self.trace_fault
        }
        #[cfg(not(test))]
        {
            0
        }
    }

    fn queue_fault(&self) -> u32 {
        #[cfg(debug_assertions)]
        if let Some(f) = self.input.fault {
            return f as u32 + 1;
        }
        0
    }

    pub fn input(&mut self, event: InputEvent) -> Result<(), Refused> {
        self.whole();
        let topic = match &event.kind {
            InputKind::Message(m) => &m.topic.as_bytes()[..m.topic.len().min(10)],
            _ => &[][..],
        };
        let t = self.trace.borrow();
        let mut request = k::gc_queue_request(
            event.at.0,
            self.world.tick,
            tag(&event.kind).into(),
            t.active,
            t.capsule,
            crate::development::DELIVERY,
            topic,
        )
        .unwrap();
        drop(t);
        if request == 0 {
            if let InputKind::Pressed(name) = &event.kind {
                request =
                    press_request(&self.input.pending, event.player, name, self.queue_fault());
            }
        }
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
        self.install_input(event, args, false)
    }

    fn install_input(
        &mut self,
        event: InputEvent,
        args: Option<QueuedArgs>,
        bypass: bool,
    ) -> Result<(), Refused> {
        let fault = self.queue_fault();
        let pending = &self.input.pending.queue;
        let slot = position(pending.len(), event.at, |i| pending[i].at);
        let argument = args.map(|value| {
            (
                position(self.queued.len(), event.at, |i| self.queued[i].0),
                value,
            )
        });
        let plan =
            k::gc_queue_effects(bypass, self.trace.borrow().active, self.queue_seed()).unwrap();
        if plan.trace {
            self.trace_input(&event)
        }
        if !self.input.moves.is_empty() && k::gc_queue_pointer(tag(&event.kind).into()).unwrap() {
            let encoded = data::encode(&event);
            self.input
                .moves
                .retain(|held| !k::gc_queue_consume(&encoded, &data::encode(held), fault).unwrap());
        }
        self.input.pending.queue.insert(slot, event);
        if let Some((before, value)) = argument {
            self.queued.insert(before, value)
        }
        if !plan.refresh {
            return Ok(());
        }
        let mut state =
            k::gc_queue_pause(self.world.tick, self.args_paused, self.folded, &[], &[]).unwrap();
        for part in self.queued.chunks(1024) {
            let (ticks, bits): (Vec<_>, Vec<_>) =
                part.iter().map(|(t, _, p)| (t.0, u8::from(*p))).unzip();
            state = k::gc_queue_pause(self.world.tick, state.paused, state.folded, &ticks, &bits)
                .unwrap();
        }
        self.paused = state.paused;
        self.folded = state.folded;
        Ok(())
    }

    pub fn set_args<A: Data + 'static>(&mut self, args: A) {
        self.whole();
        let request = k::gc_queue_args_request(
            self.args.is::<A>(),
            self.world.store.work().fault(Fault::KeepGivenArguments),
        )
        .unwrap();
        assert!(request != 3, "`set_args` takes the game's own `Args` type");
        let payload = data::encode(&args);
        let event = stamped(
            k::gc_queue_stamp(self.world.tick, false).unwrap(),
            "",
            payload,
        );
        if request == 2 {
            return self
                .install_input(event, Some((self.tick(), Rc::new(args), false)), true)
                .unwrap();
        }
        match self.input(event) {
            Err(Refused::Arguments(error))=>panic!("`set_args` was given a value that `Args::decode` refuses ({error}): make it read what `Args::encode` writes"),
            admitted=>admitted.expect("an event for the next tick is admitted"),
        }
    }

    pub fn send(&mut self, topic: &str, value: impl Data) -> Result<(), Refused> {
        self.whole();
        let payload = data::encode(&value);
        self.input(stamped(
            k::gc_queue_stamp(self.world.tick, true).unwrap(),
            topic,
            payload,
        ))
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
        let reuse = k::gc_queue_reuse(self.queue_seed()).unwrap();
        match k::gc_queue_begin(&mut self.trace.borrow_mut().live, capsule, pending, reuse).unwrap()
        {
            2 => Ok(InputRecording::new(self.trace.clone())),
            4 => panic!("input recording already owned; finish that recorder first"),
            761 => Err(Refused::Content(crate::development::recording())),
            _ => panic!("recordings exhausted"),
        }
    }
    fn trace_input(&self, event: &InputEvent) {
        let mut t = self.trace.borrow_mut();
        let plan = k::gc_queue_reserve(true, t.serial, 0, 0).unwrap();
        assert!(plan.status == 0, "input cursor exhausted");
        let mut page = [0; 20];
        let result = k::gc_queue_trace(&mut page, 0, true, t.serial, self.world.tick, &[]).unwrap();
        assert_eq!(result.status, 0);
        Rc::make_mut(&mut t.log).push((page, event.clone()));
        t.live.serial = result.serial;
    }
    pub fn input_cursor(&self) -> usize {
        let t = self.trace.borrow();
        k::gc_sim_input_cursor(
            t.log
                .last()
                .map(|(page, _)| page.as_slice())
                .unwrap_or_default(),
        )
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
        let mut remaining = since as u64;
        let mut rows = Vec::new();
        for (page, event) in t.log.iter() {
            let view = k::gc_queue_page(page, remaining).unwrap();
            assert_eq!(view.status, 0);
            remaining = view.remaining;
            if view.first != 0 {
                rows.push((Tick(view.tick), event.clone()));
            }
        }
        match k::gc_queue_end(remaining, self.queue_seed()).unwrap() {
            0 => Ok(rows),
            7 => Err("stale input cursor; start again from the log's beginning (0)"),
            _ => panic!("stale cursor"),
        }
    }
    pub fn release_inputs(&self, through: Tick) {
        let mut t = self.trace.borrow_mut();
        let skip = k::gc_queue_skip_release(self.queue_seed()).unwrap();
        let plan = k::gc_sim_release_inputs(&[], through.0, self.confirmed, skip).unwrap();
        assert!(plan.status == 0, "confirm input before releasing its log");
        Rc::make_mut(&mut t.log).retain(|(page, _)| {
            k::gc_sim_release_inputs(page, through.0, self.confirmed, skip)
                .unwrap()
                .length
                != 0
        });
    }
}
