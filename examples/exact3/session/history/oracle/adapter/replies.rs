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
            for turn in self.engine.turns(start) {
                let id = match turn.cause {
                    Cause::Deliver(t) => Some(t),
                    _ => None,
                };
                if k::ses_history_match(ticket, id.unwrap_or_default(), id.is_some()).unwrap() {
                    refusal = self.engine.detail(turn.index).and_then(|d| d.refusal);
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
        let mut saved = None;
        let result = self
            .engine
            .deliver_recorded(&held, reply, |r| saved = Some(r.clone()));
        let next = result
            .is_err()
            .then(|| self.engine.next_turn_index())
            .unwrap_or_default();
        let action =
            k::ses_history_land(result.is_ok(), saved.is_some(), next, self.turns()).unwrap();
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
        result.unwrap_or_else(|v| v)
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
            Err(format!("the door refused the test failure: {answer:?}"))
        }
    }
}
