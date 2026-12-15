fn run(&mut self) -> Verdict {
    let mut action = 0;
    let mut facts = 0;
    let mut queued = None;
    let mut event = None;
    let mut writes = Vec::new();
    let mut due = Verdict::Accepted;
    let mut verdict = Verdict::Idle;
    #[cfg(not(exact_native))]
    let secure = false;
    #[cfg(exact_native)]
    let mut secure = false;
    #[cfg(exact_back_fence_active)]
    let mut fence = None;
    #[cfg(all(
        feature = "development",
        not(exact_core_no_std),
        not(exact_core_product)
    ))]
    let mut aimed = None;
    loop {
        action = ce_bindings::ce_run(action, facts).unwrap();
        match action {
            1 => {
                self.sync_auth_fence();
                queued = self.queue.pop_front();
                if let Some(item) = &queued {
                    facts = 1;
                    #[cfg(exact_back_fence_active)]
                    {
                        fence = self.advance_back_fence_on_pop();
                    }
                    #[cfg(not(exact_core_no_std))]
                    {
                        facts |= u32::from(item.wake.is_some()) << 1;
                    }
                }
            }
            #[cfg(not(exact_core_no_std))]
            2 => {
                let (arm, end) = queued.as_ref().unwrap().wake.unwrap();
                verdict = self.fire_deadline(arm, end);
            }
            3 => {
                let item = queued.as_mut().unwrap();
                let raw = core::mem::replace(&mut item.event, Event::Back);
                #[cfg(not(exact_core_no_std))]
                let admitted = self.admit_shown_input(raw, item.captured);
                #[cfg(exact_core_no_std)]
                let admitted = Ok::<_, Verdict>(raw);
                facts = 0;
                match admitted {
                    Err(v) => verdict = v,
                    Ok(value) => {
                        facts = 1
                            | (u32::from(matches!(value, Event::Clock { .. })) << 1)
                            | (u32::from(self.session.is_some()) << 2)
                            | (u32::from(DATA || SELECT & exact_core_plan::TIMERS != 0) << 4)
                            | (u32::from(item.arrival_ms.is_some()) << 5);
                        #[cfg(not(exact_core_no_std))]
                        {
                            facts |= u32::from(item.arrival.is_some()) << 3;
                        }
                        event = Some(value);
                    }
                }
            }
            #[cfg(not(exact_core_no_std))]
            4 => {
                let item = queued.as_mut().unwrap();
                due = self.settle_timed_arrival(&mut item.arrival, item.order);
            }
            5 => self.live_due(queued.as_ref().unwrap().arrival_ms.unwrap()),
            6 => {
                let Event::Clock { by_ms } = event.as_ref().unwrap() else {
                    unreachable!()
                };
                if let Some(v) = self.clock_due(*by_ms) {
                    facts |= 64;
                    verdict = v;
                }
            }
            7 | 9 | 12 | 13 => {
                #[cfg(not(exact_core_no_std))]
                self.finish_timed_arrival(action == 12);
            }
            8 => {
                facts = 0;
                let value = event.as_mut().unwrap();
                let input = if let Event::Shown {
                    revision,
                    generation,
                    input,
                } = value
                {
                    facts = 1;
                    if let Event::Press { node } | Event::Text { node, .. } = **input {
                        let target = exact_scene::Target::new(*revision, node, *generation);
                        facts |= u32::from(
                            self.displayed(target, exact_scene::Snapshot::accepts_target)
                                .is_some(),
                        ) << 1;
                    }
                    input.as_mut()
                } else {
                    value
                };
                #[cfg(exact_back_fence_active)]
                {
                    facts |= u32::from(fence.is_some()) << 2;
                }
                if facts & 3 != 1 {
                    #[cfg(exact_native)]
                    {
                        secure = queued.as_ref().unwrap().secure || self.secure(input);
                    }
                    #[cfg(all(
                        feature = "development",
                        not(exact_core_no_std),
                        not(exact_core_product)
                    ))]
                    {
                        aimed = self.dev_aim_input(input);
                    }
                    let _ = input;
                }
            }
            #[cfg(exact_back_fence_active)]
            10 => {
                let want = fence.unwrap();
                #[cfg(exact_native)]
                let blocked = self.has_pending_dialog_show();
                #[cfg(not(exact_native))]
                let blocked = false;
                let top = self.back_top_visit();
                facts = u32::from(
                    ce_bindings::ce_back_dropped(
                        blocked,
                        ROUTES,
                        want.is_some(),
                        want.unwrap_or_default(),
                        top.unwrap_or_default(),
                        top.is_some(),
                    )
                    .unwrap(),
                );
                if facts != 0 {
                    self.back_fences.2 = Verdict::Dropped;
                }
            }
            11 => {
                let value = event.as_mut().unwrap();
                let input = match value {
                    Event::Shown { input, .. } => input.as_mut(),
                    other => other,
                };
                verdict = self.dispatch(input, &mut writes);
                #[cfg(exact_back_fence_active)]
                {
                    self.back_fences.2 = verdict;
                }
                facts = u32::from(verdict == Verdict::Accepted)
                    | (u32::from(secure) << 1)
                    | (u32::from(due != Verdict::Accepted) << 2);
            }
            #[cfg(exact_native)]
            14 => input::mask(event.as_mut().unwrap(), &mut writes),
            15 => {
                #[cfg(not(exact_core_no_std))]
                let arrival = queued.as_ref().unwrap().arrival;
                #[cfg(exact_core_no_std)]
                let arrival = None;
                #[cfg(all(
                    feature = "development",
                    not(exact_core_no_std),
                    not(exact_core_product)
                ))]
                let turn = self.recorded();
                self.record_with_arrival(
                    Cause::Event(event.take().unwrap()),
                    verdict,
                    core::mem::take(&mut writes),
                    arrival,
                );
                #[cfg(all(
                    feature = "development",
                    not(exact_core_no_std),
                    not(exact_core_product)
                ))]
                if let Some((target, handler, old)) = aimed.take() {
                    self.patch_dev_detail(turn, target, handler, old, secure);
                }
            }
            16 => return Verdict::Idle,
            17 | 21 => return verdict,
            18 => return Verdict::Ended,
            19 => return Verdict::Dropped,
            20 => return due,
            other => panic!("bad turn request {other}"),
        }
    }
}

