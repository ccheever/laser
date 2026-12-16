// Only a projection of one event crosses the call. No Rust queue survives.
struct Queue(std::cell::RefCell<crate::queue::host::Session>);

impl Default for Queue {
    fn default() -> Self {
        let mut owner = crate::queue::host::Session::new(1).unwrap();
        owner.create(0).unwrap();
        Self(owner.into())
    }
}

impl Drop for Queue {
    fn drop(&mut self) {
        self.0.get_mut().destroy(0).unwrap()
    }
}

#[cfg(any(test, feature = "timer"))]
impl Queue {
    fn calibrate(&mut self, value: f64) {
        assert!(self.0.get_mut().calibrate(0, value.to_bits()).unwrap());
    }
    fn base(&self) -> f64 {
        f64::from_bits(self.0.borrow_mut().base(0).unwrap())
    }
    fn len(&self) -> usize {
        self.0.borrow_mut().count(0).unwrap() as usize
    }
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn held(&self, node: u32, generation: u32) -> bool {
        self.0.borrow_mut().held(0, node, generation).unwrap()
    }
    fn push_back(&mut self, a: Arrival) {
        let (meta, bytes) = match a {
            Arrival::Input { at, target, input } => {
                let (tag, extra, detail, payload) = match input {
                    Event::Press { .. } => (1, 0, 0, vec![]),
                    Event::Text { text, .. } => (2, 0, 0, text.into_bytes()),
                    #[cfg(exact_native)]
                    Event::Native {
                        kind,
                        request,
                        value,
                        ..
                    } => (5, request, kind as u64, value.into_bytes()),
                    _ => unreachable!(),
                };
                (
                    [
                        tag,
                        at.to_bits(),
                        target.revision,
                        target.node.into(),
                        target.generation.into(),
                        extra,
                        detail,
                        0,
                    ],
                    payload,
                )
            }
            Arrival::Scroll {
                at,
                record: r,
                value,
            } => (
                [
                    3,
                    at.to_bits(),
                    r.revision,
                    r.node.into(),
                    r.node_generation.into(),
                    r.session,
                    (u64::from(r.kind) << 32) | u64::from(r.phase),
                    r.generation.into(),
                ],
                value,
            ),
            Arrival::Wake(at) => ([4, at.to_bits(), 0, 0, 0, 0, 0, 0], vec![]),
            #[cfg(test)]
            Arrival::Interval(dt) => ([6, dt.to_bits(), 0, 0, 0, 0, 0, 0], vec![]),
        };
        assert!(
            self.0.get_mut().push(0, &meta, &bytes).unwrap(),
            "arrival allocation failed"
        );
    }
    fn take(&mut self) -> Arrival {
        let q = self.0.get_mut();
        let mut value = vec![0; q.size(0).unwrap() as usize];
        let mut m = [0; 8];
        assert!(q.pop(0, &mut m, &mut value).unwrap());
        let at = f64::from_bits(m[1]);
        let node = m[3] as u32;
        let target = Target::new(m[2], node, m[4] as u32);
        match m[0] {
            1 => Arrival::Input {
                at,
                target,
                input: Event::Press { node },
            },
            2 => Arrival::Input {
                at,
                target,
                input: Event::Text {
                    node,
                    text: String::from_utf8(value).unwrap(),
                },
            },
            3 => Arrival::Scroll {
                at,
                record: Observation {
                    revision: m[2],
                    node,
                    node_generation: m[4] as u32,
                    session: m[5],
                    kind: (m[6] >> 32) as u32,
                    phase: m[6] as u32,
                    generation: m[7] as u32,
                    value_count: value.len() as u32,
                    ..Default::default()
                },
                value,
            },
            4 => Arrival::Wake(at),
            #[cfg(exact_native)]
            5 => Arrival::Input {
                at,
                target,
                input: Event::Native {
                    target,
                    kind: exact_scene::NativeEvent::of(m[6] as u32).unwrap(),
                    request: m[5],
                    value: String::from_utf8(value).unwrap(),
                },
            },
            #[cfg(test)]
            6 => Arrival::Interval(at),
            _ => unreachable!(),
        }
    }
}

