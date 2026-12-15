        let start = ce_bindings::ce_open(ROUTES, self.plan.router.is_some(),
            self.session.is_some(), url.as_bytes()).unwrap();
        let mut canonical = match start {
            1 => return Err(Refusal {
                reason: Reason::UnknownRoute,
                detail: url.into(),
                fix: "open / for a plan without routes",
            }),
            2 => url.into(),
            3 => return Ok(self.url.clone()),
            4 | 5 => exact_core_route::canonical_url(&self.plan, Some(url))?,
            _ => panic!("invalid URL loan"),
        };
        let mut action = 0;
        let mut success = false;
        let mut handler = None;
        let mut verdict = None;
        let mut writes = Vec::new();
        let mut turn = None;
        let mut launch = None;
        let mut projected = None;
        loop {
            action = ce_bindings::ce_launch_next(
                start, action, ROUTES, self.window.rooted, success,
            ).unwrap();
            match action {
                1 => {
                    handler = self.view.sites.roots.first().copied().and_then(|id| {
                        let s = self.session.as_ref()?;
                        let reader = s.reader();
                        reader.ancestor(id, |i| s.handler(i, exact_plan::EventKind::Navigate).is_some())
                    });
                    success = handler.is_some();
                }
                2 => verdict = Some(self.deliver_action(
                    handler.take().unwrap(), exact_plan::EventKind::Navigate,
                    Some(exact_plan::Value::str(canonical.as_str())), &mut writes,
                )),
                3 => verdict = Some(self.go(&canonical, &mut writes)),
                4 => {
                    turn = Some(self.recorded());
                    let v = verdict.unwrap();
                    self.record(Cause::Open(canonical.clone()), v, core::mem::take(&mut writes));
                    success = v == Verdict::Accepted;
                }
                5 => {
                    let v = verdict.unwrap();
                    let refused = self.refusal(turn.unwrap()).and_then(LayoutRefusalKey::named);
                    return Err(refused.map_or_else(
                        || Refusal { reason: Reason::Table, detail: format!("{v:?}"), fix: v.fix() },
                        layout_refusal,
                    ));
                }
                6 => return Ok(self.url.clone()),
                7 | 8 => {
                    let inputs = self.host.session_inputs(self.view.scene.session(), &self.window);
                    let split_geom = self.window.split_geometry();
                    #[cfg(not(exact_core_no_std))]
                    let now = self.timing.arm.before_open.as_mut().map_or(
                        self.timing.boot_clock, |clock| clock_arm::clamp_clock(clock(), self.timing.boot_clock)
                    );
                    #[cfg(exact_core_no_std)]
                    let now = self.timing.boot_clock;
                    let opened = self.admitted.boot_with_kept(
                        inputs, self.window.viewport, &canonical, now,
                        (action == 8).then_some(exact_core_plan::LAUNCH_ROOTED),
                        split_geom, self.host.facts.as_deref().cloned(), kept_seed,
                    );
                    success = opened.is_ok();
                    launch = Some(opened);
                }
                9 => {
                    let detail = launch.take().unwrap().err().unwrap();
                    self.record(Cause::Open(canonical), Verdict::CommitRefused, Vec::new());
                    return Err(match LayoutRefusalKey::named(&detail) {
                        Some(key) => layout_refusal(key),
                        None => Refusal {
                            reason: Reason::Table, detail,
                            fix: "repair the plan or launch URL, or regenerate its evaluator links",
                        },
                    });
                }
                10 => {
                    projected = routing::projection::<DATA, ROUTES, SELECT>(
                        &self.plan, launch.as_ref().unwrap().as_ref().unwrap(),
                        self.window.split_geometry(),
                    );
                    success = projected.is_some();
                }
                11 => {
                    let session = launch.as_mut().unwrap().as_mut().unwrap();
                    self.closed = after(self.closed.take(), session.take_layout_retirement());
                }
                12 => {
                    self.record(Cause::Open(canonical.clone()), Verdict::CommitRefused, Vec::new());
                    return Err(Refusal {
                        reason: Reason::Table,
                        detail: format!("{canonical} launches at a location the table refuses"),
                        fix: "open a URL the routes table spells",
                    });
                }
                13 => {
                    let (url, entries) = projected.take().unwrap();
                    canonical = url;
                    writes = journal::initial_writes(&self.plan, launch.as_ref().unwrap().as_ref().unwrap());
                    self.view.entries = entries;
                }
                14 => {
                    self.view.covered.clear();
                    #[cfg(exact_native)]
                    self.view.covered_headers.clear();
                }
                15 => {
                    self.session = Some(launch.take().unwrap().unwrap());
                    #[cfg(not(exact_core_no_std))]
                    {
                        self.host.image_intrinsics.clear();
                        self.calls.reset();
                        #[cfg(feature = "app-modules")]
                        self.module_samples.clear();
                    }
                    #[cfg(all(exact_native, not(exact_core_no_std)))]
                    self.sync_dialog_open();
                    #[cfg(not(exact_core_no_std))]
                    self.install_before_open_clock();
                }
                16 => {
                    self.url = canonical.clone();
                    self.sync_window_target();
                    self.view.status.changed(false);
                }
                17 => {
                    self.record(Cause::Open(canonical.clone()), Verdict::Accepted, writes);
                    return Ok(canonical);
                }
                _ => panic!("bad launch action {action}"),
            }
        }
    }
