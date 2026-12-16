use crate::ah_k as k;
pub(crate) struct LocalCalls {
    state: Vec<u64>,
    frames: Vec<u8>,
    loans: Vec<Capability>,
    #[cfg(feature = "ibex-carrier")]
    scripts: Vec<(Capability, LocalCall)>,
    directory: Vec<u64>,
}
impl Default for LocalCalls {
    fn default() -> Self {
        Self {
            state: vec![0; 5],
            frames: vec![],
            loans: Vec::new(),
            #[cfg(feature = "ibex-carrier")]
            scripts: Vec::new(),
            directory: vec![0],
        }
    }
}
impl LocalCalls {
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
        self.state.resize(13 + 8 * self.loans.len(), 0);
        let end = self.state[2] as usize + 24 + package.len() + name.len() + args.len();
        self.frames.resize(end, 0);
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
        self.loans.push(cap);
    }
    #[cfg(feature = "ibex-carrier")]
    fn advance(
        &mut self,
        id: u64,
        cap: &Capability,
        mut call: LocalCall,
        activation: u64,
        mutation: bool,
    ) -> Option<Reply> {
        let reply = call.take_reply();
        let mut cursor = [0; 3];
        let op = k::ah_local_advance(&mut cursor, reply.is_some() as u64).unwrap();
        if op == 4 {
            return reply;
        }
        assert_eq!(op, 1);
        let requests = call.take_requests();
        let mut op = k::ah_local_advance(&mut cursor, requests.len() as u64).unwrap();
        while op == 2 {
            let r = &requests[cursor[1] as usize];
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
            op = k::ah_local_advance(&mut cursor, 0).unwrap();
        }
        assert_eq!(op, 3);
        self.directory.resize(self.scripts.len() + 2, 0);
        let index = k::ah_local_script(&mut self.directory, id, true).unwrap();
        assert_eq!(index as usize, self.scripts.len());
        self.scripts.push((cap.clone(), call));
        None
    }
}
fn failure_message() -> String {
    let mut bytes = [0; 64];
    let n = k::ah_local_failure(&mut bytes).unwrap();
    String::from_utf8(bytes[..n as usize].to_vec()).unwrap()
}
fn unavailable() -> Reply {
    Reply::Called(Err(CallFailure {
        kind: CallFailureKind::Unavailable,
        message: failure_message(),
    }))
}