fn sync(&mut self, question: Question) -> Result<Answered, Verdict> {
    let tag = match &question {
        Question::Find { .. } => 0,
        Question::Text { .. } => 1,
        Question::Sources => 2,
        Question::Site { .. } => 3,
        Question::SetToken { .. } => 4,
    };
    let mut idle = false;
    let action = loop {
        #[cfg(all(
            feature = "development",
            not(exact_core_no_std),
            not(exact_core_product)
        ))]
        let inspected = self.inspect.dev.is_some();
        #[cfg(not(all(
            feature = "development",
            not(exact_core_no_std),
            not(exact_core_product)
        )))]
        let inspected = false;
        let action = ce_bindings::ce_sync(
            idle,
            self.session.is_some(),
            tag,
            cfg!(not(exact_core_no_std)),
            cfg!(all(feature = "development", not(exact_core_product))),
            inspected,
        )
        .unwrap();
        if action != 1 {
            break action;
        }
        idle = self.run() == Verdict::Idle;
    };
    match (action, question) {
        (2, _) => Err(Verdict::Ended),
        (3, Question::Find { test_id }) => {
            let session = self.session.as_ref().unwrap();
            session
                .target(&test_id)
                .map(|id| session.reader().number(id).ok_or(Verdict::AppRefused))
                .transpose()
                .map(Answered::Node)
        }
        (4, Question::Text { node }) => self.texts(node).map(Answered::Texts),
        (5, _) => Ok(Answered::Texts(Vec::new())),
        #[cfg(all(
            feature = "development",
            not(exact_core_no_std),
            not(exact_core_product)
        ))]
        (6, _) => Ok(Answered::Texts(self.dev_sources())),
        #[cfg(not(exact_core_no_std))]
        (7, _) => Ok(Answered::Texts(
            self.inspect
                .sites
                .as_ref()
                .map_or_else(Vec::new, sites::DevelopmentSites::sources),
        )),
        #[cfg(all(
            feature = "development",
            not(exact_core_no_std),
            not(exact_core_product)
        ))]
        (8, Question::Site { node }) => self
            .dev_site(node)
            .map(Answered::Site)
            .ok_or(Verdict::AppRefused),
        #[cfg(not(exact_core_no_std))]
        (9, Question::Site { node }) => {
            let session = self.session.as_ref().unwrap();
            let id = self
                .view
                .numbers
                .resolve(&session.reader(), node)
                .ok_or(Verdict::AppRefused)?;
            let (_, site) = self
                .view
                .sites
                .site(session.core(), id)
                .ok_or(Verdict::AppRefused)?;
            self.inspect
                .sites
                .as_mut()
                .and_then(|sites| sites.node_site(site.declaration))
                .map(Answered::Site)
                .ok_or(Verdict::AppRefused)
        }
        #[cfg(all(
            feature = "development",
            not(exact_core_no_std),
            not(exact_core_product)
        ))]
        (10, Question::SetToken { name, value }) => self.edit_design_token(name, value),
        (11, _) => Err(Verdict::AppRefused),
        _ => panic!("bad sync request {action}"),
    }
}
