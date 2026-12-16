use super::*;

pub(super) unsafe fn input(
    raw: *mut c_void,
    tag: u32,
    t: Target,
    shown: ShownIdentity,
    kind: u32,
    request: u64,
    bytes: *const u8,
    len: usize,
    queued: &mut bool,
) -> bool {
    let s = &mut *raw.cast::<ImageSession>();
    *queued = false;
    let mut last = 0;
    let mut value: Option<Result<Event, String>> = None;
    loop {
        last = k::aim_input_step(tag, last, value.as_ref().is_some_and(Result::is_ok)).unwrap();
        match last {
            1 => {
                value = Some(read(bytes, len).map(|text| Event::Text {
                    node: t.node,
                    text: text.into(),
                }))
            }
            #[cfg(exact_native)]
            2 => {
                value = Some(s.base.engine().and_then(|e| {
                    exact_apple_session::captured_session::native_input(
                        t,
                        kind,
                        request,
                        bytes,
                        len,
                        e.engine.key_payload_bound(),
                    )
                }))
            }
            3 => {
                return s.post_shown::<false>(
                    shown,
                    t,
                    Event::Press { node: t.node },
                    #[cfg(exact_native)]
                    false,
                    queued,
                )
            }
            4 => {
                return s.post_shown::<false>(
                    shown,
                    t,
                    value.unwrap().unwrap(),
                    #[cfg(exact_native)]
                    true,
                    queued,
                )
            }
            #[cfg(exact_native)]
            5 => return s.post_native(shown, t, value.unwrap().unwrap(), queued),
            6 => return s.base.record(Err(value.unwrap().unwrap_err())),
            _ => unreachable!(),
        }
    }
}

// Borrow the posted list only after K accepts the reservation. K chooses
// every transfer, including whether the final slot holds a surrogate.
fn transfer(s: &mut ImageSession, event: Event, surrogate: bool) -> Result<Option<Event>, String> {
    let e = s.base.engine()?;
    let verdict = reserve_input(e, s.pending.len(), event);
    if k::aim_transfer(verdict as u32, surrogate, 0, 0).unwrap() == 4 {
        return Err(post_error(verdict));
    }
    let posted = e.engine.take_posted_events();
    let count = posted.len().try_into().unwrap();
    let mut batch = posted.into_iter();
    let mut tail = None;
    for i in 0..=count {
        match k::aim_transfer(verdict as u32, surrogate, count, i).unwrap() {
            1 => s.pending.push_back(Pending::Engine(batch.next().unwrap())),
            2 => tail = batch.next(),
            3 => drop(batch.next().unwrap()),
            5 => return Ok(tail),
            _ => unreachable!("queued input is absent"),
        }
    }
    unreachable!()
}

impl ImageSession {
    pub(super) fn post_pending(
        &mut self,
        event: Event,
        pending: impl FnOnce(Event) -> Pending,
    ) -> bool {
        let result =
            transfer(self, event, false).map(|tail| self.pending.push_back(pending(tail.unwrap())));
        self.base.record(result)
    }

    #[cfg(exact_native)]
    pub(super) fn post_native(
        &mut self,
        shown: ShownIdentity,
        target: Target,
        event: Event,
        queued: &mut bool,
    ) -> bool {
        *queued = false;
        let same = admission::same(self.pending.shown(), shown);
        let mut last = 0;
        let mut key = false;
        let mut native = false;
        let mut bound = None;
        let mut error = None;
        let mut secure = false;
        loop {
            last = k::aim_native_step(
                last,
                same,
                native,
                key,
                bound.is_some(),
                error.is_none(),
                secure,
            )
            .unwrap();
            match last {
                1 => {
                    if let Event::Native { kind, .. } = &event {
                        native = true;
                        key = *kind == exact_core_scene::NativeEvent::Key;
                        match self.base.engine() {
                            Ok(e) => bound = e.engine.key_payload_bound(),
                            Err(e) => error = Some(e),
                        }
                    }
                }
                2 => {
                    let Event::Native { kind, value, .. } = &event else {
                        unreachable!()
                    };
                    error = bound.unwrap()(*kind, value.len()).err().map(str::to_owned);
                }
                3 => error = transfer(self, Event::Press { node: target.node }, true).err(),
                4 => return true,
                5 => return self.base.record(Err(message(12, Verdict::Idle))),
                6 => return self.base.record(Err(error.unwrap())),
                7 => secure = self.shown_field_secure(target),
                8 | 9 => {
                    self.pending
                        .push_back(Pending::Shown(shown, target, event, last == 9));
                    *queued = true;
                    return true;
                }
                _ => unreachable!(),
            }
        }
    }

    #[cfg(exact_native)]
    pub(super) fn shown_field_secure(&self, t: Target) -> bool {
        let s = self.images.producer.snapshot();
        let row = s.item(t.node);
        let hint = s
            .row::<scene::FieldHints>(t.node)
            .map_or(0, |(field, _)| field.secure);
        k::aim_privacy(
            row.is_some(),
            t.generation,
            row.map_or(0, |i| i.node.generation),
            hint,
        )
        .unwrap()
    }

    pub(super) fn accepts_shown_target(&mut self, t: Target) -> bool {
        let held = scene::Target::new(t.revision, t.node, t.generation);
        let ok = self.images.producer.snapshot().resolve(&held).is_ok();
        let mut generation = None;
        let mut queried = false;
        loop {
            match k::aim_resolve(
                ok,
                queried,
                generation.is_some(),
                t.generation,
                generation.unwrap_or(0),
            )
            .unwrap()
            {
                1 => {
                    generation = self
                        .base
                        .engine()
                        .ok()
                        .and_then(|e| e.engine.node_generation(t.node));
                    queried = true;
                }
                2 => return true,
                3 => return false,
                _ => unreachable!(),
            }
        }
    }
}
