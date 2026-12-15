fn pump_door(&mut self) -> bool {
    let mut ops = [0; 10];
    let n = k::ao_batch(&mut ops).unwrap() as usize;
    let mut cancelled = Vec::new();
    for &op in &ops[..n] {
        match op {
            1 => {
                let (rows, payloads) = self.inbox.take();
                for (row, completion) in rows.chunks_exact(2).zip(payloads) {
                    if row[0] & 256 != 0 {
                        self.retire(row[1], false);
                    }
                    if row[0] & 512 == 0 {
                        continue;
                    }
                    let door = self.door.as_mut().unwrap();
                    let verdict = match (row[0] & 255, completion) {
                        (1, Completion::Authorized(ticket, callback)) => {
                            door.authorized(&ticket, callback)
                        }
                        (2, Completion::Exchanged(_, ticket, done)) => {
                            door.exchanged(&ticket, done)
                        }
                        (3, Completion::Refreshed(_, ticket, done)) => {
                            door.refreshed(&ticket, done)
                        }
                        (4, Completion::Answered(_, capability, reply)) => {
                            door.deliver(&capability, reply)
                        }
                        _ => unreachable!(),
                    };
                    k::ao_verdict_stale(&mut self.frame, verdict == Verdict::StaleGeneration)
                        .unwrap();
                }
            }
            2 => {
                self.door.as_mut().unwrap().pump();
            }
            3 => {
                for work in self.door.as_mut().unwrap().take_sign_in() {
                    let ticket = work.ticket().clone();
                    let inbox = self.inbox.clone();
                    match work.step() {
                        SignInStep::Authorize { url } => {
                            inbox.owe();
                            self.carrier.authorize(
                                url,
                                &self.callback,
                                Box::new(move |end, url| {
                                    inbox.push(Completion::Authorized(ticket, answer(end, &url)));
                                }),
                            );
                        }
                        SignInStep::Exchange { .. } => {
                            let (id, transport) = self.exchange(Some(ticket.clone()));
                            off_main(move || match work.exchange_with(&transport) {
                                Some(done) => inbox.push(Completion::Exchanged(id, ticket, done)),
                                None => inbox.push(Completion::Unsent(id)),
                            });
                        }
                    }
                }
            }
            4 => {
                for step in self.door.as_mut().unwrap().take_refresh() {
                    let (id, transport) = self.exchange(None);
                    let inbox = self.inbox.clone();
                    off_main(move || {
                        let done = step.refresh_with(&transport);
                        inbox.push(Completion::Refreshed(id, step.ticket().clone(), done));
                    });
                }
            }
            5 => {
                for work in self.door.as_mut().unwrap().take_work() {
                    let capability = work.capability().clone();
                    let ticket = AccountEngine::info(capability.engine()).ticket;
                    let generation = capability.generation();
                    let id = k::ao_next(&self.frame).unwrap();
                    let inbox = self.inbox.clone();
                    let carrier = self.carrier.clone();
                    // The door retains the lease until registration returns.
                    let sent = self.door.as_mut().unwrap().dispatch(&work, move |out| {
                        inbox.owe();
                        let request = crate::Request {
                            id,
                            method: out.method.into(),
                            url: out.url.into(),
                            headers: out.headers.to_vec(),
                            body: out.body.to_vec(),
                        };
                        carrier.send(
                            request,
                            Box::new(move |answer: Answer| {
                                inbox.push(Completion::Answered(id, capability, answer.reply()));
                            }),
                        );
                    });
                    if sent.is_ok() {
                        assert_eq!(
                            self.register(Flight {
                                generation,
                                ticket: Some(ticket),
                                attempt: None,
                                gate: None
                            }),
                            id
                        );
                    }
                }
            }
            6 => {
                cancelled = self
                    .engine()
                    .map(Engine::take_cancelled)
                    .unwrap_or_default();
            }
            7 => {
                let door = self.door.as_mut().unwrap();
                for call in door.take_calls() {
                    let failure = CallFailure {
                        kind: CallFailureKind::Unavailable,
                        message: format!(
                            "the Apple account host answers no app call `{}`",
                            call.source
                        ),
                    };
                    door.deliver(&call.capability, Reply::Called(Err(failure)));
                }
            }
            8 => self.cancel(1, 0, &cancelled, None),
            9 => {
                let open = self.door.as_ref().unwrap().attempt().cloned();
                self.cancel(2, 0, &[], open.as_ref());
            }
            10 => return self.follow_engine(),
            _ => unreachable!(),
        }
    }
    unreachable!()
}
fn register(&mut self, flight: Flight) -> u64 {
    self.rows.resize(self.rows.len() + 2, 0);
    let id = k::ao_issue(&mut self.frame, &mut self.rows, flight.generation).unwrap();
    assert_ne!(id, 0);
    self.in_flight.push(flight);
    id
}
fn exchange(&mut self, attempt: Option<SignInTicket>) -> (u64, HostTransport) {
    let gate = Arc::new(ExchangeGate::default());
    let id = self.register(Flight {
        generation: self.generation(),
        ticket: None,
        attempt,
        gate: Some(gate.clone()),
    });
    self.inbox.owe();
    (id, HostTransport::gated(self.carrier.clone(), id, gate))
}
