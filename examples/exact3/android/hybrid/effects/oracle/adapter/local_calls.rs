use crate::ah_k as k;
pub(crate) struct LocalCalls {
    state: Vec<u64>,
    frames: Vec<u8>,
    loans: Vec<Capability>,
    slots: [u32; 1],
    ids: Vec<u64>,
    scripts: BTreeMap<u64, (Capability, LocalCall)>,
}
impl Default for LocalCalls {
    fn default() -> Self {
        Self {
            state: vec![0; 5],
            frames: vec![],
            loans: vec![],
            slots: [0],
            ids: vec![],
            scripts: BTreeMap::new(),
        }
    }
}
impl LocalCalls {
    fn bind(&mut self, id: u64, cap: Capability) {
        self.ids.resize(self.loans.len() + 1, 0);
        let at = k::ah_slot_change(&mut self.slots, &mut self.ids, id, true).unwrap();
        self.loans
            .insert(usize::try_from(at).unwrap().checked_sub(1).unwrap(), cap);
    }
    fn unbind(&mut self, id: u64) -> Capability {
        let at = k::ah_slot_change(&mut self.slots, &mut self.ids, id, false).unwrap();
        self.loans
            .remove(usize::try_from(at).unwrap().checked_sub(1).unwrap())
    }
    fn retired(ids: &[u64], admitted: &[u8]) -> Vec<u64> {
        let mut retired = vec![0; ids.len()];
        let n = k::ah_script_prune(ids, admitted, &mut retired).unwrap();
        assert!(n <= ids.len() as u64);
        retired.truncate(n as usize);
        retired
    }
    fn next(&mut self) -> u64 {
        let id = k::ah_local_next(&mut self.state).unwrap();
        assert_ne!(id, 0, "call serial exhausted");
        id
    }
    fn issue(
        &mut self,
        cap: Capability,
        package: &str,
        name: &str,
        args: &[u8],
        grant: u64,
        mutation: bool,
        live: bool,
        script: u64,
        request: u64,
    ) {
        let size = k::ah_call_reserve(
            &self.state,
            package.len().try_into().unwrap(),
            name.len().try_into().unwrap(),
            args.len().try_into().unwrap(),
        )
        .unwrap();
        assert_ne!(size, u64::MAX);
        self.state.resize((size >> 32) as usize, 0);
        self.frames.resize(size as u32 as usize, 0);
        let status = k::ah_local_issue(
            &mut self.state,
            &mut self.frames,
            cap.ticket(),
            grant,
            mutation,
            live,
            package.as_bytes(),
            name.as_bytes(),
            args,
            script,
            request,
        )
        .unwrap();
        assert_eq!(status, 1, "call serial exhausted");
        self.bind(self.state[0], cap);
    }
    fn advance(
        &mut self,
        id: u64,
        cap: &Capability,
        mut call: LocalCall,
        activation: u64,
        mutation: bool,
    ) -> Option<Reply> {
        if let Some(reply) = call.take_reply() {
            return Some(reply);
        }
        for r in call.take_requests() {
            self.issue(
                cap.clone(),
                &r.package,
                &r.operation,
                &r.args,
                activation,
                mutation,
                false,
                id,
                r.id,
            );
        }
        self.scripts.insert(id, (cap.clone(), call));
        None
    }
}
impl Session {
    pub(crate) fn pump_after_activation(&mut self, verdict: Verdict, now: u64) {
        assert!(
            k::ah_local_activate(&mut self.local_calls.state, verdict == Verdict::Accepted)
                .unwrap(),
            "call serial exhausted"
        );
        self.pump_loader(now)
    }
    pub(crate) fn pump_with_local_calls(&mut self, now: u64) {
        let c = &mut self.local_calls;
        k::ah_local_activate(&mut c.state, false).unwrap();
        let mut grant = [0];
        let mut progressed = true;
        while k::ah_local_drain(&mut c.state, progressed, &mut grant).unwrap() {
            self.engine.sync_auth_fence();
            let _ = self.loader.pump(&mut self.engine, &mut self.transport, now);
            let calls = self.engine.released_calls();
            progressed = false;
            for call in calls {
                let fenced = self.engine.sync_auth_fence();
                let admitted = self.engine.check_reply_admitted(&call.capability).is_ok();
                let plan = self.engine.plan();
                let mutation = plan
                    .mutations
                    .iter()
                    .any(|m| plan.str(m.name) == call.target);
                let row = plan.module_named(&call.source);
                let package = row.map_or("", |r| plan.str(r.package));
                let op = k::ah_local_route(
                    fenced,
                    admitted,
                    row.is_some(),
                    self.ibex.is_some(),
                    !plan.modules.is_empty(),
                    package.as_bytes(),
                )
                .unwrap();
                let reply = match op {
                    0 => continue,
                    1 => {
                        let row = row.unwrap();
                        c.issue(
                            call.capability,
                            package,
                            plan.str(row.declared),
                            &call.args,
                            grant[0],
                            mutation,
                            row.live,
                            0,
                            0,
                        );
                        continue;
                    }
                    2 => self.ibex.as_mut().unwrap().answer(&call),
                    3 => {
                        let job = self
                            .ibex
                            .as_mut()
                            .unwrap()
                            .start_local_call(&call.source, &call.args);
                        let id = c.next();
                        let Some(r) = c.advance(id, &call.capability, job, grant[0], mutation)
                        else {
                            continue;
                        };
                        r
                    }
                    4 => unavailable(),
                    5 => {
                        progressed = true;
                        break;
                    }
                    _ => unreachable!(),
                };
                if !self.engine.sync_auth_fence() {
                    let _ = self.engine.deliver(&call.capability, reply);
                }
                progressed = true;
            }
        }
    }
    pub fn take_local_calls(&mut self) -> Vec<u8> {
        self.engine.sync_auth_fence();
        let c = &mut self.local_calls;
        let admitted = c
            .loans
            .iter()
            .map(|cap| self.engine.check_reply_admitted(cap).is_ok() as u8)
            .collect::<Vec<_>>();
        let bytes = k::ah_call_output(&c.state, &admitted).unwrap();
        assert_ne!(bytes, u64::MAX);
        let mut dst = vec![0; bytes as usize];
        let n = k::ah_local_calls_take_local_calls(&mut c.state, &c.frames, &admitted, &mut dst)
            .unwrap();
        dst.truncate(usize::try_from(n).unwrap());
        let mut old = std::mem::take(&mut c.loans)
            .into_iter()
            .map(Some)
            .collect::<Vec<_>>();
        let mut ids = Vec::new();
        for i in 0..c.state[1] as usize {
            let id = c.state[5 + 8 * i];
            let at = k::ah_slot_find(&c.slots, &c.ids, id).unwrap();
            ids.push((id, old[at.checked_sub(1).unwrap() as usize].take().unwrap()));
        }
        c.slots = [0];
        for (id, cap) in ids {
            c.bind(id, cap);
        }
        let (ids, admission): (Vec<_>, Vec<_>) = c
            .scripts
            .iter()
            .map(|(id, (cap, _))| (*id, self.engine.check_reply_admitted(cap).is_ok() as u8))
            .unzip();
        for id in LocalCalls::retired(&ids, &admission) {
            c.scripts.remove(&id);
        }
        dst
    }
    pub fn publish_local_sample(&mut self, id: u64, sequence: u64, bytes: &[u8]) -> bool {
        self.engine.sync_auth_fence();
        let c = &mut self.local_calls;
        let candidate =
            k::ah_local_calls_publish_local_sample(&mut c.state, id, sequence, 0).unwrap();
        let mut op = k::ah_sample_next(0, candidate as u32).unwrap();
        if op == 0 {
            return false;
        }
        let value = exact_plan::Value::from_bytes(bytes);
        op = k::ah_sample_next(op, value.is_ok() as u32).unwrap();
        if op == 2 {
            let at = k::ah_slot_find(&c.slots, &c.ids, id)
                .unwrap()
                .checked_sub(1)
                .unwrap() as usize;
            let response = self
                .engine
                .publish_module_value(&c.loans[at], sequence, value.unwrap());
            op = k::ah_sample_next(op, response as u32).unwrap();
        }
        k::ah_local_calls_publish_local_sample(&mut c.state, id, sequence, op - 2).unwrap()
    }
    pub fn complete_local_call(&mut self, id: u64, bytes: Option<Vec<u8>>, now: u64) -> bool {
        let c = &mut self.local_calls;
        let mut released = [0; 3];
        if k::ah_local_calls_complete_local_call(&mut c.state, id, &mut released).unwrap() != 1 {
            return false;
        }
        let cap = c.unbind(id);
        assert_eq!(cap.ticket(), released[0]);
        self.engine.sync_auth_fence();
        if self.engine.check_reply_admitted(&cap).is_err() {
            return false;
        }
        let mut continuation = [0; 2];
        let op = k::ah_local_resume(&released, bytes.is_some(), &mut continuation).unwrap();
        let [script, request] = continuation;
        let reply = if matches!(op, 3 | 4) {
            let Some((_, mut job)) = c.scripts.remove(&script) else {
                return false;
            };
            if job
                .complete(
                    request,
                    bytes.ok_or_else(|| "Android module operation failed".to_owned()),
                )
                .is_err()
            {
                unavailable()
            } else if let Some(r) = c.advance(script, &cap, job, 0, false) {
                r
            } else {
                return true;
            }
        } else {
            match op {
                1 => Reply::Called(Ok(bytes.unwrap())),
                2 => unavailable(),
                _ => unreachable!(),
            }
        };
        let verdict = self.engine.deliver(&cap, reply);
        self.pump_loader(now);
        matches!(verdict, Verdict::Queued | Verdict::Accepted)
    }
}
