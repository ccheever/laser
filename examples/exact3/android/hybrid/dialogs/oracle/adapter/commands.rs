impl crate::Session {
    pub(crate) fn apply_dialog_commands(&mut self, commands: &[DialogCommand]) -> bool {
        let mut changed = false;
        let mut events = Invokers::default();
        for c in commands {
            let id = c.target;
            let command = match c.action {
                DialogAction::ShowModal => 1,
                DialogAction::Show => 4,
                DialogAction::Hide => 5,
                DialogAction::Close => 2,
                DialogAction::Toggle => 6,
            };
            match k::ah_dg_command(command, self.dialogs.is_open(id), false, false).unwrap() {
                1 => {
                    self.dialogs.closed_in_pending_turn.edit(id, true);
                    changed |= self.dialogs.open_dialog(&self.snapshot, id);
                }
                2 => {
                    self.dialogs.closed_in_pending_turn.edit(id, false);
                    if let Some(closed) = self.dialogs.close_dialog(id) {
                        changed = true;
                        for (node, generation) in closed {
                            events.append(node, generation);
                        }
                    }
                }
                4 => {
                    if self.dialogs.open_dialog(&self.snapshot, id) {
                        self.dialogs.closed_in_pending_turn.edit(id, true);
                        changed = true;
                    }
                }
                _ => (),
            }
        }
        self.finish_dialog_turn(
            changed,
            events.take().chunks_exact(2).map(|p| (p[0], p[1])),
            self.dialogs.last_now_ms,
        );
        changed
    }
    pub(crate) fn flush_deferred_invokers(&mut self, now: u64) {
        let blocked = std::mem::take(&mut self.dialogs.closed_in_pending_turn);
        let mut changed = false;
        for item in self.dialogs.deferred_invokers.take().chunks_exact(2) {
            let id = item[0];
            let marked =
                k::ah_dg_suppressed(self.dialogs.dialog_commands_enabled, blocked.contains(&id))
                    .unwrap();
            match k::ah_dg_command(item[1], self.dialogs.is_open(id), marked, true).unwrap() {
                1 => {
                    if self.dialogs.open_dialog(&self.snapshot, id) {
                        self.sync_presented_dialogs_to_engine();
                        changed = true;
                    }
                }
                2 => changed |= self.close_dialog_and_notify(id, now),
                3 => changed |= self.request_close_dialog(id, None, false, now),
                _ => (),
            }
        }
        self.dialogs.pending_tail_sync =
            k::ah_dg_finish(changed, false, self.dialogs.pending_tail_sync).unwrap() & 2 != 0;
    }
    pub(crate) fn deliver_dialog_close_event(&mut self, rev: u64, id: u32, g: u32, now: u64) {
        let [p, live, _, inert] = loan::live(&self.snapshot, id);
        if k::ah_dialogs_close_dialog_and_notify(p, live, g, inert).unwrap() {
            self.post_native_dialog_event(
                exact_scene::Target::new(rev, id, g),
                NativeEvent::Close,
                0,
                false,
                now,
            );
        }
    }
    pub(crate) fn try_press_dialog(&mut self, rev: u64, id: u32, g: u32, now: u64) -> Option<bool> {
        let (invoker, target, command) = match classify_press(&self.snapshot, id) {
            DialogPressAction::Ordinary => return None,
            DialogPressAction::AlertAction { owner } => (false, owner, 0),
            DialogPressAction::Invoker { target, command } => (true, target, command),
        };
        let ok = self.post_native_dialog_event(
            exact_scene::Target::new(rev, id, g),
            NativeEvent::Activate,
            0,
            false,
            now,
        );
        match k::ah_dg_pressed(invoker, ok).unwrap() {
            1 => self.dialogs.pending_tail_sync = true,
            2 => self
                .dialogs
                .deferred_invokers
                .push(PendingInvokerTransition { target, command }),
            3 => {
                self.close_dialog_and_notify(target, now);
            }
            _ => (),
        }
        Some(ok)
    }
    pub fn request_close_dialog(
        &mut self,
        id: u32,
        expected: Option<u32>,
        fence: bool,
        now: u64,
    ) -> bool {
        let mut out = [0; 2];
        let row = self.snapshot.row::<Dialog>(id);
        match k::ah_dialogs_request_close_dialog(
            &loan::stack(&self.dialogs.open),
            id,
            expected.is_some(),
            expected.unwrap_or_default(),
            row.is_some(),
            row.map_or(0, |(r, _)| r.closedby),
            self.dialogs.next_request,
            &mut out,
        )
        .unwrap()
        {
            0 => return false,
            1 => {
                self.dialogs.pending_tail_sync = true;
                return false;
            }
            2 => (),
            _ => panic!("dialog request overflow"),
        }
        self.dialogs.next_request = out[0];
        let g = out[1] as u32;
        self.post_native_dialog_event(
            exact_scene::Target::new(self.snapshot.header.revision, id, g),
            NativeEvent::RequestClose,
            out[0],
            fence,
            now,
        );
        let d = self.engine.native_decision();
        if k::ah_dg_decision(
            out[0],
            d.request,
            d.node,
            id,
            d.generation,
            g,
            d.allowed as u32,
        )
        .unwrap()
        {
            self.close_dialog_and_notify(id, now)
        } else {
            self.dialogs.pending_tail_sync = true;
            false
        }
    }
    pub fn activate_dialog_action(&mut self, rev: u64, id: u32, g: u32, now: u64) -> bool {
        self.dialogs.last_now_ms = k::ah_dg_tick(self.dialogs.last_now_ms, now).unwrap();
        let (part, owner) = self
            .snapshot
            .row::<DialogPart>(id)
            .map_or((0, 0), |(r, _)| (r.part, r.owner));
        let t = exact_scene::Target::new(rev, id, g);
        match k::ah_dialogs_activate_dialog_action(
            &loan::stack(&self.dialogs.open),
            part,
            owner,
            self.snapshot.accepts_target(&t),
        )
        .unwrap()
        {
            1 => {
                self.dialogs.pending_tail_sync = true;
                return false;
            }
            2 => (),
            _ => return false,
        }
        let ok = self.post_native_dialog_event(t, NativeEvent::Activate, 0, false, now);
        match k::ah_dg_pressed(false, ok).unwrap() {
            1 => self.dialogs.pending_tail_sync = true,
            3 => {
                self.close_dialog_and_notify(owner, now);
            }
            _ => (),
        }
        ok
    }
    pub fn dismiss_dialog(&mut self, id: u32, g: u32, light: bool, now: u64) -> bool {
        self.dialogs.last_now_ms = k::ah_dg_tick(self.dialogs.last_now_ms, now).unwrap();
        match k::ah_dialogs_dismiss_dialog(
            &loan::stack(&self.dialogs.open),
            &loan::queue(&self.dialogs),
            id,
            g,
            light,
            self.engine.has_pending_dialog_show(),
        )
        .unwrap()
        {
            2 => self.request_close_dialog(id, Some(g), true, now),
            3 => self.close_dialog_and_notify(id, now),
            _ => false,
        }
    }
}
