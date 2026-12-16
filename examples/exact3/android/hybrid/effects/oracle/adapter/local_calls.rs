use crate::ah_effect_loans::Loans;
use crate::ah_k as k;
pub(crate) struct LocalCalls {
    state: Vec<u64>,
    frames: Vec<u8>,
    loans: Loans<Capability>,
    #[cfg(feature = "ibex-carrier")]
    scripts: Loans<(Capability, LocalCall)>,
}
impl Default for LocalCalls {
    fn default() -> Self {
        Self {
            state: vec![0; 5],
            frames: vec![],
            loans: Loans::default(),
            #[cfg(feature = "ibex-carrier")]
            scripts: Loans::default(),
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
        live: bool,
        script: u64,
        request: u64,
    ) {
        let sizes = k::ah_call_reserve(
            &self.state,
            package.len().try_into().unwrap(),
            name.len().try_into().unwrap(),
            args.len().try_into().unwrap(),
        )
        .unwrap();
        assert_ne!(sizes, u64::MAX);
        self.state.resize((sizes >> 32) as usize, 0);
        self.frames.resize(sizes as u32 as usize, 0);
        let status = k::ah_local_issue(
            &mut self.state,
            &mut self.frames,
            cap.ticket(),
            grant,
            true,
            live,
            package.as_bytes(),
            name.as_bytes(),
            args,
            script,
            request,
        )
        .unwrap();
        assert_eq!(status, 1, "call serial exhausted");
        self.loans.insert(self.state[0], cap);
    }
    #[cfg(feature = "ibex-carrier")]
    fn advance(
        &mut self,
        id: u64,
        cap: &Capability,
        mut call: LocalCall,
        activation: u64,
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
                false,
                id,
                r.id,
            );
            op = k::ah_local_advance(&mut cursor, 0).unwrap();
        }
        assert_eq!(op, 3);
        self.scripts.insert(id, (cap.clone(), call));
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

fn names<'a>(rows: impl Iterator<Item = &'a str>) -> (Vec<u8>, Vec<u32>) {
    let mut data = Vec::new();
    let mut ends = Vec::new();
    for s in rows {
        data.extend_from_slice(s.as_bytes());
        ends.push(data.len().try_into().unwrap());
    }
    (data, ends)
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
                        let (mutations, mutation_ends) =
                            names(plan.mutations.iter().map(|m| plan.str(m.name)));
                        let (modules, module_ends) = names(
                            plan.modules
                                .iter()
                                .map(|m| plan.str(plan.sources[m.source.0 as usize].name)),
                        );
                        let mut activated = [0];
                        let index = k::ah_local_lookup(
                            &mutations,
                            &mutation_ends,
                            call.target.as_bytes(),
                            &modules,
                            &module_ends,
                            call.source.as_bytes(),
                            grant[0],
                            &mut activated,
                        )
                        .unwrap();
                        let row = usize::try_from(index).ok().map(|i| &plan.modules[i]);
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
                                    activated[0],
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
                                c.advance(id, &call.capability, job, activated[0])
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
            .objects
            .iter()
            .map(|cap| self.engine.check_reply_admitted(cap).is_ok() as u8)
            .collect::<Vec<_>>();
        let need = k::ah_call_output(&c.state, &admitted).unwrap();
        assert_ne!(need, u64::MAX);
        let mut dst = vec![0; need as usize];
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
        c.loans.prune(&admitted);
        assert_eq!(c.loans.count[0] as u64, c.state[1]);
        #[cfg(feature = "ibex-carrier")]
        {
            let admitted = c
                .scripts
                .objects
                .iter()
                .map(|(cap, _)| self.engine.check_reply_admitted(cap).is_ok() as u8)
                .collect::<Vec<_>>();
            c.scripts.prune(&admitted);
        }
        dst
    }
    #[cfg(feature = "app-modules")]
    pub fn publish_local_sample(&mut self, id: u64, sequence: u64, bytes: &[u8]) -> bool {
        self.engine.sync_auth_fence();
        let c = &mut self.local_calls;
        let mut slot = [0];
        let mut step = |op, reply| {
            k::ah_local_sample(&mut c.state, id, sequence, op, reply, &mut slot).unwrap()
        };
        let decode = step(0, 0);
        if decode == 0 {
            return false;
        }
        assert_eq!(decode, 1);
        let value = sample(bytes);
        let publish = step(decode, value.is_some() as u32);
        if publish == 0 {
            return false;
        }
        assert_eq!(publish, 2);
        let verdict = self.engine.publish_module_value(
            &c.loans.objects[slot[0] as usize],
            sequence,
            value.unwrap(),
        );
        k::ah_local_sample(
            &mut c.state,
            id,
            sequence,
            publish,
            verdict as u32,
            &mut slot,
        )
        .unwrap()
            == 4
    }
    pub fn complete_local_call(&mut self, id: u64, bytes: Option<Vec<u8>>, now: u64) -> bool {
        let c = &mut self.local_calls;
        let mut released = [0; 4];
        if k::ah_local_calls_complete_local_call(&mut c.state, id, &mut released).unwrap() != 1 {
            return false;
        }
        let cap = c.loans.remove(id).unwrap();
        assert_eq!(cap.ticket(), released[0]);
        self.engine.sync_auth_fence();
        let admitted = self.engine.check_reply_admitted(&cap).is_ok();
        let mut pair = [0; 2];
        let route = k::ah_local_finish(&released, admitted, bytes.is_some(), &mut pair).unwrap();
        let reply = match route {
            0 => return false,
            1 => Reply::Called(Ok(bytes.unwrap())),
            2 => unavailable(),
            #[cfg(feature = "ibex-carrier")]
            3 | 4 => {
                let Some((_, mut job)) = c.scripts.remove(pair[0]) else {
                    return false;
                };
                let response = if route == 3 {
                    Ok(bytes.unwrap())
                } else {
                    Err(failure_message())
                };
                let ok = job.complete(pair[1], response).is_ok();
                match k::ah_local_result(1, ok as u32).unwrap() {
                    2 => unavailable(),
                    3 => match c.advance(pair[0], &cap, job, 0) {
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
        k::ah_local_result(2, verdict as u32).unwrap() == 1
    }
}
