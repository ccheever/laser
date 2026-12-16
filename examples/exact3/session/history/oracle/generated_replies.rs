//! The original replies implementation runs against a controllable engine.
use super::{k, next};
use exact_engine_api::Verdict;
use std::collections::{HashMap, HashSet};

type Ticket = u64;
type Reply = u64;
#[derive(Clone)]
struct CapabilityInfo {
    owner: u64,
    ticket: u64,
}
#[derive(Clone)]
struct Seen {
    capability: CapabilityInfo,
}
#[derive(PartialEq)]
enum Cause {
    Deliver(u64),
    Other,
}
struct Turn {
    index: u64,
    cause: Cause,
}
struct Detail {
    refusal: Option<u64>,
}
struct Refused {
    message: String,
}
enum Op {
    Answer {
        capability: CapabilityInfo,
        reply: Reply,
    },
}
#[derive(Debug)]
enum Answer {
    Verdict(Verdict),
}
mod api {
    pub struct DeliveryReport {
        pub verdict: super::Verdict,
        pub refusal: Option<u64>,
    }
}
struct Books {
    held: HashMap<u64, ((), Seen)>,
    outstanding: HashSet<u64>,
}
struct State<E: Carries> {
    engine: E,
    books: Books,
    authorized: Result<E::Capability, Verdict>,
    offered: bool,
    absorbed: Option<Option<(Ticket, Reply)>>,
}
impl<E: Carries + crate::Resolved + crate::Provenance> State<E> {
    fn turns(&self) -> u64 {
        9
    }
    fn authorize(&self, _: &CapabilityInfo) -> Result<&E::Capability, Verdict> {
        self.authorized.as_ref().map_err(|v| *v)
    }
    fn offer_current(&mut self, _: &CapabilityInfo) {
        self.offered = true
    }
    fn absorb(&mut self, t: Option<(Ticket, Reply)>) {
        self.absorbed = Some(t)
    }
    fn handle(&mut self, op: Op) -> Result<Answer, Refused> {
        let Op::Answer { capability, reply } = op;
        Ok(Answer::Verdict(self.answer(capability, reply)))
    }
}
trait Carries {
    type Capability: Clone;
    fn deliver_recorded(
        &mut self,
        _: &Self::Capability,
        r: Reply,
        save: impl FnOnce(&Reply),
    ) -> Result<Verdict, Verdict>;
    fn turns(&self, start: u64) -> Vec<Turn>;
    fn detail(&self, id: u64) -> Option<Detail> {
        Some(Detail { refusal: Some(id) })
    }
    fn next_turn_index(&self) -> u64;
}
struct Engine {
    padding: usize,
    rows: [k::SesHistoryTurn; 4],
    next: u64,
    admit: bool,
    verdict: Verdict,
}
impl crate::Resolved for Engine {
    fn resolved(&self) -> Result<Option<crate::Frame>, String> {
        unreachable!()
    }
}
impl crate::Provenance for Engine {}
impl Carries for Engine {
    type Capability = u64;
    fn deliver_recorded(
        &mut self,
        _: &u64,
        r: Reply,
        save: impl FnOnce(&Reply),
    ) -> Result<Verdict, Verdict> {
        if self.admit {
            save(&r);
            Ok(self.verdict)
        } else {
            Err(self.verdict)
        }
    }
    fn next_turn_index(&self) -> u64 {
        self.next
    }
    fn turns(&self, start: u64) -> Vec<Turn> {
        assert_eq!(start, 9);
        (0..self.padding)
            .map(|_| Turn {
                index: 0,
                cause: Cause::Other,
            })
            .chain(self.rows.iter().enumerate().map(|(i, row)| Turn {
                index: i as u64 + 1,
                cause: if row.delivery == 1 {
                    Cause::Deliver(row.ticket)
                } else {
                    Cause::Other
                },
            }))
            .collect()
    }
}
pub fn trace(
    i: u32,
    s: &mut u64,
) -> (
    u32,
    Option<u64>,
    bool,
    bool,
    Option<Option<(Ticket, Reply)>>,
    Result<(), String>,
) {
    let ticket = match i % 4 {
        0 => 0,
        1 => u64::MAX,
        _ => next(s),
    };
    let cap = CapabilityInfo {
        ticket,
        owner: next(s) % 2,
    };
    let verdict = Verdict::ALL[i as usize % Verdict::ALL.len()];
    let auth = i % 3 != 0;
    let admit = next(s) % 2 != 0;
    let advance = 8 + next(s) % 3;
    let rows = std::array::from_fn(|_| k::SesHistoryTurn {
        ticket: if next(s) % 2 == 0 { ticket } else { !ticket },
        delivery: (next(s) % 2) as u32,
    });
    let engine = Engine {
        rows,
        padding: match i % 31 {
            0 => 255,
            1 => 256,
            2 => 513,
            _ => 0,
        },
        next: advance,
        admit,
        verdict,
    };
    let mut state = State {
        engine,
        books: Books {
            held: HashMap::from([(
                ticket,
                (
                    (),
                    Seen {
                        capability: cap.clone(),
                    },
                ),
            )]),
            outstanding: HashSet::from([ticket]),
        },
        authorized: if auth { Ok(1) } else { Err(verdict) },
        offered: false,
        absorbed: None,
    };
    let reply = next(s);
    let report = state.answer_report(cap.clone(), reply);
    let effects = (
        state.offered,
        state.books.outstanding.is_empty(),
        state.absorbed,
    );
    let door = state.test_delivery(ticket, reply).map(|_| ());
    (
        report.verdict as u32,
        report.refusal,
        effects.0,
        effects.1,
        effects.2,
        door,
    )
}
