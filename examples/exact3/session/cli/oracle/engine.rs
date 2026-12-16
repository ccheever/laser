use exact_diag::{ids, Applicability, Diagnostic, Fix, Id};
use exact_engine_api::{CapabilityInfo, Cause, Kind, Ticket, Turn, Verdict, Work};
use exact_op::Outcome;
use exact_session::api::{
    Answer, Code, Commit, Handler, Input, Op, Range, Recorded, Refused, Revisions,
};
use serde_json::{json, Value};
use std::cell::RefCell;
type Done = Result<Outcome, Diagnostic>;
include!("private/engine.rs");
include!("private/settlement.rs");

struct Client {
    turns: RefCell<Option<Vec<Turn>>>,
    records: RefCell<Option<Vec<Recorded>>>,
    items: RefCell<Option<Vec<Work<CapabilityInfo>>>>,
    trace: RefCell<Vec<u8>>,
    fail: u8,
    from: u64,
}
impl Client {
    fn checkpoint(&self) -> String {
        "here".into()
    }
    fn call(&self, op: Op) -> Result<Answer, Refused> {
        let kind = match op {
            Op::Turns(start) => {
                assert_eq!(start, self.from);
                1
            }
            Op::Record(Range::Since(None)) => 2,
            Op::Outstanding => 3,
            _ => panic!("unexpected operation"),
        };
        self.trace.borrow_mut().push(kind);
        if kind == self.fail {
            return Err(Refused::new(Code::Busy, "busy"));
        }
        Ok(match kind {
            1 => Answer::Turns(self.turns.take().unwrap()),
            2 => Answer::Record(self.records.take().unwrap()),
            _ => Answer::Work(self.items.take().unwrap()),
        })
    }
}
fn turn(
    index: u64,
    delivery: Option<u64>,
    verdict: Verdict,
    release: &[u64],
    cancel: &[u64],
) -> Turn {
    Turn {
        index,
        cause: delivery.map_or_else(|| Cause::Open("/".into()), Cause::Deliver),
        reads: vec![],
        writes: vec![],
        verdict,
        released: release.to_vec(),
        cancelled: cancel.to_vec(),
        url: format!("/{index}"),
        arrival: None,
    }
}
fn case(
    turns: Vec<Turn>,
    delivery: Option<u64>,
    records: Vec<(u64, Commit)>,
    all: &[u64],
    fail: u8,
) {
    let from = turns.first().map_or(0, |t| t.index);
    let work: Vec<_> = all
        .iter()
        .enumerate()
        .map(|(i, &ticket)| Work {
            capability: CapabilityInfo {
                ticket,
                session: 0,
                generation: 1,
                owner: 2,
                kind: Kind::OneShot,
            },
            target: format!("item-{i}"),
            method: "GET".into(),
            url: "/read".into(),
            headers: vec![],
            body: vec![],
            forced: false,
            cacheable: false,
        })
        .collect();
    let rows: Vec<_> = turns
        .iter()
        .map(|t| {
            let id = match t.cause {
                Cause::Deliver(ticket) => Some(ticket),
                _ => None,
            };
            json!([
                t.index,
                t.verdict as usize,
                id,
                t.released,
                t.cancelled,
                t.url
            ])
        })
        .collect();
    let values: Vec<_> = work.iter().map(released).collect();
    let inputs = json!([from, delivery, rows, records, all, values, fail]);
    let log = records
        .into_iter()
        .map(|(turn, commit)| Recorded {
            turn,
            commit,
            checkpoint: "then".into(),
            input: Input::Back,
            arrival: None,
            handler: Handler::Router,
            writes: vec![],
            issued: vec![],
            cancelled: vec![],
            completed: None,
            url: "/".into(),
            revisions: Revisions::default(),
            mounted: vec![],
            unmounted: vec![],
        })
        .collect();
    let c = Client {
        turns: RefCell::new(Some(turns)),
        records: RefCell::new(Some(log)),
        items: RefCell::new(Some(work)),
        trace: RefCell::new(vec![]),
        from,
        fail,
    };
    let answer = match settle(&c, from, delivery) {
        Ok(d) => json!([d.result, d.text]),
        Err(d) => json!([d]),
    };
    println!("{}", json!([inputs, c.trace.into_inner(), answer]));
}
fn main() {
    use Verdict::*;
    case(vec![], None, vec![], &[1], 0);
    for failure in [0, 1, 3] {
        case(
            vec![
                turn(3, None, Accepted, &[7, 1, 7], &[3, 3]),
                turn(4, None, Accepted, &[0, 2], &[8]),
            ],
            None,
            vec![],
            &[2, 1, 9, 0, 1],
            failure,
        );
    }
    for refusal in [
        Commit::Accepted,
        Commit::Door {
            verdict: "bad".into(),
        },
        Commit::Refused {
            cause: "limit \n\"\0λ".into(),
        },
        Commit::ReplyRefused {
            cause: "wrong".into(),
        },
    ] {
        case(
            vec![
                turn(1, None, Accepted, &[], &[]),
                turn(7, None, AppRefused, &[], &[]),
                turn(8, None, OwnerGone, &[], &[]),
            ],
            None,
            vec![
                (7, Commit::Accepted),
                (3, Commit::Accepted),
                (7, refusal),
                (8, Commit::Accepted),
            ],
            &[],
            0,
        );
    }
    case(
        vec![turn(1, None, AppRefused, &[], &[])],
        None,
        vec![],
        &[],
        2,
    );
    for v in Verdict::ALL {
        case(
            vec![turn(u64::MAX, Some(0), *v, &[0], &[u64::MAX])],
            Some(0),
            vec![],
            &[0],
            0,
        );
    }
    for delivery in [None, Some(1), Some(2)] {
        for cause in [None, Some(1)] {
            case(
                vec![turn(9, cause, ReplyRefused, &[1], &[])],
                delivery,
                vec![(7, Commit::Accepted)],
                &[1, 2],
                0,
            );
        }
    }
}
