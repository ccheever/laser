        #[cfg(not(exact_core_no_std))]
        let (hook, account, store) = (
            state.action_hook.is_some(), account_landed.is_some(), state.settings.is_some()
        );
        #[cfg(exact_core_no_std)]
        let (hook, account, store) = (false, false, false);
        let mut requests = [0; 9];
        #[cfg(test)]
        if store && std::env::var("CP_FINISH_FAULT").as_deref() == Ok("skip") {
            return Err(ActionError::MissingRouter);
        }
        let count = port::native::ffi::cp_session_conclude(
            SELECT, cfg!(not(exact_core_no_std)), result.is_err(), pane_styles_before.is_some(),
            hook, refusal.is_some(), font.is_some(), next_size.is_some(), account,
            state.data.is_some(), turn_did_reset, store, &mut requests,
        ).unwrap();
        #[cfg(test)]
        if store && std::env::var("CP_FINISH_FAULT").as_deref() == Ok("reply") {
            for op in &mut requests {
                if *op == 13 { *op = 14; }
            }
        }
        let mut font = font;
        let mut guards = Some(next_settled_guard_resources);
        let mut outcome = Some(result);
        let mut written: Option<Vec<SlotsId>> = None;
        for &op in &requests[..count as usize] {
            match op {
                1 => state.split_saved_styles = pane_styles_before.take().unwrap(),
                #[cfg(not(exact_core_no_std))]
                2 | 3 => port::conclude_hook(state, op),
                4 => return Err(refusal.take().unwrap()),
                5 => return Err(ActionError::Core(outcome.take().unwrap().err().unwrap())),
                6 => font.take().unwrap().size = next_size.take().unwrap(),
                #[cfg(not(exact_core_no_std))]
                7 => {
                    assert_eq!(state.session_port.as_ref().unwrap().call(32, &mut [0; 10]), 0);
                    state.pending_direct_slots.clear();
                }
                #[cfg(not(exact_core_no_std))]
                8 => {
                    let (resource, value) = account_landed.as_ref().unwrap();
                    state.data.as_mut().unwrap().note_account_answer(*resource, value);
                }
                9 | 10 => state.session_port.as_ref().unwrap().set_effect(45, op == 10),
                11 => state.settled_guard_resources = guards.take().unwrap(),
                12 => {
                    let Ok((prepared, changed)) = outcome.take().unwrap() else { unreachable!() };
                    let commit = || install::<DATA, SELECT>(
                        state, &mut self.mounted, &mut self.journal, prepared,
                    );
                    #[cfg(test)]
                    work_tests::count_install(commit);
                    #[cfg(not(test))]
                    commit();
                    written = Some(changed);
                }
                #[cfg(not(exact_core_no_std))]
                13 => state.session_port.as_ref().unwrap().save_settings(
                    &self.plan, state, written.as_ref().unwrap(),
                ),
                14 => return Ok(self.rested(written.take().unwrap())),
                _ => panic!("turn conclusion {op}"),
            }
        }
        unreachable!("no terminal turn request")
