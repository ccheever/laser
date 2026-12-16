    pub fn open_terminal_with_surface(
        &mut self,
        url: &str,
        surface: TerminalSurfaceSample,
    ) -> Result<Vec<Option<Value>>, String> {
        let carry = match k::ce_open_terminal_with_surface(false, self.is_open()).unwrap() {
            2 => TerminalCarry {
                old_plan: self.plan.clone(),
                root_slots: vec![],
                open_modals: vec![],
                settled_resources: vec![],
                surface,
            },
            _ => unreachable!(),
        };
        self.open_with_terminal_carry(url, &carry).map(|p| p.0)
    }

    pub fn refresh_terminal_sources(&mut self, sources: &[&str]) -> Result<bool, String> {
        let mut step = 0;
        let mut response = Ok(false);
        loop {
            step = k::ce_refresh_terminal_sources(
                step,
                self.is_open(),
                response.is_ok(),
                matches!(response, Ok(true)),
            )
            .unwrap();
            match step {
                1 => {
                    response = self
                        .session
                        .as_mut()
                        .unwrap()
                        .refresh_terminal_sources(sources)
                }
                2 => return Ok(false),
                3 => return Err(origin_reason(3, &format!("{:?}", response.unwrap_err()))),
                4 => {
                    self.view.status.changed(false);
                    return Ok(true);
                }
                _ => unreachable!(),
            }
        }
    }

    pub fn reload_terminal_plan(
        &self,
        new_plan: Plan,
        next_id: u64,
        boot_inits: &[Option<Value>],
        surface: TerminalSurfaceSample,
    ) -> Result<(Self, Vec<Option<Value>>, CarryReport), String> {
        let mut stage =
            k::ce_origin_stage(next_id, self.is_open(), origin_prefix(&self.url, u32::MAX).as_bytes()).unwrap();
        let mut input = Some(new_plan);
        let mut slots: [Option<Self>; 2] = [None, None];
        let mut carry = None;
        let mut result = None;
        let mut error = None;
        loop {
            let location = slots[stage.target as usize]
                .as_ref()
                .map(|s| s.url.as_str())
                .unwrap_or_default();
            let (current, location) = origin_pair(&self.url, location, u32::MAX);
            let action =
                k::ce_origin_resume(&mut stage, error.is_none(), current, location)
                    .unwrap();
            let target = stage.target as usize;
            match action {
                1 => {
                    carry = Some(
                        self.session
                            .as_ref()
                            .unwrap()
                            .extract_terminal_carry(boot_inits, surface.clone()),
                    )
                }
                2 => {
                    carry = Some(TerminalCarry {
                        old_plan: self.plan.clone(),
                        root_slots: vec![],
                        open_modals: vec![],
                        settled_resources: vec![],
                        surface: surface.clone(),
                    })
                }
                3 => {
                    let plan = input
                        .take()
                        .unwrap_or_else(|| (*slots[0].as_ref().unwrap().plan).clone());
                    match self.construct_terminal_sibling(plan, stage.next_id) {
                        Ok(engine) => {
                            slots[target] = Some(engine);
                            error = None;
                        }
                        Err(e) => error = Some(e),
                    }
                }
                4 => {
                    let url = if stage.open_current != 0 {
                        &self.url
                    } else {
                        "/"
                    };
                    match slots[target]
                        .as_mut()
                        .unwrap()
                        .open_with_terminal_carry(url, carry.as_ref().unwrap())
                    {
                        Ok(out) => result = Some(out),
                        Err(e) => error = Some(e),
                    }
                }
                5 => {
                    let (initial, mut report) = result.take().unwrap();
                    report.route_reset |= stage.reset != 0;
                    return Ok((slots[target].take().unwrap(), initial, report));
                }
                6 => return Err(error.unwrap()),
                _ => unreachable!(),
            }
        }
    }

    pub fn drain_terminal_live_tickets(&self) -> Vec<Ticket> {
        if k::ce_drain_terminal_live_tickets(self.is_open()).unwrap() {
            self.session.as_ref().unwrap().drain_live_tickets()
        } else {
            Vec::new()
        }
    }

    fn open_with_terminal_carry(
        &mut self,
        url: &str,
        carry: &TerminalCarry,
    ) -> Result<(Vec<Option<Value>>, CarryReport), String> {
        let kind = k::ce_origin_url(origin_prefix(url, u32::MAX).as_bytes()).unwrap();
        let mut canonical = String::new();
        let mut session = None;
        let mut result = None;
        let mut error = None;
        let mut entries = None;
        let mut writes = None;
        let mut step = 0;
        loop {
            step = k::ce_origin_launch(
                &mut self.shell,
                step,
                ROUTES,
                self.plan.router.is_some(),
                kind,
                entries.is_some(),
                error.is_none(),
                self.closed.is_some(),
            )
            .unwrap();
            match step {
                1 => match exact_core_route::canonical_url(&self.plan, Some(url)) {
                    Ok(s) => canonical = s,
                    Err(e) => error = Some(format!("{e:?}")),
                },
                2 => canonical = url.to_owned(),
                3 => return Err(origin_reason(1, url)),
                4 => {
                    let inputs = self
                        .host
                        .session_inputs(self.session(), &self.window);
                    match self.admitted.boot_terminal_with_carry(
                        inputs,
                        self.window.viewport,
                        &canonical,
                        0.,
                        carry,
                    ) {
                        Ok((s, init, report)) => {
                            session = Some(s);
                            result = Some((init, report));
                        }
                        Err(e) => error = Some(e),
                    }
                }
                5 => {
                    if let Some((location, projection)) = routing::projection::<DATA, ROUTES, SELECT>(
                        &self.plan,
                        session.as_ref().unwrap(),
                        self.window.split_geometry(),
                    ) {
                        canonical = location;
                        entries = Some(projection);
                    }
                }
                6 => {
                    self.closed = after(
                        self.closed.take(),
                        session.as_mut().unwrap().take_layout_retirement(),
                    );
                }
                7 => return Err(origin_reason(2, &canonical)),
                8 => {
                    writes = Some(journal::initial_writes(
                        &self.plan,
                        session.as_ref().unwrap(),
                    ))
                }
                9 => {
                    self.view.entries = entries.take().unwrap();
                    self.session = session.take();
                    self.url = canonical.clone();
                }
                10 => self.view.status.changed(false),
                11 => self.record(
                    Cause::Open(canonical.clone()),
                    Verdict::Accepted,
                    writes.take().unwrap(),
                ),
                12 => return Ok(result.unwrap()),
                13 => return Err(error.unwrap()),
                _ => unreachable!(),
            }
        }
    }
