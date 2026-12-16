impl Session {
    pub(crate) fn pump_loader(&mut self, now_ms: u64) {
        #[cfg(all(exact_native, exact_dialogs))]
        {
            self.dialogs.last_now_ms = route(9, [self.dialogs.last_now_ms, now_ms, 0, 0, 0]);
        }
        #[cfg(feature = "ibex-carrier")]
        let live = self.ibex.is_some();
        #[cfg(not(feature = "ibex-carrier"))]
        let live = false;
        let flags = cfg!(exact_local_calls) as u64
            | (cfg!(feature = "ibex-carrier") as u64) << 1
            | (live as u64) << 2;
        let start = [
            self.shown_identity.construction.session,
            self.snapshot.header.generation as u64,
            flags,
            now_ms,
        ];
        let mut status = k::ah_lib_pump_loader(&mut self.ah_pump, &start).unwrap();
        while status == 4 {
            let [session, generation, ticket, op, _, _, time, _] = self.ah_pump;
            let mut reply = [session, generation, ticket, op, 0, 0, 0];
            match op {
                1 => {
                    let _ = self.engine.sync_auth_fence();
                }
                2 => {
                    let _ = self
                        .loader
                        .pump(&mut self.engine, &mut self.transport, time);
                }
                #[cfg(all(feature = "ibex-carrier", not(exact_local_calls)))]
                3 => {
                    let (verdicts, fenced) =
                        exact_core_engine::ibex_carrier::drive_ibex_calls_with_fence(
                            &mut self.engine,
                            self.ibex.as_mut().unwrap(),
                        );
                    reply[5] = verdicts.len() as u64;
                    reply[6] = fenced as u64;
                }
                #[cfg(exact_local_calls)]
                4 => self.pump_with_local_calls(time),
                5 => {
                    let _ = self.engine.forget_turns(self.engine.next_turn_index());
                }
                _ => unreachable!(),
            }
            status = k::ah_lib_pump_loader(&mut self.ah_pump, &reply).unwrap();
        }
        assert_eq!(status, 0);
    }
}
