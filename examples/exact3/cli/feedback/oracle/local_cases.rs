#![allow(dead_code)]
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
pub mod identity;
mod ops {
    pub mod feedback {
        pub use crate::identity;
    }
}
mod session;
use exact_diag::{ids, Applicability, Diagnostic, Fix};
use exact_op::{Arg, Outcome, Request};
use identity::{ConsentMode, ProjectConsent};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use session::{is_safe_session_id, AuditEvaluation, AuditSummary, BlockingReceipt, SessionMeta};
use std::{
    cell::RefCell,
    env, fs,
    path::{Path, PathBuf},
};
const VERSION: &str = "1.2-stage";
include!("staged_decl.rs");
include!("malformed.rs");
thread_local! {static STATE:RefCell<(u32,Vec<Value>)>=RefCell::new((0,vec![]));}
fn event(value: Value) -> u32 {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.1.push(value);
        st.0
    })
}
fn effective_consent(_: &Path) -> ProjectConsent {
    ProjectConsent {
        mode: if event(json!(1)) == 1 {
            ConsentMode::Never
        } else {
            ConsentMode::Ask
        },
        cohort_project_id: Some("default".to_owned()),
        include_surface: false,
    }
}
fn make_meta() -> SessionMeta {
    serde_json::from_value(
        json!({"sessionId":"s","startedAt":"a","startedEpoch":0,"lastActivityEpoch":0}),
    )
    .unwrap()
}
fn begin_session(_: &Path, label: Option<String>) -> Result<SessionMeta, String> {
    if event(json!([2, label])) == 2 {
        Err("begin".into())
    } else {
        Ok(make_meta())
    }
}
fn resolve_or_create_active_session(
    _: &Path,
    label: Option<String>,
) -> Result<SessionMeta, String> {
    if event(json!([3, label])) == 3 {
        Err("session".into())
    } else {
        Ok(make_meta())
    }
}
fn evaluate_session_audit(_: &Path, m: &SessionMeta) -> AuditEvaluation {
    let mode = event(json!(4));
    let mut receipts = vec![];
    let mut summary = AuditSummary::default();
    if mode == 4 || mode == 14 {
        summary.workaround_count = 3;
        summary.need_count = 2;
        summary.win_count = 1;
        summary.explained_receipts = 1;
        summary.acked_receipts = 1;
        for i in 0..4 {
            receipts.push(BlockingReceipt {
                id: format!("r-{i}"),
                kind: "test".into(),
                description: format!("detail {i} β"),
                explained: i == 0 || mode == 14,
                acked: i == 2,
            });
        }
        if mode == 4 {
            summary.unexplained_receipts = 2
        } else {
            summary.explained_receipts = 4
        }
    }
    AuditEvaluation {
        meta: m.clone(),
        receipts,
        summary,
        telemetry_events: vec![],
        cli_commands: 0,
        cli_failures: 0,
        uncoded_cli_failures: 0,
        notes: vec![],
        acks: vec![],
    }
}
fn build_staged(
    _: &Path,
    _: &AuditEvaluation,
    surface: bool,
    url: Option<&str>,
    agent: Option<&str>,
) -> Result<StagedEnvelope, String> {
    let mode = event(json!([5, surface, url, agent]));
    if mode == 5 {
        return Err("build".into());
    }
    let mut payload =
        json!({"version":2,"items":[{"summary":"test\n β"}],"nested":{"a":[],"b":true}});
    if mode != 10 {
        payload["sessionId"] = json!(if mode == 11 { "not valid" } else { "s" })
    }
    Ok(StagedEnvelope {
        payload,
        secret_matches: 8,
        high_entropy_hits: 9,
        payload_sha256: "hash\"".into(),
    })
}
fn seal_session(_: &Path, m: &mut SessionMeta) -> Result<(), String> {
    if event(json!([7, m.session_id])) == 7 {
        Err("seal".into())
    } else {
        Ok(())
    }
}
fn feedback_root(_: &Path) -> PathBuf {
    PathBuf::from("synthetic")
}
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if event(json!([6, path, std::str::from_utf8(bytes).unwrap()])) == 6 {
        Err("write".into())
    } else {
        Ok(())
    }
}
fn stage_pretty(data: &[u8]) -> String {
    let mut tape = vec![0; data.len()];
    let mut d = vec![0; 4096];
    let n = bridge::library::xcli_stage_pretty(data, &mut tape, &mut d).unwrap();
    d.truncate(n.try_into().unwrap());
    String::from_utf8(d).unwrap()
}
macro_rules! drive {
    () => {
        pub fn call(action: u32, r: &Request) -> Outcome {
            match action {
                2 => act_begin(&r.cwd, r),
                7 => act_audit(&r.cwd),
                8 => act_preview(&r.cwd, r),
                9 => act_stage(&r.cwd, r),
                20 => act_clear(&r.cwd),
                _ => unreachable!(),
            }
        }
    };
}
mod old {
    use super::*;
    include!("original_local.rs");
    drive!();
}
mod new {
    use super::*;
    use crate::bridge::library as k;
    include!("ad_local.rs");
    drive!();
}
fn pair(action: u32, r: &Request, mode: u32, f: fn(u32, &Request) -> Outcome) -> Value {
    STATE.with(|s| *s.borrow_mut() = (mode, vec![]));
    if action == 20 {
        let root = feedback_root(&r.cwd);
        let _ = fs::remove_file(&root);
        let _ = fs::remove_dir_all(&root);
        if mode == 1 {
            fs::create_dir(&root).unwrap()
        }
        if mode == 2 {
            fs::write(&root, b"file").unwrap()
        }
    }
    let o = f(action, r);
    STATE.with(|s| {
        json!([
            o.result,
            o.text,
            o.findings,
            std::mem::take(&mut s.borrow_mut().1)
        ])
    })
}
fn main() {
    let mut req = Request {
        verb: "feedback",
        target: None,
        host: None,
        args: [
            ("repro-url", None),
            ("agent", Some(Arg::String("Agent".into()))),
            ("label", None),
        ]
        .into(),
        flags: [("surface", true)].into(),
        cwd: ".".into(),
        argv: vec![],
    };
    if let Some(v) = env::args().nth(1) {
        let f = if v == "k" { new::call } else { old::call };
        let start = std::time::Instant::now();
        let mut checksum = 0;
        for _ in 0..500 {
            for (action, m) in [(2, 0), (7, 0), (7, 4), (8, 0), (9, 0)] {
                checksum += std::hint::black_box(pair(action, &req, m, f))[1]
                    .as_str()
                    .unwrap()
                    .len();
            }
        }
        println!("{} {checksum}", start.elapsed().as_nanos());
        return;
    }
    for action in [2, 7, 8, 9, 20] {
        for mode in [0, 1, 2, 3, 4, 5, 6, 7, 10, 11, 14] {
            if action == 20 && mode > 2 {
                continue;
            }
            req.args.insert(
                "label",
                if mode % 2 == 0 {
                    Some(Arg::String(" β ".into()))
                } else {
                    None
                },
            );
            let a = pair(action, &req, mode, old::call);
            let b = pair(action, &req, mode, new::call);
            assert_eq!(a, b, "{action} {mode}");
            println!("{}", json!([action, mode, a]))
        }
    }
}
