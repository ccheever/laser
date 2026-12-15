    fn take_revision(&mut self) -> Result<Option<Revision>, String> {
        #[cfg(not(exact_core_no_std))]
        let reveals = Self::HOST_REVEALS;
        #[cfg(exact_core_no_std)]
        let reveals = false;
        #[cfg(test)]
        let blocked = self.tests.seed == Seed::BlockedWalk;
        #[cfg(not(test))]
        let blocked = false;
        let mut phase = 0;
        let mut ready = false;
        #[cfg(all(exact_native, not(exact_core_no_std)))]
        let mut dialog = false;
        #[cfg(not(all(exact_native, not(exact_core_no_std))))]
        let dialog = false;
        #[cfg(not(exact_native))]
        let mut next = None;
        loop {
            phase = ce_bindings::ce_engine_revision(
                phase, reveals, self.view.status.in_flight(), self.session.is_some(),
                ready, dialog, blocked, ROUTES, cfg!(exact_native)
            ).unwrap();
            match phase {
                0 => return Ok(None),
                #[cfg(not(exact_core_no_std))]
                1 => self.collect_host_commands(None),
                2 => {
                    #[cfg(all(exact_native, not(exact_core_no_std)))]
                    { dialog = self.has_pending_dialog_commands(); }
                    ready = self.session.as_mut().is_some_and(|s| self.view.status.ready(s.core()));
                }
                #[cfg(test)]
                3 => {
                    let session = self.session.as_mut().unwrap();
                    let mut numbers = self.view.numbers.clone();
                    let _ = self.view.sites.project::<EDITS>(
                        &session.style_reader(), &self.view.entries, &mut numbers,
                    );
                    return Ok(None);
                }
                4 => self.expire_inspector(),
                #[cfg(exact_native)]
                5 => return self.walk_native(true),
                #[cfg(not(exact_native))]
                6 => next = self.delta(true)?,
                #[cfg(not(exact_native))]
                7 => self.freeze_revision(next.as_ref())?,
                #[cfg(not(exact_native))]
                8 => return Ok(next),
                other => panic!("invalid revision operation {other}"),
            }
        }
    }
