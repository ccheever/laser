use exact_diag::{ids, Applicability, Diagnostic, Fix, Id};
use exact_engine_api::{Answered, Question, Verdict};
use exact_op::{Outcome, Request};
use exact_session::api::{Answer, Code, Op, Refused};
use serde_json::json;
use std::path::PathBuf;
include!("private/refusal.rs");

struct Client(Code, String);
impl Client {
    fn call(&self, _: Op) -> Result<Answer, Refused> {
        Err(Refused::new(self.0, &self.1))
    }
}
fn sync(_: &Client, _: Question) -> Result<Answered, Diagnostic> {
    Ok(Answered::Node(None))
}

fn main() {
    let capture =
        |kind: usize, ticket: u64, detail: &str, host: Option<&str>, diagnostic: Diagnostic| {
            println!("{}", json!([[kind, ticket, detail, host], diagnostic]));
        };
    for (i, code) in [
        Code::Closed,
        Code::OutOfOrder,
        Code::Malformed,
        Code::UnknownCheckpoint,
        Code::NotReproduced,
        Code::Missed,
        Code::NoHost,
        Code::Busy,
        Code::EditRefused,
    ]
    .into_iter()
    .enumerate()
    {
        for (detail, host) in [("", None), ("why\nx\0", Some("")), ("☃", Some("web"))] {
            let client = Client(code, detail.to_owned());
            let d = asked(&client, host, Op::Url, |_| Ok(())).unwrap_err();
            capture(i, 0, detail, host, d);
        }
    }
    for (i, v) in Verdict::ALL.iter().enumerate() {
        let detail = ["the question", "the input", "the answer", "turn 1 (跳)"][i % 4];
        capture(9, i as u64, detail, None, engine_refused(detail, *v));
    }
    for ticket in [0, 1, u64::MAX] {
        for host in [None, Some(""), Some("ios"), Some("target\n\0δ")] {
            capture(10, ticket, "", host, reply_owner_refused(ticket, host));
        }
    }
    for detail in [
        "",
        "give a finite pixel count with just one flag",
        "x\n\0💡",
    ] {
        capture(
            11,
            0,
            detail,
            None,
            conflicting(detail).findings.pop().unwrap(),
        );
        capture(
            12,
            0,
            detail,
            None,
            find(&Client(Code::Closed, String::new()), detail).unwrap_err(),
        );
    }
    let missing = Request {
        verb: "show",
        host: None,
        target: None,
        flags: Default::default(),
        args: Default::default(),
        argv: vec![],
        cwd: "app-does-not-exist".into(),
    };
    capture(13, 0, "", None, app(&missing).unwrap_err());
}
