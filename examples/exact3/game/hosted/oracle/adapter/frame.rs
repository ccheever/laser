use super::*;
fn inputs(s: &mut Session, messages: impl IntoIterator<Item = Inbound>) -> Result<(), Refusal> {
    let at = s
        .next_tick()
        .ok_or_else(|| err("remount the failed session"))?;
    for m in messages {
        s.input(InputEvent {
            at,
            player: Player(0),
            kind: InputKind::Message(m),
        })
        .map_err(sr)?;
    }
    Ok(())
}
fn deliver(
    s: &mut Session,
    w: &mut Slots,
    post: Option<Post>,
    batch: &[(HostTime, Message<DeviceEvent>)],
) -> Result<(), Refusal> {
    hw_delivery(w, 0, false, 0).unwrap();
    for (_, msg) in batch {
        match msg {
            Message::Device { event, released } => {
                let tag = match event {
                    DeviceEvent::Pad(_, Pad::Joined(_) | Pad::Left) => 3,
                    DeviceEvent::Pad(..) => 2,
                    _ => 1,
                };
                match hw_delivery(w, tag, *released, 0).unwrap() {
                    1 => s.device(event.clone()).map_err(sr)?,
                    2 => {
                        if let DeviceEvent::Pad(index, pad) = event {
                            s.host_pad(*index, *pad).map_err(sr)?;
                        }
                    }
                    _ => (),
                }
            }
            Message::Focus(f) => {
                if hw_delivery(w, 4, *f, 0).unwrap() == 3 {
                    s.device(DeviceEvent::Focus(*f)).map_err(sr)?;
                }
            }
            Message::Post(text) => {
                let (origin, m) = command(w, post, text)?;
                if hw_delivery(w, 5, false, origin as u32).unwrap() == 4 {
                    inputs(
                        s,
                        [
                            Inbound {
                                topic: POST_TOPIC.into(),
                                payload: data::encode(&text.to_string()),
                            },
                            m,
                        ],
                    )?;
                }
            }
        }
    }
    Ok(())
}
impl HostedWorld {
    pub(super) fn enqueue(&mut self, i: Input<'_, DeviceEvent>) -> Result<(), Refusal> {
        self.healthy()?;
        let (kind, view, [x, y, ox, oy, ratio], n) = match &i {
            Input::Post { text, .. } => (5, 0, [0.; 5], text.len()),
            Input::Focus { .. } => (6, 0, [0.; 5], 0),
            Input::Device { event, .. } => match event {
                DeviceEvent::Pad(_, Pad::Axis(_, a)) => (1, 0, [*a as f64, 0., 0., 0., 0.], 0),
                DeviceEvent::Focus(_) => (2, 0, [0.; 5], 0),
                DeviceEvent::Motion([x, y]) | DeviceEvent::Wheel([x, y]) => {
                    (4, 0, [*x, *y, 0., 0., 0.], 0)
                }
                DeviceEvent::Pointer(a) => (
                    3,
                    a.view.0,
                    [a.at[0], a.at[1], a.origin[0], a.origin[1], a.ratio],
                    0,
                ),
                #[cfg(exact_game_two_contacts)]
                DeviceEvent::Contact(_, a) => (
                    3,
                    a.view.0,
                    [a.at[0], a.at[1], a.origin[0], a.origin[1], a.ratio],
                    0,
                ),
                _ => (0, 0, [0.; 5], 0),
            },
        };
        match hw_admit(
            kind,
            view,
            self.life[0],
            x,
            y,
            ox,
            oy,
            ratio,
            self.queue.occupancy().post_bytes as u64,
            n as u64,
        )
        .unwrap()
        {
            1 => return Err(err("supply finite gamepad axis values")),
            2 => return Err(err("send focus as stamped Input::Focus")),
            3 => {
                return Err(err(
                    "supply finite pointer coordinates and scale for the mounted view",
                ));
            }
            4 => return Err(err("supply finite device travel within 2^53")),
            5 => return Err(err("post bytes full; shorten or retry after a tick")),
            6 => {
                if let Input::Post { text, .. } = &i {
                    command(&self.w, self.post, text)?;
                }
            }
            7 => {
                if let Input::Device { at, event } = i {
                    return self.queue.admit_released(at, event);
                }
            }
            _ => (),
        }
        self.queue.admit(i)
    }
    pub(super) fn run(&mut self, c: FrameClock, out: &mut Frame) -> Result<FrameAnswer, Failed> {
        #[cfg(feature = "dev-observer")]
        let started = std::time::Instant::now();
        self.healthy()?;
        let mut a = FrameAnswer {
            next: Next::Rest,
            inputs: Default::default(),
            occupancy: self.queue.occupancy(),
            picture: None,
            max_hz: NonZeroU32::new(self.w[RATE] as u32).unwrap(),
        };
        match hw_frame(
            &mut self.w,
            &self.life,
            c.period,
            c.target.0,
            self.session.arrived(),
            self.session.sim().is_some_and(Sim::is_paused),
        )
        .unwrap()
        {
            0 => return Ok(a),
            1 => {
                return Err(err("bind shaders for the recovered generation before drawing").into());
            }
            2 => return Err(err("supply a positive display period").into()),
            3 => {
                self.session.advance(0).map_err(sr)?;
                *out = self.session.upload().map_err(sr)?;
                a.next = Next::Frame;
                return Ok(a);
            }
            _ => (),
        }
        let hz = self.hz();
        let s = &mut self.session;
        let w = &mut self.w;
        let ticks = w[TICKS];
        let paused = Cell::new(false);
        a.inputs = self.queue.run_until(
            c.began,
            hz,
            u8::try_from(ticks).map_err(|_| err("tick count exceeds queue capacity"))?,
            |_, batch| {
                deliver(s, w, self.post, batch)?;
                let before = s.next_tick();
                let mut step = 0;
                #[cfg(feature = "dev-observer")]
                let mut duration = 0;
                loop {
                    step = hw_tick(w, step, s.next_tick() != before, s.reading()).unwrap();
                    match step {
                        0 => break,
                        1 => inputs(
                            s,
                            [Inbound {
                                topic: ABSENCE_TOPIC.into(),
                                payload: data::encode(&w[DURATION]),
                            }],
                        )?,
                        2 => inputs(s, [(self.absence.unwrap())(w[DURATION])])?,
                        3 => {
                            s.advance(1).map_err(sr)?;
                        }
                        #[cfg(feature = "dev-observer")]
                        4 => duration = s.advance_timed(1).map_err(sr)?,
                        5 => {
                            s.discard_confirmed().map_err(sr)?;
                        }
                        #[cfg(feature = "dev-observer")]
                        6 => self.dev.report(s, duration)?,
                        _ => unreachable!(),
                    }
                }
                paused.set(s.sim().is_some_and(Sim::is_paused));
                Ok(())
            },
            || paused.get(),
        )?;
        a.occupancy = self.queue.occupancy();
        self.flush();
        if self.enabled(6) {
            (self.sound.as_mut().unwrap())(&mut self.session)
        }
        #[cfg(feature = "dev-observer")]
        {
            a.occupancy.entries = self.dev.occupancy(ticks, a.occupancy.entries);
        }
        self.draw(c, out, &mut a).map_err(|why| Failed {
            inputs: a.inputs,
            why,
        })?;
        #[cfg(feature = "dev-observer")]
        self.dev.record(
            &mut self.w,
            u64::try_from(started.elapsed().as_nanos())
                .map_err(|_| err("frame duration exceeds the clock range"))?,
        );
        Ok(a)
    }
    fn draw(&mut self, c: FrameClock, out: &mut Frame, a: &mut FrameAnswer) -> Result<(), Refusal> {
        let mut step = 0;
        let (mut overlay, mut wants, mut rest) = (false, false, false);
        let mut texture = None;
        let mut pending = None;
        loop {
            step = hw_draw(
                &mut self.w,
                step,
                overlay,
                wants,
                texture.is_some(),
                self.session.sim().is_some(),
            )
            .unwrap();
            match step {
                0 => break,
                1 => {
                    self.resize(self.view_facts().unwrap(), true)?;
                }
                2 => overlay = self.overlay.as_ref().unwrap().wants_continuous_frames(),
                3 => wants = self.session.wants_frame(VIEW).map_err(sr)?,
                4 => {
                    let (mut frame, _) = self
                        .session
                        .frame(VIEW, f32::from_bits(self.w[PHASE] as u32))
                        .map_err(sr)?;
                    #[cfg(feature = "dev-observer")]
                    self.dev.count(0, 1);
                    if let Some(Command::Present {
                        target: PresentTarget::Surface { texture: t, .. },
                    }) = frame.commands.pop()
                    {
                        texture = Some(t)
                    }
                    pending = Some(frame);
                }
                5 => return Err(err("finish the view with its mounted picture texture")),
                6 => {
                    let pixels = self.internal_pixels().unwrap();
                    let format = self.format();
                    self.overlay.as_mut().unwrap().on_frame(
                        self.session.sim().unwrap(),
                        texture.unwrap(),
                        pixels,
                        self.life[4],
                        format,
                        pending.as_mut().unwrap(),
                    )?;
                }
                7 => {
                    *out = pending.take().unwrap();
                    a.picture = texture;
                    break;
                }
                _ => unreachable!(),
            }
        }
        step = 0;
        let paused = self.session.sim().is_some_and(Sim::is_paused);
        a.next = loop {
            step = hw_schedule(
                &mut self.w,
                c.target.0,
                c.period,
                paused,
                overlay,
                rest,
                wants,
                step,
            )
            .unwrap();
            match step {
                1 => rest = self.session.rest(!self.queue.is_empty()),
                2 => wants = self.session.wants_frame(VIEW).map_err(sr)?,
                3 => break Next::Rest,
                4 => break Next::Sleep(HostTime(self.w[WAKE])),
                _ => break Next::Frame,
            }
        };
        Ok(())
    }
}