#[cfg(any(test, feature = "timer"))]
impl Presentation {
    fn settle(&mut self) -> bool {
        let mut state = [0; 2];
        let mut success = true;
        loop {
            match ao_drain(&mut state, !self.clock.waiting.is_empty(), success).unwrap() {
                1 => {
                    let a = self.clock.waiting.take();
                    success = self.arrive(a);
                    #[cfg(test)]
                    if !success && self.clock.seed == Some(Seed::StopAtRefusal) {
                        assert!(self.clock.waiting.0.get_mut().cancel(0).unwrap());
                    }
                }
                2 => self.checkpoint(3),
                3 => return self.run(),
                4 => return true,
                5 => {
                    self.checkpoint(4);
                    return false;
                }
                _ => unreachable!(),
            }
        }
    }
}

fn scroll(
    session: u64,
    generation: u32,
    t: Target,
    offset: f64,
    maximum: f64,
    completed: bool,
) -> (Observation, Vec<u8>) {
    let mut buf = vec![0; 701];
    let mut h = [0; 10];
    assert_eq!(
        ea_scroll(
            session,
            generation,
            t.revision,
            t.node,
            t.generation,
            offset.to_bits(),
            maximum.to_bits(),
            completed,
            &mut buf,
            &mut h
        )
        .unwrap(),
        0
    );
    buf.truncate(h[9] as usize);
    (
        Observation {
            session: h[0],
            revision: h[1],
            generation: h[2] as u32,
            node: h[3] as u32,
            node_generation: h[4] as u32,
            kind: h[6] as u32,
            phase: h[7] as u32,
            value_count: h[9] as u32,
            ..Default::default()
        },
        buf,
    )
}

// The timer fixture injects a queued event through this private test hook.
#[cfg(test)]
impl Presentation {
    fn verdict(
        &mut self,
        remedy: &str,
        f: impl FnOnce(&mut exact_engine_origin::Collecting) -> Verdict,
        accepted: &[Verdict],
    ) -> bool {
        assert_eq!(accepted, &[Verdict::Queued]);
        self.dispatch_verdict(remedy, f, 3)
    }
}

#[cfg(exact_native)]
fn dialog_action(action: exact_engine_api::DialogAction) -> u32 {
    use exact_engine_api::DialogAction::*;
    ao_dialog(match action {
        ShowModal => 1,
        Close => 2,
        Show | Hide | Toggle => 0,
    })
    .unwrap()
}

// The timer fixture emits no dialog commands. Exercise the installed
// conversion separately against the original two delivery predicates.
#[cfg(all(test, exact_native))]
#[test]
fn dialog_delivery() {
    use exact_engine_api::DialogAction::*;
    for action in [Show, Hide, Toggle, ShowModal, Close] {
        let tag = dialog_action(action);
        assert_eq!(tag != 0, matches!(action, ShowModal | Close));
        assert_eq!(tag == 1, action == ShowModal);
    }
}

// A timed view shares its owner with the FIFO. Untimed views also need
// pending error storage. Only the last published C loan lives in Rust.
impl Presentation {
    fn messages(&mut self) -> &mut crate::queue::host::Session {
        #[cfg(any(test, feature = "timer"))]
        let state = &mut self.clock.waiting;
        #[cfg(not(any(test, feature = "timer")))]
        let state = &mut self.pending;
        state.0.get_mut()
    }

    fn error_bytes(&mut self, consume: bool) -> Vec<u8> {
        let q = self.messages();
        let mut bytes = vec![0; q.error_size(0).unwrap() as usize];
        assert!(q.read_error(0, consume, &mut bytes).unwrap());
        bytes
    }

    fn note(&mut self, text: String) {
        assert!(self.messages().note(0, text.as_bytes()).unwrap());
        #[cfg(test)]
        self.observe_error();
    }

    #[cfg(any(test, feature = "timer"))]
    fn checkpoint(&mut self, action: u32) {
        assert!(self.messages().checkpoint(0, action).unwrap());
        #[cfg(test)]
        self.observe_error();
    }

    // timer.rs directly reads and takes the private String. Production
    // has no such field and the adapter never makes a decision from it.
    #[cfg(test)]
    fn observe_error(&mut self) {
        self.error = String::from_utf8(self.error_bytes(false)).unwrap();
    }
}
