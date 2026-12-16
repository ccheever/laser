use exact_diag::{Applicability, Diagnostic, Fix, Id, ids};
use exact_engine_api::{
    CapabilityInfo, Cause, Event, ScrollMotion, ScrollPosition, Ticket, Turn, Verdict, Work,
};
use exact_op::{Arg, Outcome, Request};
use exact_session::{
    api::{Answer, Code, Op, Range, Refused},
    cli,
};
use serde_json::{Value, json};
use std::cell::RefCell;
type Done = Result<Outcome, Diagnostic>;
include!("private/engine.rs");
include!("private/settlement.rs");
include!("private/input.rs");
include!("private/motion.rs");
fn conflicting(s: &str) -> Result<ScrollMotion, String> {
    Err(s.into())
}
fn motion(to: Option<&str>, by: Option<&str>) {
    let arg = |s: Option<&str>| s.map(|s| Arg::String(s.into()));
    let request = Request {
        verb: "scroll",
        host: None,
        target: Some("products".into()),
        flags: Default::default(),
        args: [("to", arg(to)), ("by", arg(by))].into(),
        argv: vec![],
        cwd: "app-does-not-exist".into(),
    };
    let actual = cli::scroll(&request);
    let [finding] = &actual.findings[..] else {
        panic!("unexpected scroll result")
    };
    let parsed = parse(&request);
    if let Err(why) = &parsed {
        assert_eq!(finding.id, ids::SESSION_CONFLICTING_ARGUMENTS.name);
        assert_eq!(finding.message, *why);
    } else {
        assert_eq!(finding.id, ids::SESSION_NO_APP.name);
    }
    let choice = match parsed {
        Ok(ScrollMotion::Start) => json!([0, 0]),
        Ok(ScrollMotion::End) => json!([1, 0]),
        Ok(ScrollMotion::By(v)) => json!([2, v.to_bits()]),
        Ok(ScrollMotion::Offset(v)) => json!([3, v.to_bits()]),
        Err(why) if why == "give a finite pixel count with `--by`" => json!([-3, 0]),
        Err(why) => {
            assert_eq!(why, "give `--to start|end|<px>` or `--by <px>`");
            json!([-2, 0])
        }
    };
    println!("{}", json!(["motion", [to, by], choice]));
}
#[derive(Clone)]
struct Client {
    trace: RefCell<Vec<u8>>,
    before: usize,
    after: usize,
    reply: Verdict,
    fail: u8,
}
impl Client {
    fn checkpoint(&self) -> String {
        "here".into()
    }
    fn call(&self, op: Op) -> Result<Answer, Refused> {
        let id = self.trace.borrow().len() as u8 + 1;
        self.trace.borrow_mut().push(id);
        let result = match (id, op) {
            (1 | 3, Op::Turns(0)) => {
                let count = if id == 1 { self.before } else { self.after };
                Answer::Turns(
                    (0..count)
                        .map(|i| Turn {
                            index: i as u64,
                            cause: Cause::Event(Event::Back),
                            reads: vec![],
                            writes: vec![],
                            verdict: Verdict::Accepted,
                            released: vec![],
                            cancelled: vec![],
                            url: "/".into(),
                            arrival: None,
                        })
                        .collect(),
                )
            }
            (2, Op::Input(Event::Back)) => Answer::Verdict(self.reply),
            (4, Op::Turns(i)) => {
                assert_eq!(i, self.before as u64);
                Answer::Turns(vec![])
            }
            (5, Op::Outstanding) => Answer::Work(vec![]),
            _ => panic!("invalid request at {id}"),
        };
        if id == self.fail {
            Err(Refused::new(Code::Busy, "busy"))
        } else {
            Ok(result)
        }
    }
}
fn post(before: usize, after: usize, reply: Verdict, fail: u8) {
    let c = Client {
        trace: RefCell::new(vec![]),
        before,
        after,
        reply,
        fail,
    };
    let answer = match input(&c, Event::Back) {
        Ok(d) => json!([d.result, d.text]),
        Err(d) => json!([d]),
    };
    println!(
        "{}",
        json!([
            "input",
            [before, after, reply as u32, fail],
            c.trace.into_inner(),
            answer
        ])
    );
}
fn main() {
    for (name, px) in include!("private/motions.rs") {
        motion((name == "to").then_some(px), (name == "by").then_some(px));
    }
    motion(None, None);
    motion(Some("start"), Some("0"));
    for px in [
        "start",
        "end",
        "0",
        "-0",
        "-3.5",
        "+1",
        "-.5",
        "1.",
        "1e309",
        "-1e-500",
        "1.7976931348623157e308",
        "5e-324",
        "",
        " ",
        "1_2",
        "1.2.3",
        "NAN",
        "+inf",
        "-Infinity",
        "0x1",
        "λ",
        " 1",
        "1 ",
        "1\0",
        "9007199254740993",
    ] {
        motion(Some(px), None);
        motion(None, Some(px));
    }
    for (offset, maximum) in [
        (0., 1.),
        (-0., 0.),
        (1.25, 4.75),
        (f64::MAX, f64::MAX),
        (f64::from_bits(1), 1e-22),
        (-1e32, 1e100),
    ] {
        let position = ScrollPosition { offset, maximum };
        println!(
            "{}",
            json!([
                "report",
                [offset.to_bits(), maximum.to_bits()],
                display(position)
            ])
        );
    }
    for v in Verdict::ALL {
        post(1, 1, *v, 0);
        post(0, 1, *v, 0);
    }
    post(3, 1, Verdict::OwnerGone, 0);
    for failure in 1..=5 {
        post(2, 4, Verdict::Accepted, failure);
    }
}
