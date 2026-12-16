use exact_diag::{Applicability, Diagnostic, Fix, Id, ids};
use exact_engine_api::{CapabilityInfo, Kind, Verdict, Work};
use exact_location::Reason;
use exact_op::Outcome;
use exact_session::api::{self, Answer, Code, Refused};
use exact_session_host::{Answered as Hosted, Record};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
include!("private/open.rs");
include!("private/settlement.rs");
const HOST: &str = "ios";
fn work(ids: &[u64]) -> Vec<Work<CapabilityInfo>> {
    ids.iter()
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
            url: "/open".into(),
            headers: vec![],
            body: vec![],
            forced: false,
            cacheable: false,
        })
        .collect()
}
pub mod hosts {
    use super::*;
    #[derive(Clone)]
    pub struct Running {
        pub trace: RefCell<Vec<u8>>,
        pub reason: Option<Reason>,
        pub dir: PathBuf,
        pub fail: u8,
        pub wrong: u8,
    }
    impl Running {
        pub fn checkpoint(&self, host: &str) -> String {
            assert_eq!(host, HOST);
            self.trace.borrow_mut().push(7);
            "here".into()
        }
        pub fn record(&mut self, host: &str, record: Value) -> Result<Answer, Refused> {
            assert_eq!(host, HOST);
            let phase = match serde_json::from_value::<Record>(record).unwrap() {
                Record::Requests if self.trace.borrow().is_empty() => 1,
                Record::Open(url) => {
                    assert_eq!(url, "/start");
                    assert_eq!(
                        exact_session_host::stage::read(&self.dir).unwrap().name,
                        "first scene"
                    );
                    3
                }
                Record::Requests => 4,
                Record::Cancelled => 5,
                Record::Url => 6,
                _ => panic!("invalid open request"),
            };
            self.trace.borrow_mut().push(phase);
            if phase == self.fail {
                return Err(Refused::new(Code::NoHost, "no panel"));
            }
            if self.fail == 10 {
                return Ok(Answer::Work(vec![]));
            }
            if self.fail == 11 {
                return Ok(Answer::Host(json!({})));
            }
            let answer = if self.wrong == phase {
                Hosted::Texts(vec![])
            } else {
                match phase {
                    1 => Hosted::Requests(work(&[4, 0])),
                    3 => Hosted::Opened(if let Some(reason) = self.reason {
                        Err(api::Unrouted {
                            reason,
                            detail: "not there λ\"\n".into(),
                            fix: "change\0url".into(),
                        })
                    } else {
                        Ok("/start".into())
                    }),
                    4 => Hosted::Requests(work(&[4, 12, 9, 12, 0])),
                    5 => Hosted::Cancelled(vec![1, 3]),
                    _ => Hosted::Url("/door".into()),
                }
            };
            let result = if self.fail == 12 {
                Err(Box::new(not_running()))
            } else {
                Ok(answer)
            };
            Ok(Answer::Host(
                serde_json::to_value(exact_session_host::Answer {
                    at: Default::default(),
                    result,
                })
                .unwrap(),
            ))
        }
    }
}
fn case(fail: u8, wrong: u8, reason: Option<Reason>) {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("directory").join("line");
    if fail == 2 {
        std::fs::write(dir.parent().unwrap(), "blocked").unwrap();
    }
    let mut h = hosts::Running {
        trace: RefCell::new(vec![]),
        reason,
        fail,
        wrong,
        dir: dir.clone(),
    };
    let out = open_host(&mut h, HOST, "/start".into(), &dir);
    let stage = exact_session_host::stage::read(&dir).ok().map(|s| s.name);
    let values: Vec<_> = work(&[4, 12, 9, 12, 0]).iter().map(released).collect();
    let route = reason.map(|reason| api::Unrouted {
        reason,
        detail: "not there λ\"\n".into(),
        fix: "change\0url".into(),
    });
    let inputs = json!([fail, wrong, route, [4, 0], [4, 12, 9, 12, 0], values]);
    println!("{}", json!([inputs, h.trace.into_inner(), stage, out]));
}
fn main() {
    use Reason::*;
    for reason in [
        Table,
        Syntax,
        Escape,
        Utf8,
        UnknownRoute,
        UnknownParameter,
        Duplicate,
        Missing,
        Type,
        Placement,
        Limit,
    ] {
        case(0, 0, Some(reason));
    }
    for fail in [0, 1, 2, 3, 4, 5, 6, 10, 11, 12] {
        case(fail, 0, None);
    }
    for wrong in [1, 3, 4, 5, 6] {
        case(0, wrong, None);
    }
    case(6, 5, None);
}
