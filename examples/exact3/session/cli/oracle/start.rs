use exact_diag::{Applicability, Diagnostic, Fix, Id, ids};
use exact_engine_api::{CapabilityInfo, Cause, Ticket, Turn, Verdict, Work};
use exact_location::Reason;
use exact_op::{Arg, Outcome, Request};
use exact_session::api::{self, Answer, Code, Op, OpenVerdict, Range, Refused, WorkHandle};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
type Done = Result<Outcome, Diagnostic>;
include!("private/engine.rs");
include!("private/settlement.rs");
include!("private/start.rs");

thread_local! {
    static TRACE:RefCell<Vec<Value>>=const{RefCell::new(Vec::new())};
    static MODE:Cell<u8>=const{Cell::new(0)};
}
fn start(_: &Path) -> Result<Client, Diagnostic> {
    TRACE.with(|t| t.borrow_mut().push(json!([0])));
    Ok(Client)
}
fn info(handle: &str, stage: &str) -> WorkHandle {
    WorkHandle {
        handle: handle.into(),
        kind: "work".into(),
        host: "web".into(),
        url: "/a".into(),
        started_at_ms: 11,
        state: "running".into(),
        stage: stage.into(),
        stage_elapsed_ms: 5,
        verdict: None,
    }
}
fn choices(mode: u8) -> Vec<WorkHandle> {
    let mut list = vec![info("a", "short"), info("abc.1", "suffix")];
    if mode != 6 {
        list.push(info("abc", "first"));
        list.push(info("abc", "second"));
    }
    list
}
struct Client;
impl Client {
    fn checkpoint(&self) -> String {
        "here".into()
    }
    fn call(&self, op: Op) -> Result<Answer, Refused> {
        let mode = MODE.with(|m| m.get());
        let trace = |v: Value| TRACE.with(|t| t.borrow_mut().push(v));
        match op {
            Op::StartVerify {
                depth,
                states,
                merge,
            } => {
                trace(json!([9, depth, states, merge]));
                if mode == 1 {
                    return Err(Refused::new(Code::Busy, "busy"));
                }
                Ok(Answer::Handle(info("abc", "initial")))
            }
            Op::Turns(start) => {
                trace(json!([1, start]));
                if mode == 1 {
                    return Err(Refused::new(Code::Busy, "busy"));
                }
                let turns = if start == 0 {
                    (0..2)
                        .map(|index| Turn {
                            index,
                            cause: Cause::Open("/".into()),
                            reads: vec![],
                            writes: vec![],
                            verdict: Verdict::Accepted,
                            released: vec![],
                            cancelled: vec![],
                            url: "/".into(),
                            arrival: None,
                        })
                        .collect()
                } else {
                    vec![]
                };
                Ok(Answer::Turns(turns))
            }
            Op::Outstanding => {
                trace(json!([13]));
                Ok(Answer::Work(vec![]))
            }
            Op::Open(url) => {
                trace(json!([3, url]));
                if mode == 2 {
                    return Err(Refused::new(Code::Busy, "busy"));
                }
                Ok(Answer::Opened(if mode == 3 {
                    Err(api::Unrouted {
                        reason: Reason::UnknownRoute,
                        detail: "not found".into(),
                        fix: "change it".into(),
                    })
                } else {
                    Ok("/a".into())
                }))
            }
            Op::StartOpen { host, url } => {
                trace(json!([2, host, url]));
                if mode == 2 {
                    return Err(Refused::new(Code::NoHost, "no panel"));
                }
                Ok(Answer::Handle(info("abc", "initial")))
            }
            Op::WaitHandle { handle, within_ms } => {
                trace(json!([4, handle, within_ms]));
                if mode == 3 {
                    return Err(Refused::new(Code::Busy, "busy"));
                }
                if mode >= 4 {
                    return Err(Refused::new(Code::Missed, "missed"));
                }
                Ok(Answer::OpenDone(OpenVerdict {
                    result: json!({"done":1}),
                    text: "complete".into(),
                    findings: vec![],
                }))
            }
            Op::Handles => {
                trace(json!([10]));
                if mode == 5 {
                    return Err(Refused::new(Code::Busy, "busy"));
                }
                Ok(Answer::Handles(choices(mode)))
            }
            _ => panic!("invalid request"),
        }
    }
}
fn case(verification: bool, host: bool, handle: bool, mode: u8) {
    let r = Request {
        verb: if verification { "verify" } else { "open" },
        host: host.then_some("web"),
        target: Some("/a".into()),
        flags: [("handle", handle)].into(),
        args: [
            ("depth", Some(Arg::Integer(3))),
            ("states", Some(Arg::Integer(41))),
            ("merge", Some(Arg::String("name".into()))),
        ]
        .into(),
        argv: vec![],
        cwd: Path::new(env!("CARGO_MANIFEST_DIR")).join("../apps/notes"),
    };
    MODE.with(|m| m.set(mode));
    let handles = choices(mode);
    let inputs = json!([verification, host, handle, mode, handles]);
    let out = if verification { verify(&r) } else { open(&r) };
    let trace = TRACE.with(|t| t.take());
    println!(
        "{}",
        json!([inputs, trace, out.result, out.text, out.findings])
    );
}
fn main() {
    for verify in [false, true] {
        for host in [false, true] {
            for handle in [false, true] {
                for mode in 0..=6 {
                    case(verify, host, handle, mode);
                }
            }
        }
    }
}
