#![allow(dead_code)]
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
#[path = "redact.rs"]
mod redact;
use exact_op::{Arg, Request};
use redact::redact_text;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{cell::RefCell, env, fs, path::Path};
include!("note_types.rs");
#[derive(PartialEq)]
enum ConsentMode {
    Local,
    Never,
}
struct Consent {
    mode: ConsentMode,
    cohort_project_id: Option<String>,
}
struct Outcome(Value);
impl Outcome {
    fn new(result: Value, text: impl Into<String>) -> Self {
        Self(json!({"data":result,"text":text.into()}))
    }
}
fn malformed(s: impl Into<String>) -> Outcome {
    Outcome(json!({"error":s.into()}))
}
struct Meta {
    session_id: String,
}
thread_local! {
    static STATE:RefCell<(u32,Vec<Value>)>=RefCell::new((0,vec![]));
}
fn event(v: Value) -> u32 {
    STATE.with(|s| {
        let mut state = s.borrow_mut();
        state.1.push(v);
        state.0
    })
}
fn effective_consent(_: &Path) -> Consent {
    Consent {
        mode: if event(json!("consent")) == 1 {
            ConsentMode::Never
        } else {
            ConsentMode::Local
        },
        cohort_project_id: Some("label".into()),
    }
}
fn resolve_or_create_active_session(_: &Path, label: Option<String>) -> Result<Meta, String> {
    if event(json!(["session", label])) == 2 {
        Err("missing".into())
    } else {
        Ok(Meta {
            session_id: "sample".into(),
        })
    }
}
fn now_rfc3339() -> String {
    "now".into()
}
fn append_ack(_: &Path, sid: &str, ack: &ReceiptAck) -> Result<(), String> {
    if event(json!([sid, ack])) == 3 {
        Err("write".into())
    } else {
        Ok(())
    }
}
fn append_note(_: &Path, sid: &str, mut note: FeedbackNote) -> Result<FeedbackNote, String> {
    if event(json!([sid, note])) == 3 {
        Err("write".into())
    } else {
        note.id = "n-001".into();
        Ok(note)
    }
}
macro_rules! drive {
    () => {
        pub fn call(r: &Request) -> Outcome {
            match r.target.as_deref().unwrap() {
                "note" => act_note(&r.cwd, r),
                "need" => act_need(&r.cwd, r),
                "checkpoint" => act_checkpoint(&r.cwd, r),
                "ack" => act_ack(&r.cwd, r),
                _ => unreachable!(),
            }
        }
    };
}
mod old {
    use super::*;
    include!("original_notes.rs");
    drive!();
}
mod new {
    use super::*;
    use crate::bridge::library as k;
    include!("adapted_notes.rs");
    drive!();
}
fn request(input: &Value) -> Request {
    let mut args = std::collections::BTreeMap::new();
    for key in [
        "kind",
        "summary",
        "capability",
        "status",
        "area",
        "receipt",
        "reason",
        "expected",
        "observed",
        "workaround",
        "detail",
        "code",
        "seam",
        "for",
        "cost-min",
    ] {
        let v = &input[2][key];
        let arg = if let Some(s) = v.as_str() {
            Some(Arg::String(s.into()))
        } else {
            v.as_i64().map(Arg::Integer)
        };
        args.insert(key, arg);
    }
    Request {
        verb: "feedback",
        host: None,
        target: Some(input[0].as_str().unwrap().into()),
        args,
        flags: Default::default(),
        cwd: ".".into(),
        argv: vec![],
    }
}
fn pair(r: &Request, mode: u32, f: fn(&Request) -> Outcome) -> Value {
    STATE.with(|s| *s.borrow_mut() = (mode, vec![]));
    let out = f(r);
    STATE.with(|s| json!([out.0, std::mem::take(&mut s.borrow_mut().1)]))
}
fn main() {
    let data = fs::read_to_string("note-input.jsonl").unwrap();
    let rows: Vec<_> = data
        .lines()
        .map(|s| {
            let v: Value = serde_json::from_str(s).unwrap();
            (request(&v), v[1].as_u64().unwrap() as u32)
        })
        .collect();
    if let Some(variant) = env::args().nth(1) {
        let start = std::time::Instant::now();
        let mut n = 0;
        for _ in 0..100 {
            for (r, mode) in &rows {
                n += std::hint::black_box(pair(
                    r,
                    *mode,
                    if variant == "k" { new::call } else { old::call },
                ))[1]
                    .as_array()
                    .unwrap()
                    .len();
            }
        }
        println!("{} {n}", start.elapsed().as_nanos());
        return;
    }
    for (i, (r, mode)) in rows.iter().enumerate() {
        let a = pair(r, *mode, old::call);
        let b = pair(r, *mode, new::call);
        assert_eq!(a, b, "case {i}");
        println!("{a}");
    }
}
