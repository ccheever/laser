impl crate::Session {
    pub(crate) fn sync_presented_dialogs_to_engine(&mut self) {
        let action = k::ah_dg_finish(true, self.dialogs.dialog_commands_enabled, false).unwrap();
        if action & 1 != 0 {
            self.publish_dialog_ids();
        }
    }
    fn publish_dialog_ids(&mut self) {
        let ids = self.dialogs.open_ids();
        exact_engine_api::DialogCommands::set_presented_dialogs(&mut self.engine, &ids);
    }
    fn finish_dialog_turn(
        &mut self,
        changed: bool,
        events: impl IntoIterator<Item = (u32, u32)>,
        now: u64,
    ) {
        let action = k::ah_dg_finish(
            changed,
            self.dialogs.dialog_commands_enabled,
            self.dialogs.pending_tail_sync,
        )
        .unwrap();
        if action & 1 != 0 {
            self.publish_dialog_ids();
        }
        self.dialogs.pending_tail_sync = action & 2 != 0;
        if action & 4 != 0 {
            let revision = self.snapshot.header.revision;
            for (id, g) in events {
                self.deliver_dialog_close_event(revision, id, g, now);
            }
        }
    }
    pub fn close_dialog_and_notify(&mut self, id: u32, now: u64) -> bool {
        let closed = self.dialogs.close_dialog(id);
        let changed = closed.is_some();
        self.finish_dialog_turn(changed, closed.unwrap_or_default(), now);
        changed
    }
    pub(crate) fn post_native_dialog_event(
        &mut self,
        target: exact_scene::Target,
        kind: exact_scene::NativeEvent,
        request: u64,
        fenced: bool,
        now: u64,
    ) -> bool {
        let mut event = Some(exact_engine_api::Event::Native {
            target,
            kind,
            request,
            value: String::new(),
        });
        let mut op = k::ah_dg_post(0, 0, fenced).unwrap();
        loop {
            let reply = match op {
                0 => return false,
                1 => exact_engine_api::ShownInputs::post_shown(
                    &mut self.engine,
                    self.shown_identity,
                    target.revision,
                    target.generation,
                    exact_engine_api::ShownInput::from(event.take().unwrap()),
                ) as u32,
                2 => {
                    self.engine.fence_last_queued_for_dialog();
                    0
                }
                3 => {
                    let _ = self.drain_engine();
                    0
                }
                4 => self.engine.last_dispatch_verdict() as u32,
                5 | 6 => {
                    self.pump_loader(now);
                    0
                }
                7 => return true,
                _ => unreachable!(),
            };
            op = k::ah_dg_post(op, reply, fenced).unwrap();
        }
    }
}
