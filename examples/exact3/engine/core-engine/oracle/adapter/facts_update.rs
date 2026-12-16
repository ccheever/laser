        // Registration one is the caller's single-use closure, and the
        // only unpublished clone occupies candidate slot one.
        let mut job = ce_bindings::ce_facts_start(1, 1, self.session.is_some() as u32).unwrap();
        match ce_bindings::ce_facts_request(&mut job).unwrap() {
            1 => update(&mut next),
            _ => unreachable!("missing fact update request"),
        }
        let completion = match ce_bindings::ce_facts_updated(&mut job, 1).unwrap() {
            0 => 0,
            1 => ce_completion(self.session.as_mut().unwrap().update_host_facts(next.clone())),
            _ => unreachable!("unknown session"),
        };
        let op = ce_bindings::ce_update_host_facts(false, true, completion).unwrap();
        match ce_bindings::ce_facts_complete(&mut job, 1, op).unwrap() {
            0 => Verdict::ALL[op as usize],
            1 => {
                self.host.facts = Some(Box::new(next));
                if op == 45 {
                    self.view.status.changed(false);
                }
                Verdict::Accepted
            }
            _ => unreachable!("unknown host sample"),
        }