fn named<'a>(names: impl Iterator<Item = &'a str>, name: &str) -> Option<usize> {
    let mut data = Vec::new();
    let mut ends = Vec::new();
    for s in names {
        data.extend_from_slice(s.as_bytes());
        ends.push(data.len().try_into().unwrap());
    }
    usize::try_from(k::ah_local_named(&data, &ends, name.as_bytes()).unwrap()).ok()
}
fn keep_loans<T>(loans: &mut Vec<T>, indices: &[u32]) {
    for (dst, src) in indices.iter().enumerate() {
        loans.swap(dst, *src as usize)
    }
    loans.truncate(indices.len());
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
            let mut batch = [0; 4];
            let mut op = k::ah_local_batch(&mut batch, calls.len() as u64).unwrap();
            let mut reply = None;
            while op != 6 {
                let call = &calls[batch[1] as usize];
                let value = match op {
                    1 | 4 => self.engine.sync_auth_fence() as u64,
                    2 => self.engine.check_reply_admitted(&call.capability).is_ok() as u64,
                    3 => {
                        let plan = self.engine.plan();
                        let mutation = grant[0] != 0
                            && named(
                                plan.mutations.iter().map(|m| plan.str(m.name)),
                                &call.target,
                            )
                            .is_some();
                        let row = named(
                            plan.modules
                                .iter()
                                .map(|m| plan.str(plan.sources[m.source.0 as usize].name)),
                            &call.source,
                        )
                        .map(|i| &plan.modules[i]);
                        #[cfg(feature = "ibex-carrier")]
                        let carrier = self.ibex.is_some();
                        #[cfg(not(feature = "ibex-carrier"))]
                        let carrier = false;
                        let package = row.map_or("", |r| plan.str(r.package));
                        let op = k::ah_local_route(
                            false,
                            true,
                            row.is_some(),
                            carrier,
                            !plan.modules.is_empty(),
                            package.as_bytes(),
                        )
                        .unwrap();
                        reply = match op {
                            1 => {
                                let row = row.unwrap();
                                c.issue(
                                    call.capability.clone(),
                                    package,
                                    plan.str(row.declared),
                                    &call.args,
                                    grant[0],
                                    mutation,
                                    row.live,
                                    0,
                                    0,
                                );
                                None
                            }
                            #[cfg(feature = "ibex-carrier")]
                            2 => Some(self.ibex.as_mut().unwrap().answer(call)),
                            #[cfg(feature = "ibex-carrier")]
                            3 => {
                                let job = self
                                    .ibex
                                    .as_mut()
                                    .unwrap()
                                    .start_local_call(&call.source, &call.args);
                                let id = c.next();
                                c.advance(id, &call.capability, job, grant[0], mutation)
                            }
                            4 => Some(unavailable()),
                            _ => unreachable!(),
                        };
                        reply.is_some() as u64
                    }
                    5 => {
                        let _ = self.engine.deliver(&call.capability, reply.take().unwrap());
                        0
                    }
                    _ => unreachable!(),
                };
                op = k::ah_local_batch(&mut batch, value).unwrap();
            }
            progressed = batch[3] != 0;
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
        let mut dst = vec![0; c.frames.len() + 12 * admitted.len()];
        let mut keep = vec![0; admitted.len()];
        let n = k::ah_local_calls_take_local_calls(
            &mut c.state,
            &c.frames,
            &admitted,
            &mut dst,
            &mut keep,
        )
        .unwrap();
        dst.truncate(usize::try_from(n).unwrap());
        keep_loans(&mut c.loans, &keep[..c.state[1] as usize]);
        #[cfg(feature = "ibex-carrier")]
        {
            let admitted = c
                .scripts
                .iter()
                .map(|(cap, _)| self.engine.check_reply_admitted(cap).is_ok() as u8)
                .collect::<Vec<_>>();
            keep.resize(admitted.len(), 0);
            let n = k::ah_local_prune(&mut c.directory, &admitted, &mut keep).unwrap();
            keep_loans(&mut c.scripts, &keep[..usize::try_from(n).unwrap()]);
        }
        dst
    }
    #[cfg(feature = "app-modules")]
    pub fn publish_local_sample(&mut self, id: u64, sequence: u64, bytes: &[u8]) -> bool {
        self.engine.sync_auth_fence();
        let c = &mut self.local_calls;
        let mut slot = [0];
        if !k::ah_local_calls_publish_local_sample(&mut c.state, id, sequence, 0, &mut slot)
            .unwrap()
        {
            return false;
        }
        let accepted = sample(bytes).is_some_and(|value| {
            self.engine
                .publish_module_value(&c.loans[slot[0] as usize], sequence, value)
                == Verdict::Accepted
        });
        k::ah_local_calls_publish_local_sample(
            &mut c.state,
            id,
            sequence,
            1 + accepted as u32,
            &mut slot,
        )
        .unwrap()
    }
    pub fn complete_local_call(&mut self, id: u64, bytes: Option<Vec<u8>>, now: u64) -> bool {
        let c = &mut self.local_calls;
        let mut released = [0; 4];
        if k::ah_local_calls_complete_local_call(&mut c.state, id, &mut released).unwrap() != 1 {
            return false;
        }
        let cap = c.loans.remove(released[3] as usize);
        assert_eq!(cap.ticket(), released[0]);
        self.engine.sync_auth_fence();
        let admitted = self.engine.check_reply_admitted(&cap).is_ok();
        let reply = match k::ah_local_result(0, admitted, bytes.is_some(), released[1]).unwrap() {
            0 => return false,
            1 => Reply::Called(Ok(bytes.unwrap())),
            2 => unavailable(),
            #[cfg(feature = "ibex-carrier")]
            3 => {
                let slot = k::ah_local_script(&mut c.directory, released[1], false).unwrap();
                let Ok(index) = usize::try_from(slot) else {
                    return false;
                };
                let (_, mut job) = c.scripts.remove(index);
                let ok = job
                    .complete(released[2], bytes.ok_or_else(failure_message))
                    .is_ok();
                match k::ah_local_result(1, ok, false, released[1]).unwrap() {
                    2 => unavailable(),
                    3 => match c.advance(released[1], &cap, job, 0, false) {
                        Some(reply) => reply,
                        None => return true,
                    },
                    _ => unreachable!(),
                }
            }
            _ => unreachable!(),
        };
        let verdict = self.engine.deliver(&cap, reply);
        self.pump_loader(now);
        k::ah_local_result(
            2,
            matches!(verdict, Verdict::Queued | Verdict::Accepted),
            false,
            0,
        )
        .unwrap()
            == 1
    }
}
