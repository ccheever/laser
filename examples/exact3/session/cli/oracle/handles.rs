use exact_diag::{Applicability, Diagnostic, Fix, Id, ids};
use exact_op::{Outcome, Request};
use exact_session::api::{self, Answer, Code, Op, OpenVerdict, Refused, WorkHandle};
use serde_json::{Value, json};
type Done = Result<Outcome, Diagnostic>;
include!("private/handles.rs");
const POS: &str = "then\tλ\"";
struct Client {
    items: Vec<WorkHandle>,
    done: Option<OpenVerdict>,
}
impl Client {
    fn checkpoint(&self) -> String {
        POS.into()
    }
    fn call(&self, op: Op) -> Result<Answer, Refused> {
        Ok(match op {
            Op::Handles => Answer::Handles(self.items.clone()),
            Op::WaitHandle { handle, within_ms } => {
                assert_eq!(handle, "open.1");
                assert_eq!(within_ms, 42);
                Answer::OpenDone(self.done.clone().unwrap())
            }
            _ => panic!("invalid handle operation"),
        })
    }
}
thread_local! {static ITEMS:std::cell::RefCell<Vec<WorkHandle>>=const{std::cell::RefCell::new(Vec::new())};}
fn run(request: &Request, act: impl FnOnce(&Request, &Client) -> Done) -> Outcome {
    let c = Client {
        items: ITEMS.with(|items| items.take()),
        done: None,
    };
    acted(Ok(c), |client| act(request, client))
}
fn rows(items: &[WorkHandle], list: bool) {
    let out = if list {
        ITEMS.with(|i| i.replace(items.to_vec()));
        handles(&Request {
            verb: "handles",
            host: None,
            target: None,
            flags: Default::default(),
            args: Default::default(),
            argv: vec![],
            cwd: ".".into(),
        })
    } else {
        handle_outcome(items[0].clone(), POS.into())
    };
    println!(
        "{}",
        json!(["handle", [list, POS, items], out.result, out.text])
    );
}
fn main() {
    let mut items = vec![];
    rows(&items, true);
    for (i, s) in ["running", "passed", "refused", "a\0界\n\""]
        .iter()
        .enumerate()
    {
        items.push(WorkHandle {
            handle: format!("open.{i}"),
            kind: "open".into(),
            host: "web λ".into(),
            url: "/item\"".into(),
            started_at_ms: i as u64,
            state: s.to_string(),
            stage: format!("first scene\n{s}"),
            stage_elapsed_ms: [0, 1, 190, u64::MAX][i],
            verdict: (i > 0).then(|| OpenVerdict {
                result: json!({"a":i}),
                text: "out".into(),
                findings: vec![],
            }),
        });
        rows(&items, true);
        rows(&items[i..], false);
    }
    for attached in [true, false] {
        let c = Client {
            items: vec![],
            done: None,
        };
        let out = acted(if attached { Ok(c) } else { Err(not_running()) }, |_| {
            Err(internal("bad"))
        });
        println!(
            "{}",
            json!(["checkpoint", [attached, true, true, POS], out.result, null])
        );
    }
    for result in [
        Value::Null,
        json!(false),
        json!({}),
        json!({"existing":"value"}),
    ] {
        for finding in [true, false] {
            let findings = if finding {
                vec![internal("bad")]
            } else {
                vec![]
            };
            let done = OpenVerdict {
                result: result.clone(),
                text: "wait".into(),
                findings: findings.clone(),
            };
            let c = Client {
                items: vec![],
                done: Some(done),
            };
            let out = wait_handle(&c, "open.1".into(), 42).unwrap();
            assert_eq!(out.findings, findings);
            assert_eq!(out.text, "wait");
            println!(
                "{}",
                json!([
                    "checkpoint",
                    [true, finding, result.is_null(), POS],
                    out.result,
                    result
                ])
            );
        }
    }
}
