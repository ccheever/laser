use super::*;
use ses_bindings as k;

impl<E: Carries + crate::Resolved + crate::Provenance> State<E> {
    pub(super) fn answer_report(
        &mut self,
        capability: CapabilityInfo,
        reply: Reply,
    ) -> api::DeliveryReport {
        let start = self.turns();
        let ticket = capability.ticket;
        let verdict = self.answer(capability, reply);
        let mut refusal = None;
        if k::ses_history_report(verdict as u32).unwrap() {
            let turns = self.engine.turns(start);
            for page in turns.chunks(256) {
                let view: Vec<_> = page
                    .iter()
                    .map(|t| match t.cause {
                        Cause::Deliver(ticket) => k::SesHistoryTurn {
                            ticket,
                            delivery: 1,
                        },
                        _ => k::SesHistoryTurn::default(),
                    })
                    .collect();
                if let Some(i) = k::ses_history_refusal(ticket, &view)
                    .unwrap()
                    .checked_sub(1)
                {
                    refusal = self
                        .engine
                        .detail(page[i as usize].index)
                        .and_then(|d| d.refusal);
                    break;
                }
            }
        }
        api::DeliveryReport { verdict, refusal }
    }

    pub(super) fn answer(&mut self, capability: CapabilityInfo, reply: Reply) -> Verdict {
        let auth = self.authorize(&capability);
        let code = auth.as_ref().err().copied().unwrap_or(Verdict::Accepted);
        match k::ses_history_answer(auth.is_ok(), code as u32, capability.owner).unwrap() {
            0 => code,
            1 => self.land(capability.ticket, auth.unwrap().clone(), reply),
            2 => {
                self.offer_current(&capability);
                code
            }
            _ => unreachable!(),
        }
    }

    pub(super) fn land(&mut self, ticket: Ticket, held: E::Capability, reply: Reply) -> Verdict {
        let mut step = k::ses_history_begin(ticket).unwrap();
        let mut saved = None;
        let result = self.engine.deliver_recorded(&held, reply, |r| {
            assert!(k::ses_history_admit(&mut step, 1).unwrap());
            saved = Some(r.clone());
        });
        let next = result
            .is_err()
            .then(|| self.engine.next_turn_index())
            .unwrap_or_default();
        let ok = result.is_ok();
        let verdict = result.unwrap_or_else(|v| v);
        let action =
            k::ses_history_finish(&mut step, ok, verdict as u32, next, self.turns()).unwrap();
        let ticket = step.ticket;
        match action {
            0 => (),
            1 => self.absorb(None),
            2 | 3 => {
                self.books.outstanding.remove(&ticket);
                self.absorb(Some((
                    ticket,
                    saved.expect("admitted reply has no journal record"),
                )));
            }
            _ => unreachable!(),
        }
        Verdict::ALL[step.verdict as usize]
    }

    pub fn test_delivery(&mut self, ticket: Ticket, reply: Reply) -> Result<Seen, String> {
        let work = self.books.held[&ticket].1.clone();
        let answer = self
            .handle(Op::Answer {
                capability: work.capability.clone(),
                reply,
            })
            .map_err(|r| r.message)?;
        let v = match &answer {
            Answer::Verdict(v) => Some(*v as u32),
            _ => None,
        };
        if k::ses_test_delivery(v.is_some(), v.unwrap_or_default()).unwrap() {
            Ok(work)
        } else {
            let name = record::message(
                32 + v.expect("Answer always produces Verdict"),
                0,
                0,
                "",
                "",
                "",
            );
            Err(record::message(67, 0, 0, &name, "", ""))
        }
    }
}
