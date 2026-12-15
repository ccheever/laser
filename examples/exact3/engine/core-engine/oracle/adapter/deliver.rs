    fn deliver(&mut self, capability: &Capability, reply: Reply) -> Verdict {
        let mut step = 0;
        loop {
            step = ce_bindings::ce_direct_call(0, step, cfg!(not(exact_core_no_std)), false).unwrap();
            match step {
                1 => { self.sync_auth_fence(); }
                2 => return self.deliver_reply(capability, reply),
                other => panic!("bad delivery request {other}"),
            }
        }
    }

    #[cfg(not(exact_core_no_std))]
    fn replay_delivery(
        &mut self,
        capability: &Capability,
        reply: Reply,
        arrival: Option<Arrival>,
    ) -> Verdict {
        let mut step = 0;
        loop {
            step = ce_bindings::ce_direct_call(1, step, true, false).unwrap();
            match step {
                1 => { self.sync_auth_fence(); }
                3 => return self.replay_delivered(capability, reply, arrival),
                other => panic!("bad replay request {other}"),
            }
        }
    }
