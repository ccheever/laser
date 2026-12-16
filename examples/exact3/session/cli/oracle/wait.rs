use exact_diag::{Applicability, Diagnostic, Fix, Id, ids};
use exact_op::{Arg, Outcome, Request};
use exact_session::api::{self, Answer, Code, Op, OpenVerdict, Refused, Until};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::path::Path;
#[path = "../src/condition.rs"]
mod condition;
#[path = "../src/observed.rs"]
mod observed;
type Done = Result<Outcome, Diagnostic>;
include!("private/wait.rs");

thread_local! {static TRACE:RefCell<Vec<Value>>=const{RefCell::new(Vec::new())};}
struct Client;
impl Client {
    fn checkpoint(&self) -> String {
        "here\tλ".into()
    }
    fn call(&self, op: Op) -> Result<Answer, Refused> {
        let (kind, target, values, within_ms, host) = match op {
            Op::WaitHandle { handle, within_ms } => {
                (1, json!(handle), Value::Null, within_ms, None)
            }
            Op::Wait {
                until,
                within_ms,
                host,
            } => {
                let (kind, target, values) = match until {
                    Until::State { expression, .. } => (2, json!(expression), Value::Null),
                    Until::Presented(None) => (3, Value::Null, Value::Null),
                    Until::Presented(Some(revision)) => (4, Value::Null, json!(revision)),
                    Until::Shows { test_id, text } => (5, json!(test_id), json!(text)),
                    Until::Settled(ticket) => (6, Value::Null, json!(ticket)),
                };
                (kind, target, values, within_ms, host)
            }
            _ => panic!("invalid wait"),
        };
        TRACE.with(|t| {
            t.borrow_mut()
                .push(json!([kind, target, values, within_ms, host]))
        });
        if within_ms == 13 {
            return Err(Refused::new(Code::NoHost, "no panel"));
        }
        Ok(if kind == 1 {
            Answer::OpenDone(OpenVerdict {
                result: json!({"done":1}),
                text: "saved".into(),
                findings: vec![],
            })
        } else {
            Answer::Held(if within_ms == 42 {
                String::new()
            } else {
                "ready\t\nλ\"\0".into()
            })
        })
    }
}
fn run(r: &Request, act: impl FnOnce(&Request, &Client) -> Done) -> Outcome {
    acted(Ok(Client), |c| act(r, c))
}
fn case(mask: u32, target: &str, state: &str, within: i64) {
    let named = |bit: u32| mask & bit != 0;
    let r = Request {
        verb: "wait",
        host: named(32).then_some("web"),
        target: named(1).then(|| target.to_string()),
        flags: [("presented", named(16))].into(),
        args: [
            ("within", Some(Arg::Integer(within))),
            ("shows", named(2).then(|| Arg::String("visible".into()))),
            ("settled", named(4).then_some(Arg::Integer(i64::MAX))),
            ("state", named(8).then(|| Arg::String(state.into()))),
        ]
        .into(),
        argv: vec![],
        cwd: Path::new(env!("CARGO_MANIFEST_DIR")).join("../apps/notes"),
    };
    let inputs = json!([mask, target, state, within]);
    let out = wait(&r);
    let trace = TRACE.with(|t| t.take());
    println!(
        "{}",
        json!([inputs, trace, out.result, out.text, out.findings])
    );
}
fn main() {
    for mask in 0..64 {
        case(mask, "999999", "draft == Draft.Clean", 0);
    }
    for s in [
        "invalid",
        "-1",
        "0",
        "00",
        "+1",
        "-0",
        " 0",
        "1 ",
        "1_1",
        "",
        "18446744073709551615",
        "18446744073709551616",
    ] {
        case(17, s, "", 0);
    }
    for mask in [1, 3, 4, 8, 16, 17, 35, 36, 40, 48, 49] {
        case(mask, "1", "(1 + 2) == 3", 13);
        case(mask, "1", "(1 + 2) == 3", 42);
    }
    for expression in ["draft", "1", "unknownState", "(1 + 2) == 3"] {
        case(8, "", expression, 0);
    }
}
