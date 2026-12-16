use exact_session::api;
use exact_diag::{Applicability, Diagnostic, Fix, Id, ids};
use exact_engine_api::{CapabilityInfo, Kind, Reply, ScrollPosition, Ticket, Verdict, Work};
use exact_op::Outcome;
use exact_session::api::{Answer, Code, Op, Refused};
use exact_session_host::{Answered as Hosted, Record, Through};
use serde_json::{Value, json};
use std::cell::RefCell;
type Done = Result<Outcome, Diagnostic>;
include!("private/step.rs");
include!("private/settlement.rs");

#[derive(Clone)]
struct Client {
    trace: RefCell<Vec<u8>>,
    fail: u8,
    wrong: u8,
    main: Value,
    expected: Value,
    before: Vec<u64>,
    after: Vec<u64>,
}
fn capability(ticket: u64) -> CapabilityInfo {
    CapabilityInfo {
        ticket,
        session: 0,
        generation: 1,
        owner: 2,
        kind: Kind::OneShot,
    }
}
fn work(tickets: &[u64]) -> Vec<Work<CapabilityInfo>> {
    tickets
        .iter()
        .enumerate()
        .map(|(i, &t)| Work {
            capability: capability(t),
            target: format!("item-{i}"),
            method: "GET".into(),
            url: "/read".into(),
            headers: vec![],
            body: vec![],
            forced: false,
            cacheable: false,
        })
        .collect()
}
const HOST: &str = "panel λ";
impl Client {
    fn checkpoint(&self) -> String {
        "here".into()
    }
    fn call(&self, op: Op) -> Result<Answer, Refused> {
        let Op::Host { host, record } = op else {
            panic!("host expected")
        };
        assert_eq!(host, HOST);
        let id = match serde_json::from_value::<Record>(record.clone()).unwrap() {
            Record::Requests if self.trace.borrow().is_empty() => 1,
            Record::Requests => 3,
            Record::Cancelled => 4,
            Record::Url => 5,
            _ => {
                assert_eq!(record, self.expected);
                2
            }
        };
        self.trace.borrow_mut().push(id);
        if id == self.fail {
            return Err(Refused::new(Code::NoHost, "no panel"));
        }
        let answer = if id == self.wrong {
            Hosted::Texts(vec!["oops".into()])
        } else {
            match id {
                1 => Hosted::Requests(work(&self.before)),
                2 => serde_json::from_value(self.main.clone()).unwrap(),
                3 => Hosted::Requests(work(&self.after)),
                4 => Hosted::Cancelled(vec![1, 3, 3]),
                _ => Hosted::Url("/door".into()),
            }
        };
        Ok(Answer::Host(
            serde_json::to_value(exact_session_host::Answer {
                at: Default::default(),
                result: Ok(answer),
            })
            .unwrap(),
        ))
    }
}

fn case(response: Hosted, ticket: Option<u64>, fail: u8, wrong: u8) {
    let record = ticket.map_or(Record::Back, |t| Record::Reply {
        capability: capability(t),
        reply: Reply::Called(Ok(vec![3])),
    });
    let before = vec![7, 1, 1];
    let after = vec![1, 5, 7, u64::MAX, 0, 5];
    let values: Vec<_> = work(&after).iter().map(released).collect();
    let route = |r: &Through| match r {
        Through::Engine(s) => json!(s),
        Through::Platform => Value::Null,
    };
    let shape = match &response {
        Hosted::Scrolled { position, through } => json!([1, 0, position, route(through)]),
        Hosted::Clocked { now_ms } => json!([2, 0, now_ms, null]),
        Hosted::Input { verdict, through } => json!([3, *verdict as u32, null, route(through)]),
        Hosted::Replied(v) => json!([4, *v as u32, null, null]),
        Hosted::ReplyCommitRefused { cause } => json!([5, 0, cause, null]),
        Hosted::ReplyRefused { cause } => json!([6, 0, cause, null]),
        _ => json!([0, 0, null, null]),
    };
    let inputs = json!([shape, ticket, before, after, values, fail, wrong]);
    let c = Client {
        trace: RefCell::new(vec![]),
        fail,
        wrong,
        main: serde_json::to_value(response).unwrap(),
        expected: serde_json::to_value(&record).unwrap(),
        before,
        after,
    };
    let answer = match step(&c, HOST, record) {
        Ok(out) => json!([out.result, out.text]),
        Err(d) => json!([d]),
    };
    println!("{}", json!([inputs, c.trace.into_inner(), answer]));
}
fn main() {
    for v in Verdict::ALL {
        case(
            Hosted::Input {
                verdict: *v,
                through: Through::Platform,
            },
            None,
            0,
            0,
        );
        case(Hosted::Replied(*v), Some(0), 0, 0);
    }
    case(Hosted::Replied(Verdict::OwnerGone), None, 0, 0);
    case(Hosted::Replied(Verdict::OwnerGone), Some(u64::MAX), 0, 0);
    for why in ["", "a\n\"λ\0"] {
        case(
            Hosted::Input {
                verdict: Verdict::Accepted,
                through: Through::Engine(why.into()),
            },
            None,
            0,
            0,
        );
        case(Hosted::ReplyCommitRefused { cause: why.into() }, None, 0, 0);
        case(Hosted::ReplyRefused { cause: why.into() }, None, 0, 0);
    }
    for through in [Through::Platform, Through::Engine("app λ".into())] {
        case(
            Hosted::Scrolled {
                position: ScrollPosition {
                    offset: 1.75,
                    maximum: 8.0,
                },
                through,
            },
            None,
            0,
            0,
        );
    }
    case(Hosted::Clocked { now_ms: -0.0 }, None, 0, 0);
    case(Hosted::Clocked { now_ms: 120.5 }, None, 0, 0);
    for fail in 0..=5 {
        case(Hosted::Opened(Ok("/".into())), None, fail, 0);
    }
    for wrong in [1, 3, 4, 5] {
        case(Hosted::Clocked { now_ms: 1.0 }, None, 0, wrong);
    }
    case(Hosted::Replied(Verdict::Accepted), None, 5, 4);
}
