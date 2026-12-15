        let mut state = State {
            queue: Queue {
                words: [0; 54],
                rows: vec![[0; 11]],
                slots: vec![None],
            },
            published: Published::default(),
            url: None,
            #[cfg(test)]
            seed: tests::Seed::None,
            #[cfg(test)]
            active: None,
            #[cfg(test)]
            notified: false,
        };
        let mut init = request(0);
        init[1] = u64::try_from(capacity).unwrap();
        init[2] = sample.is_some() as u64;
        init[3] = cfg!(exact_host_appkit) as u64;
        init[4] = u64::from(!cfg!(debug_assertions));
        if state.step(init).0 != 0 {
            let mut fix = [0; 64];
            let n = k::ew_invalid_capacity(&mut fix).unwrap();
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                String::from_utf8(fix[..usize::try_from(n).unwrap()].to_vec()).unwrap(),
            ));
        }
        let shared = Arc::new(Shared {
            state: Mutex::new(state),
            ready: Condvar::new(),
        });
        let thread = shared.clone();
        let handle = std::thread::Builder::new()
            .name("exact.engine".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let mut e = construct(Mailbox {
                        shared: thread.clone(),
                    });
                    let publish = |e: &mut E, c| publish(&thread, e, c, &wake, &output);
                    publish(&mut e, Completion::Quiet);
                    loop {
                        let mut s = thread.state.lock().unwrap();
                        let (action, y) = loop {
                            let response = s.step(request(18));
                            if response.0 != 32 {
                                break response;
                            }
                            s = thread.ready.wait(s).unwrap();
                        };
                        match action {
                            37 => break,
                            38 => {
                                drop(s);
                                publish(&mut e, Completion::Quiet);
                                continue;
                            }
                            39 => (),
                            _ => unreachable!(),
                        }
                        let (_, call) = s.queue.slots[index(y[0])].take().unwrap();
                        thread.ready.notify_all();
                        drop(s);
                        let v = match (y[2], call) {
                            (1..=4, Call::Post(event, arrival)) => {
                                let v = match e.post_worker(event, arrival) {
                                    Ok(v) => v,
                                    Err(event) => match dispatch(0, arrival.is_some() as u32) {
                                        43 => {
                                            post_at.unwrap()(&mut e, event, arrival.unwrap().ms())
                                        }
                                        44 => e.post(event),
                                        _ => unreachable!(),
                                    },
                                };
                                if dispatch(1, v as u32) == 42 {
                                    e.run()
                                } else {
                                    v
                                }
                            }
                            (5, Call::Deliver(c, r)) => e.deliver(&c, r),
                            (6..=10, Call::Window(event)) => {
                                match dispatch(2, window.is_some() as u32) {
                                    45 => window.unwrap()(&mut e, event),
                                    code => verdict(code),
                                }
                            }
                            (11, Call::Resize(v)) => e.resize(v),
                            (12, Call::Acknowledge(a)) => e.acknowledge(a),
                            (13, Call::Refuse(a)) => e.refuse(a),
                            (14, Call::Open(url)) => {
                                let result = e.open(&url);
                                publish(&mut e, Completion::Opened(result));
                                continue;
                            }
                            (15, Call::Sync(q, tx)) => {
                                let answer = e.sync(q);
                                publish(&mut e, Completion::Quiet);
                                let _ = tx.send(answer);
                                continue;
                            }
                            (16, Call::Turns(from, tx)) => {
                                let answer = e.turns(from);
                                publish(&mut e, Completion::Quiet);
                                let _ = tx.send(answer);
                                continue;
                            }
                            _ => unreachable!(),
                        };
                        publish(&mut e, Completion::Verdict(v));
                    }
                    while dispatch(3, e.retire_step() as u32) == 41 {
                        std::thread::yield_now();
                    }
                }));
                let mut s = thread.state.lock().unwrap();
                let (notify, release) = s.publish_terminal(result.is_err());
                thread.ready.notify_all();
                drop(s);
                if notify {
                    wake();
                }
                drop(release);
            })?;
        Ok(Self {
            mailbox: Mailbox { shared },
            engine: PhantomData,
            sample,
            handle: Some(handle),
        })
    }
    pub fn mailbox(&self) -> Mailbox<E::Capability> {
        self.mailbox.clone()
    }
    fn send(&self, op: u64, mut call: Call<E::Capability>) -> Result<Sequence, Verdict> {
        let mut x = request(op);
        if let Call::Post(Event::Observed { record: r, .. }, _) = &call {
            x[1..8].copy_from_slice(&[
                r.kind as _,
                r.phase as _,
                r.session,
                r.generation as _,
                r.node as _,
                r.node_generation as _,
                r.revision,
            ]);
        }
        let mut s = self.shared.state.lock().unwrap();
        loop {
            let (status, y) = s.step(x);
            match status {
                32 => s = self.shared.ready.wait(s).unwrap(),
                33 => {
                    x[8] = 1;
                    x[9] = self.sample.as_ref().unwrap()().to_bits();
                }
                35 | 36 => {
                    if y[2] != 0 {
                        let Call::Post(_, at) = &mut call else {
                            unreachable!()
                        };
                        *at = Some(Arrival::try_from(f64::from_bits(!y[2])).unwrap());
                    }
                    s.store(y, call);
                    if status == 35 {
                        self.shared.ready.notify_one();
                    }
                    #[cfg(test)]
                    let seed = s.seed;
                    drop(s);
                    #[cfg(test)]
                    if seed == tests::Seed::Wait && y[1] != 0 {
                        self.turns(0)?;
                    }
                    return Ok(y[1]);
                }
                code => return Err(verdict(code)),
            }
        }
    }
    pub fn post(&self, event: Event) -> Result<Sequence, Verdict> {
        self.send(1, Call::Post(event, None))
    }
    pub fn post_reserving_slot(&self, event: Event) -> Result<Sequence, Verdict> {
        self.send(2, Call::Post(event, None))
    }
    pub fn post_scroll_coalesced(&self, event: Event) -> Result<Sequence, Verdict> {
        self.send(3, Call::Post(event, None))
    }
    pub fn post_scroll_or_wake(&self, event: Event) -> Result<Sequence, Verdict> {
        self.send(4, Call::Post(event, None))
    }
    pub fn deliver(&self, capability: E::Capability, reply: Reply) -> Result<Sequence, Verdict> {
        self.send(5, Call::Deliver(capability, reply))
    }
    pub fn deliver_pending(
        &self,
        pending: &mut VecDeque<(E::Capability, Reply)>,
    ) -> Result<(), Verdict> {
        let mut s = self.shared.state.lock().unwrap();
        let mut x = request(17);
        loop {
            x[1] = u64::try_from(pending.len()).unwrap();
            let (action, y) = s.step(x);
            match action {
                35 => {
                    let (c, r) = pending.pop_front().unwrap();
                    s.store(y, Call::Deliver(c, r));
                }
                0 => {
                    if y[0] != 0 {
                        self.shared.ready.notify_one();
                    }
                    return Ok(());
                }
                code => return Err(verdict(code)),
            }
        }
    }
    pub fn set_window_page(
        &self,
        focused: bool,
        kept: bool,
        restores: u16,
    ) -> Result<Sequence, Verdict> {
        self.send(
            6,
            Call::Window(WindowEvent::Page {
                focused,
                kept,
                restores,
            }),
        )
    }
    pub fn set_presented_dialogs(&self, open: Vec<Node>) -> Result<Sequence, Verdict> {
        self.send(7, Call::Window(WindowEvent::PresentedDialogs(open)))
    }
    #[cfg(exact_host_appkit)]
    pub fn set_text_scale(&self, scale: f32) -> Result<Sequence, Verdict> {
        self.send(8, Call::Window(WindowEvent::TextScale(scale)))
    }
    #[cfg(any(exact_host_appkit, test))]
    pub fn update_owner(
        &self,
        owner: ContentOwnerId,
        sample: Option<OwnerSample>,
    ) -> Result<Sequence, Verdict> {
        self.send(9, Call::Window(WindowEvent::Owner(owner, sample)))
    }
    pub fn resize_with_insets(
        &self,
        viewport: Viewport,
        insets: SafeAreaInsets,
    ) -> Result<Sequence, Verdict> {
        self.send(
            10,
            Call::Window(WindowEvent::ResizeWithInsets(viewport, insets)),
        )
    }
    pub fn resize(&self, viewport: Viewport) -> Result<Sequence, Verdict> {
        self.send(11, Call::Resize(viewport))
    }
    pub fn acknowledge(&self, a: Acknowledgement) -> Result<Sequence, Verdict> {
        self.send(12, Call::Acknowledge(a))
    }
    pub fn refuse(&self, a: Acknowledgement) -> Result<Sequence, Verdict> {
        self.send(13, Call::Refuse(a))
    }
    pub fn open(&self, url: impl Into<String>) -> Result<Sequence, Verdict> {
        self.send(14, Call::Open(url.into()))
    }
    pub fn sync(&self, question: Question) -> Result<Answered, Verdict> {
        let (tx, rx) = mpsc::channel();
        self.send(15, Call::Sync(question, tx))?;
        rx.recv().unwrap_or_else(|_| Err(verdict(dispatch(4, 0))))
    }
    pub fn turns(&self, from: u64) -> Result<Vec<Turn>, Verdict> {
        let (tx, rx) = mpsc::channel();
        self.send(16, Call::Turns(from, tx))?;
        rx.recv().map_err(|_| verdict(dispatch(4, 0)))
    }
    pub fn stop_and_join(mut self) {
        if let Some(handle) = self.handle.take() {
            let mut x = request(29);
            x[1] = 1;
            x[2] = (handle.thread().id() == std::thread::current().id()) as u64;
            let (_, y) = self.shared.state.lock().unwrap().step(x);
            self.shared.ready.notify_all();
            if y[0] != 0 {
                let _ = handle.join();
            }
        }
    }
}
impl<E: Engine> Drop for Worker<E> {
    fn drop(&mut self) {
        self.shared.state.lock().unwrap().step(request(29));
        self.shared.ready.notify_all();
    }
}
#[cfg(test)]
mod tests;
