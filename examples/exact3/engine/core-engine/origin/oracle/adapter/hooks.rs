    pub fn apply_origin_writes(
        &mut self,
        ticket: Ticket,
        writes: Vec<(exact_plan::SlotsId, Value)>,
        journal_lines: Vec<String>,
        fallback_facts: impl FnOnce() -> Vec<(exact_plan::SlotsId, Value)>,
    ) -> Verdict {
        let mut input = Some((writes, journal_lines));
        let mut fallback = Some(fallback_facts);
        let mut facts = Vec::new();
        let mut step = 0;
        let mut result = None;
        let mut window = None;
        let mut refused = None;
        let mut routed = false;
        let index = self.next_turn_index();
        loop {
            step = k::ce_apply_origin_writes(
                step,
                self.session.is_some(),
                result.as_ref().is_some_and(Result::is_ok),
                routed,
                !facts.is_empty(),
            )
            .unwrap();
            match step {
                1 => {
                    let (writes, journal) = input.take().unwrap();
                    let res = self.session.as_mut().unwrap().write_slots(writes, journal);
                    routed = k::ce_origin_routed(
                        ROUTES,
                        self.plan.router.is_some(),
                        self.plan
                            .router
                            .is_some_and(|s| res.as_ref().is_ok_and(|v| v.contains(&s))),
                    )
                    .unwrap();
                    result = Some(res);
                }
                2 => routing::reproject::<DATA, ROUTES, SELECT>(
                    &self.plan,
                    self.session.as_mut().unwrap(),
                    self.window.split_geometry(),
                    &mut self.url,
                    &mut self.view.entries,
                    &self.view.covered,
                ),
                3 => {
                    window = Some(Self::collect_window_commit(
                        self.session.as_mut().unwrap(),
                        self.window.webpage_origin.as_deref(),
                    ))
                }
                4 => self.view.status.changed(routed),
                5 => {
                    let session = self.session.as_ref().unwrap();
                    let rows = result
                        .take()
                        .unwrap()
                        .unwrap()
                        .into_iter()
                        .map(|id| journal::write(&self.plan, id, session.slot(id).unwrap()))
                        .collect();
                    self.record(Cause::Deliver(ticket), Verdict::Accepted, rows);
                }
                6 => {
                    let (reset, opened) = window.take().unwrap();
                    self.apply_window_commit(routed, reset, opened);
                }
                7 => return Verdict::Accepted,
                8 => facts = fallback.take().unwrap()(),
                9 => self.session.as_mut().unwrap().set_slots_direct(&facts),
                10 => {
                    let (reason, verdict) =
                        refusal::Reason::delivery(None, result.take().unwrap().unwrap_err());
                    self.log.refused.push((index, reason));
                    refused = Some(verdict);
                }
                11 => self.record(Cause::Deliver(ticket), refused.unwrap(), Vec::new()),
                12 => return refused.unwrap(),
                13 => return Verdict::Ended,
                _ => unreachable!(),
            }
        }
    }

    pub fn deliver_recorded(
        &mut self,
        capability: &Capability,
        reply: Reply,
        admitted: impl FnOnce(&Reply),
    ) -> Result<Verdict, Verdict> {
        let mut callback = Some(admitted);
        let mut result = None;
        let mut step = 0;
        loop {
            step =
                k::ce_deliver_recorded(step, result.as_ref().is_some_and(Result::is_ok)).unwrap();
            match step {
                1 => result = Some(self.admits_reply(capability)),
                2 => callback.take().unwrap()(&reply),
                3 => return Ok(self.deliver(capability, reply)),
                4 => return Err(result.unwrap().unwrap_err()),
                _ => unreachable!(),
            }
        }
    }

    pub fn admits_reply(&self, capability: &Capability) -> Result<(), Verdict> {
        let result = self.check_reply_admitted(capability);
        let tag = result.err().unwrap_or(Verdict::Accepted) as u32;
        if k::ce_admits_reply(tag).unwrap() {
            Ok(())
        } else {
            Err(Verdict::ALL[tag as usize])
        }
    }

    pub fn type_from_host(&mut self, test_id: &str, text: String) -> Result<Option<bool>, Verdict> {
        let mut input = Some(text);
        let mut target = None;
        let mut secure = false;
        let mut verdict = Verdict::Idle;
        let mut step = 0;
        loop {
            step = k::ce_type_from_host(
                step,
                self.session.is_some(),
                target.is_some(),
                verdict as u32,
            )
            .unwrap();
            match step {
                1 => self.drain(),
                2 | 3 => {
                    let session = self.session.as_ref().unwrap();
                    let mut visit = |slot, matches| {
                        let site = self.view.sites.site(session.core(), slot);
                        let number = session.reader().number(slot);
                        if k::ce_origin_field(
                            target.is_some(),
                            matches,
                            matches!(site, Some((exact_scene::Kind::Field, _))),
                            number.is_some(),
                            number.is_some_and(|n| self.covers(slot, n)),
                        )
                        .unwrap()
                        {
                            target = Some((slot, site.unwrap().1, number.unwrap()));
                        }
                    };
                    if step == 2 {
                        if let Some(slot) = session.target(test_id) {
                            visit(slot, true);
                        }
                    } else {
                        session.for_each_test_identifier(|slot, name| visit(slot, name == test_id));
                    }
                }
                4 => {
                    let (slot, site, node) = target.take().unwrap();
                    secure = self.is_secure_slot(self.session.as_ref().unwrap(), slot, site);
                    verdict = self.post(Event::Text {
                        node,
                        text: input.take().unwrap(),
                    });
                }
                5 => verdict = self.run(),
                6 => return Ok(Some(secure)),
                7 => return Ok(None),
                8 => return Err(Verdict::Ended),
                9 => return Err(verdict),
                _ => unreachable!(),
            }
        }
    }

    pub fn new_with_accounts(
        plan: impl IntoPlan,
        id: u64,
        host: HostInputs,
    ) -> Result<Self, String> {
        Self::new_origin(plan, id, host, k::ce_new_with_accounts().unwrap() & 2 != 0)
    }

    pub fn new_origin(
        plan: impl IntoPlan,
        id: u64,
        host: HostInputs,
        accounts: bool,
    ) -> Result<Self, String> {
        let plan = plan.into_plan();
        let links = exact_core_link::development(
            &plan,
            host.column,
            k::ce_new_origin(accounts).unwrap() & 2 != 0,
        );
        Self::selected(plan, id, host, links)
    }

    pub fn set_action_hook(&mut self, hook: Option<Rc<RefCell<dyn ActionHook>>>) {
        match k::ce_set_action_hook(self.session.is_some(), hook.is_some()).unwrap() {
            0 => (),
            1 => self.session.as_mut().unwrap().set_action_hook(hook),
            2 => self.session.as_mut().unwrap().set_action_hook(None),
            _ => unreachable!(),
        }
    }

    pub fn account_seal(&self) -> Option<&str> {
        let seal = self.session.as_ref().and_then(|s| s.account_seal());
        k::ce_account_seal(self.session.is_some(), seal.is_some())
            .unwrap()
            .then(|| seal.unwrap())
    }

    pub fn enable_accounts(&mut self) -> Option<String> {
        if !k::ce_enable_accounts(self.session.is_some()).unwrap() {
            return None;
        }
        self.session.as_mut().unwrap().enable_accounts()
    }

    pub fn now_ms(&self) -> f64 {
        k::ce_now_ms(
            self.session.is_some(),
            self.session.as_ref().map(Session::now).unwrap_or_default(),
        )
        .unwrap()
    }

    pub fn set_boot_clock(&mut self, start_ms: f64) {
        k::ce_set_boot_clock(&mut self.timing.boot_clock, start_ms).unwrap()
    }

    pub fn lend_uncaptured_clock(&mut self, clock: Box<dyn FnMut() -> f64>) -> Verdict {
        k::ce_lend_uncaptured_clock(&mut self.timing.arm.uncaptured_live).unwrap();
        self.lend_clock(clock)
    }

    pub fn wall_time(&self) -> (f64, f64) {
        let host = self.host.facts.as_deref();
        let session = self.session.as_ref().and_then(Session::host_facts);
        let f = match k::ce_wall_time(host.is_some(), session.is_some()).unwrap() {
            1 => host.unwrap(),
            2 => session.unwrap(),
            _ => return (0., 0.),
        };
        (f.epoch_at_zero, f.utc_offset)
    }
