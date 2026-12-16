    pub fn drain_terminal_commands(&mut self) -> Vec<(String, Vec<exact_plan::Value>)> {
        #[cfg(not(exact_core_no_std))]
        use crate::state::PendingHostCommand as C;
        use exact_plan::Value;
        let mut output = Vec::new();
        let queues = k::ce_origin_command_queues(&self.shell, SELECT).unwrap();
        let selected = queues & 1 != 0;
        #[cfg(not(exact_core_no_std))]
        if k::ce_drain_terminal_commands(selected, 0, 0).unwrap() != 11 {
            for cmd in core::mem::take(&mut self.window.pending_host_commands) {
                let (tag, scheme) = match &cmd {
                    C::SetScheme(s) => (0, *s as u32),
                    C::Focus(_) => (1, 0),
                    C::Blur => (2, 0),
                    C::FocusWindow => (3, 0),
                    C::HideWindow => (4, 0),
                    C::SetWindowOpacity(_) => (5, 0),
                    C::ExitFullscreen => (6, 0),
                    C::RevealInsets(..) => (7, 0),
                    C::Reveal(..) => (8, 0),
                    C::Share(_) => (9, 0),
                    C::ScrollBy(..) => (10, 0),
                    C::OpenUrl(_) => (11, 0),
                };
                let code = k::ce_drain_terminal_commands(selected, tag, scheme).unwrap();
                if code == 0 {
                    continue;
                }
                let mut dst = [0; 16];
                let sizes = k::ce_origin_command(code, &mut dst).unwrap();
                let n = (sizes & 255) as usize;
                let name = core::str::from_utf8(&dst[..n]).unwrap();
                let arg = &dst[n..n + (sizes >> 8) as usize];
                let args = match cmd {
                    C::Focus(id) => vec![Value::str(&id)],
                    C::OpenUrl(id) => vec![Value::str(&id)],
                    C::SetWindowOpacity(b) => vec![Value::Number(f32::from_bits(b).into())],
                    C::SetScheme(_) => vec![Value::str(core::str::from_utf8(arg).unwrap())],
                    _ => Vec::new(),
                };
                output.push((name.to_owned(), args));
            }
        }
        if queues & 2 != 0 {
            output.extend(self.session.as_mut().unwrap().drain_commands());
        }
        output
    }

    pub fn dispatch_terminal_key(
        &mut self,
        node: Option<u32>,
        modal_node: Option<u32>,
        chord: &str,
    ) -> Result<bool, String> {
        if !k::ce_origin_reader(&self.shell, true).unwrap() {
            return Ok(false);
        }
        let session = self.session.as_mut().unwrap();
        let raw = session.reader();
        let modal = modal_node.and_then(|n| self.view.numbers.resolve(&raw, n));
        let mut candidate = node.and_then(|n| self.view.numbers.resolve(&raw, n));
        let handler = |slot| session.handler(slot, exact_plan::EventKind::Key).is_some();
        let mut fallback = false;
        let slot = loop {
            let code = k::ce_dispatch_terminal_key(
                candidate.is_some(),
                candidate.is_some_and(handler),
                modal.is_some(),
                candidate == modal,
                fallback,
            )
            .unwrap();
            match code {
                1 => break candidate.unwrap(),
                2 => {
                    candidate = raw
                        .get(candidate.unwrap())
                        .and_then(|r| r.layout)
                        .and_then(|l| l.parent)
                }
                3 => {
                    candidate = modal;
                    fallback = true;
                }
                4 => {
                    candidate = self.view.sites.roots.iter().copied().find(|&r| handler(r));
                    fallback = true;
                }
                5 => return Ok(false),
                _ => unreachable!(),
            }
        };
        let commands = session.commands().len();
        let font = session.root_font_preference();
        let modals = session.open_modals().map(<[String]>::to_vec);
        let work = session.queued_terminal_work_count();
        let changes = session
            .dispatch_at(
                slot,
                exact_plan::EventKind::Key,
                Some(exact_plan::Value::str(chord)),
                None,
            )
            .map_err(|e| format!("key dispatch failed: {e:?}"))?;
        let routed = k::ce_origin_routed(
            ROUTES,
            self.plan.router.is_some(),
            self.plan.router.is_some_and(|s| changes.contains(&s)),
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
        let acted = k::ce_origin_acted(
            !changes.is_empty(),
            session.root_font_preference() != font,
            session.open_modals() != modals.as_deref(),
            session.commands().len() as u64,
            commands as u64,
            session.queued_terminal_work_count() as u64,
            work as u64,
        )
        .unwrap();
        if acted || routed {
            self.view.status.changed(routed);
        }
        Ok(acted)
    }

    pub fn close_terminal_modal_silently(&mut self, modal_id: &str) -> bool {
        let closed = self
            .session
            .as_mut()
            .is_some_and(|s| s.close_modal(modal_id));
        let dirty = k::ce_close_terminal_modal_silently(&self.shell, closed).unwrap();
        if dirty {
            self.view.status.changed(false);
        }
        dirty
    }

    pub fn dismiss_terminal_modal(
        &mut self,
        modal_id: &str,
        dialog_node: Option<u32>,
    ) -> Result<bool, String> {
        let mut step = 0;
        let mut closed = false;
        let mut routed = false;
        let mut target = None;
        let mut error = None;
        loop {
            step = k::ce_dismiss_terminal_modal(
                step,
                &self.shell,
                closed,
                dialog_node.is_some(),
                target.is_some(),
                error.is_none(),
                routed,
            )
            .unwrap();
            match step {
                1 => closed = self.session.as_mut().unwrap().close_modal(modal_id),
                2 => {
                    self.view.status.changed(false);
                    let s = self.session.as_ref().unwrap();
                    target = dialog_node
                        .and_then(|n| self.view.numbers.resolve(&s.reader(), n))
                        .filter(|&t| s.handler(t, exact_plan::EventKind::Cancel).is_some());
                }
                3 => match self.session.as_mut().unwrap().dispatch_at(
                    target.unwrap(),
                    exact_plan::EventKind::Cancel,
                    None,
                    None,
                ) {
                    Ok(changes) => {
                        routed = k::ce_origin_routed(
                            ROUTES,
                            self.plan.router.is_some(),
                            self.plan.router.is_some_and(|s| changes.contains(&s)),
                        )
                        .unwrap()
                    }
                    Err(e) => error = Some(format!("cancel dispatch failed: {e:?}")),
                },
                4 => {
                    routing::reproject::<DATA, ROUTES, SELECT>(
                        &self.plan,
                        self.session.as_ref().unwrap(),
                        self.window.split_geometry(),
                        &mut self.url,
                        &mut self.view.entries,
                        &self.view.covered,
                    );
                    self.view.status.changed(true);
                }
                5 => return Ok(true),
                6 => return Ok(false),
                7 => return Err(error.unwrap()),
                _ => unreachable!(),
            }
        }
    }
