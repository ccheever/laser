#![allow(dead_code)]
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    cell::RefCell,
    env,
    path::{Path, PathBuf},
};
struct Request {
    cwd: PathBuf,
    target: Option<String>,
    flag: bool,
}
impl Request {
    fn flag(&self, k: &str) -> bool {
        assert_eq!(k, "include-surface");
        assert_eq!(self.target.as_deref(), Some("always"));
        self.flag
    }
}
type Outcome = Value;
#[derive(PartialEq)]
enum ConsentMode {
    Ask,
    Local,
    Never,
    Always,
}
struct Consent {
    mode: ConsentMode,
    cohort_project_id: Option<String>,
}
struct Meta {
    session_id: String,
}
struct Finding {
    id: String,
}
struct Receipt {
    elapsed_ms: u64,
}
struct Envelope {
    findings: Vec<Finding>,
    exit_code: i32,
    receipt: Receipt,
}
#[derive(Serialize)]
struct CliTelemetryLine {
    id: String,
    ts: String,
    epoch: u64,
    source: String,
    component: String,
    verb: String,
    target: Option<String>,
    exit: i32,
    ms: u64,
    error_codes: Vec<String>,
}
fn now_rfc3339() -> String {
    "time".into()
}
fn now_epoch_secs() -> u64 {
    66
}
thread_local! {
    static TRACE:RefCell<(u32,Vec<Value>)>=RefCell::new((0,vec![]));
}
fn event(e: Value) -> u32 {
    TRACE.with(|t| {
        let mut t = t.borrow_mut();
        t.1.push(e);
        t.0
    })
}
fn effective_consent(_: &Path) -> Consent {
    let case = event(json!("consent"));
    Consent {
        mode: if case & 1 != 0 {
            ConsentMode::Never
        } else {
            ConsentMode::Local
        },
        cohort_project_id: Some("cohort".into()),
    }
}
fn is_globally_disabled() -> bool {
    event(json!("disabled")) & 2 != 0
}
fn resolve_or_create_active_session(_: &Path, c: Option<String>) -> Result<Meta, ()> {
    if event(json!(["resolve", c])) & 16 != 0 {
        Err(())
    } else {
        Ok(Meta {
            session_id: "session".into(),
        })
    }
}
fn append_cli_telemetry(_: &Path, id: &str, line: CliTelemetryLine) -> Result<(), ()> {
    if event(json!(["append", id, line])) & 32 != 0 {
        Err(())
    } else {
        Ok(())
    }
}
fn malformed(s: String) -> Outcome {
    json!(s)
}
fn act_status(_: &Path) -> Outcome {
    json!(1)
}
fn act_audit(_: &Path) -> Outcome {
    json!(7)
}
fn act_source_disclosure(yes: bool) -> Outcome {
    json!(if yes { 16 } else { 17 })
}
fn act_reset_id() -> Outcome {
    json!(19)
}
fn act_clear(_: &Path) -> Outcome {
    json!(20)
}
fn act_set_mode(_: &Path, mode: ConsentMode, surface: bool) -> Outcome {
    json!(if surface { 21 } else { 12 + mode as u32 })
}
macro_rules! stub {
    ($name:ident,$id:expr) => {
        fn $name(_: &Path, _: &Request) -> Outcome {
            json!($id)
        }
    };
}
stub!(act_begin, 2);
stub!(act_note, 3);
stub!(act_need, 4);
stub!(act_checkpoint, 5);
stub!(act_ack, 6);
stub!(act_preview, 8);
stub!(act_stage, 9);
stub!(act_send, 10);
stub!(act_delete, 11);
stub!(act_cohort, 18);
mod original {
    use super::*;
    include!("action.rs");
}
mod adapted {
    use super::*;
    include!("ad_action.rs");
}
fn main() {
    let mut targets:Vec<Option<String>>="status begin note need checkpoint ack audit preview stage send delete ask local never always allow-source-disclosure disallow-source-disclosure cohort reset-id clear other STATUS 😃".split_whitespace().map(|s|Some(s.to_owned())).collect();
    targets.push(None);
    targets.push(Some(String::new()));
    let requests: Vec<_> = [false, true]
        .into_iter()
        .flat_map(|flag| {
            targets.iter().map(move |target| Request {
                cwd: PathBuf::new(),
                target: target.clone(),
                flag,
            })
        })
        .collect();
    if let Some(variant) = env::args().nth(1) {
        let mut check = 0;
        let start = std::time::Instant::now();
        for _ in 0..1000 {
            for req in &requests {
                let result = std::hint::black_box(if variant == "k" {
                    adapted::run(req)
                } else {
                    original::run(req)
                });
                check += result.as_u64().unwrap_or(0);
            }
        }
        println!("{} {check}", start.elapsed().as_nanos());
        return;
    }
    for req in requests {
        let a = original::run(&req);
        assert_eq!(a, adapted::run(&req));
        println!("{}", json!(["action", req.target, req.flag, a]));
    }
    std::fs::create_dir_all("work/.exact3").unwrap();
    for case in 0..64 {
        let path = if case & 4 != 0 {
            Path::new("work")
        } else {
            Path::new("absent")
        };
        if case & 8 != 0 {
            env::set_var("EXACT3_FEEDBACK_SESSION", "test")
        } else {
            env::remove_var("EXACT3_FEEDBACK_SESSION")
        }
        for verb in [
            "feedback", "help", "version", "ops", "explain", "check", "ops2", "HELP",
        ] {
            for exit in [0, 1] {
                for ids in [
                    vec![],
                    vec!["a.b", "A_b", "x", "a.b", "a.b"],
                    vec!["", "z.0", "é"],
                    vec!["cli.command", "CLI.COMMAND"],
                ] {
                    let input = Envelope {
                        findings: ids
                            .iter()
                            .map(|id| Finding { id: id.to_string() })
                            .collect(),
                        exit_code: exit,
                        receipt: Receipt { elapsed_ms: 21 },
                    };
                    let trace = |f: fn(&Path, &str, Option<&str>, &Envelope)| {
                        TRACE.with(|t| *t.borrow_mut() = (case, vec![]));
                        f(path, verb, Some("web"), &input);
                        TRACE.with(|t| std::mem::take(&mut t.borrow_mut().1))
                    };
                    let a = trace(original::record_cli_exit);
                    assert_eq!(a, trace(adapted::record_cli_exit));
                    if (case == 4 && verb != "check" && ids.is_empty() && exit == 0)
                        || (verb == "check"
                            && ((ids.is_empty()
                                && exit == 1
                                && [0, 1, 2, 4, 8, 20, 36].contains(&case))
                                || case == 4 && exit == 0))
                    {
                        println!("{}", json!(["exit", case, verb, exit, ids, a]));
                    }
                }
            }
        }
    }
}
