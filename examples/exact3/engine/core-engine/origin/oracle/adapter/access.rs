    pub fn session(&self) -> u64 {
        k::ce_session(&self.origin_shell()).unwrap()
    }

    pub fn is_open(&self) -> bool {
        k::ce_is_open(&self.origin_shell()).unwrap()
    }

    pub fn plan(&self) -> &Plan {
        match k::ce_plan(&self.origin_shell()).unwrap() {
            1 => &self.plan,
            _ => unreachable!(),
        }
    }

    pub fn own_app_sources(&self) -> Vec<String> {
        self.plan
            .sources
            .iter()
            .map(|s| self.plan.str(s.name))
            .filter(|n| {
                k::ce_own_app_sources(
                    n.as_bytes(),
                    self.plan.fetch_named(n).is_some(),
                    self.plan.module_named(n).is_some(),
                )
                .unwrap()
            })
            .map(String::from)
            .collect()
    }

    pub fn has_app_sources(plan: &Plan) -> bool {
        plan.sources.iter().map(|s| plan.str(s.name)).any(|n| {
            k::ce_has_app_sources(
                n.as_bytes(),
                plan.fetch_named(n).is_some(),
                plan.module_named(n).is_some(),
            )
            .unwrap()
        })
    }

    pub fn act_by_name(&mut self, name: &str, params: &[Value]) -> Result<(), String> {
        let mut actions = self.plan.actions.iter().enumerate();
        let id = loop {
            let item = actions.next();
            let candidate = item.map(|(_, a)| self.plan.str(a.name)).unwrap_or_default();
            match k::ce_act_by_name(
                self.session.is_some(),
                item.is_some(),
                name.as_bytes(),
                candidate.as_bytes(),
            )
            .unwrap()
            {
                0 => return Err("session ended".into()),
                1 => continue,
                2 => break exact_plan::ActionsId(item.unwrap().0 as u32),
                3 => return Err(format!("unknown action {name}")),
                _ => unreachable!(),
            }
        };
        let session = self.session.as_mut().unwrap();
        let before = self.plan.router.and_then(|s| session.slot(s).cloned());
        session.action(id, params).map_err(|e| format!("{e:?}"))?;
        let routed = k::ce_origin_routed(
            ROUTES,
            self.plan.router.is_some(),
            self.plan
                .router
                .is_some_and(|s| session.slot(s) != before.as_ref()),
        )
        .unwrap();
        if routed {
            routing::reproject::<DATA, ROUTES, SELECT>(
                &self.plan,
                session,
                self.window.split_geometry(),
                &mut self.url,
                &mut self.view.entries,
                &self.view.covered,
            );
        }
        let (reset, opened) =
            Self::collect_window_commit(session, self.window.webpage_origin.as_deref());
        self.view.status.changed(routed);
        self.apply_window_commit(routed, reset, opened);
        Ok(())
    }

    pub fn slot_by_name(&self, name: &str) -> Option<&Value> {
        match k::ce_slot_by_name(self.session.is_some()).unwrap() {
            0 => None,
            1 => self.session.as_ref().unwrap().slot_by_name(name),
            _ => unreachable!(),
        }
    }

    pub fn derive_by_name(&self, name: &str) -> Option<&Value> {
        match k::ce_derive_by_name(self.session.is_some()).unwrap() {
            0 => None,
            2 => self.session.as_ref().unwrap().derive_by_name(name),
            _ => unreachable!(),
        }
    }

    pub fn resource_by_name(&self, name: &str) -> Option<&Value> {
        match k::ce_resource_by_name(self.session.is_some()).unwrap() {
            0 => None,
            3 => self.session.as_ref().unwrap().resource_by_name(name),
            _ => unreachable!(),
        }
    }

    pub fn failed_resources(&self) -> Vec<(String, String)> {
        match k::ce_failed_resources(self.session.is_some()).unwrap() {
            0 => Vec::new(),
            4 => self.session.as_ref().unwrap().failed_resources(),
            _ => unreachable!(),
        }
    }

    pub fn push_log(&mut self, line: String) {
        match k::ce_push_log(self.session.is_some()).unwrap() {
            0 => (),
            5 => self.session.as_mut().unwrap().push_log(line),
            _ => unreachable!(),
        }
    }

    pub fn call_turns(&self, from: u64) -> impl Iterator<Item = &Turn> + '_ {
        let s = k::ce_call_turns(
            self.log.forgotten,
            self.log.turns.len().try_into().unwrap(),
            from,
        )
        .unwrap();
        self.log.turns[s.first as usize..][..s.count as usize].iter()
    }

    pub fn call_turn_heads(&self, from: u64) -> impl Iterator<Item = &Turn> + '_ {
        let s = k::ce_call_turn_heads(
            self.log.forgotten,
            self.log.turns.len().try_into().unwrap(),
            from,
        )
        .unwrap();
        self.log.turns[s.first as usize..][..s.count as usize].iter()
    }

    pub fn latest_turn(&self) -> Option<&Turn> {
        let s = k::ce_latest_turn(self.log.turns.len().try_into().unwrap()).unwrap();
        self.log.turns[s.first as usize..][..s.count as usize].first()
    }

    pub fn call_refusal(&self, ticket: Ticket) -> Option<&str> {
        let value = self.calls.refusals.get(&ticket);
        match k::ce_call_refusal(value.is_some(), 1).unwrap() {
            0 => None,
            1 => Some(value.unwrap().as_str()),
            _ => unreachable!(),
        }
    }

    pub fn take_ticket_visits(&self, seed_scan: bool) -> usize {
        let mut count = self.calls.ticket_visits.get() as u64;
        let mut keep = self.calls.keep_finished.get();
        let visits = k::ce_take_ticket_visits(&mut count, &mut keep, seed_scan).unwrap();
        self.calls.keep_finished.set(keep);
        self.calls.ticket_visits.set(count as usize);
        visits as usize
    }

    pub fn scene_generation(&self) -> u32 {
        k::ce_scene_generation(self.view.generation).unwrap()
    }

    pub fn record_external_delivery(&mut self, ticket: Ticket, verdict: Verdict) -> Verdict {
        let mut appended = false;
        loop {
            let op = k::ce_record_external_delivery(appended, verdict as u32).unwrap();
            match op >> 32 {
                0 => return Verdict::ALL[op as u32 as usize],
                1 => {
                    self.record(Cause::Deliver(ticket), verdict, Vec::new());
                    appended = true;
                }
                _ => unreachable!(),
            }
        }
    }
