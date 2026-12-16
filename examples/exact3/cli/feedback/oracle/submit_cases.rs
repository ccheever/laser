#![allow(dead_code, unused_imports)]
mod abi {
    include!("abi/manual.rs");
}
pub mod identity;
mod ops {
    pub mod feedback {
        pub use crate::identity;
    }
}
mod session;
use exact_diag::{ids, Diagnostic};
use exact_op::{Arg, Outcome, Request};
use identity::{ConsentMode, ProjectConsent};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use session::{is_safe_session_id, SessionMeta};
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
};
include!("submit_decl.rs");
#[derive(Default)]
struct Run {
    mode: u32,
    events: Vec<Value>,
    trace: Vec<(u32, bool, u32, u32)>,
}
thread_local! {static TRACE:std::cell::Cell<bool>=std::cell::Cell::new(true);static RUN:RefCell<Run>=RefCell::new(Run::default());}
fn mode() -> u32 {
    RUN.with(|v| v.borrow().mode)
}
fn event(e: Value) -> u32 {
    RUN.with(|v| v.borrow_mut().events.push(e));
    mode()
}
trait Terminal {
    fn is_terminal(&self) -> bool {
        matches!(mode(), 7..=9)
    }
}
impl Terminal for std::io::Stdin {}
impl Terminal for std::io::Stdout {}
mod env {
    pub fn var(name: impl AsRef<str>) -> Result<String, ()> {
        assert_eq!(name.as_ref(), "EXACT3_FEEDBACK_AUTO_SEND");
        Ok(if matches!(super::mode(), 10 | 11) {
            "true"
        } else {
            "0"
        }
        .into())
    }
}
fn is_agent_sandbox_env() -> bool {
    mode() == 12
}
fn effective_consent(_: &Path) -> ProjectConsent {
    ProjectConsent {
        mode: match event(json!("consent")) {
            1 => ConsentMode::Never,
            2 => ConsentMode::Local,
            6..=9 | 13 => ConsentMode::Ask,
            _ => ConsentMode::Always,
        },
        include_surface: false,
        cohort_project_id: Some("project".into()),
    }
}
fn feedback_root(_: &Path) -> PathBuf {
    "synthetic-feedback".into()
}
fn resolve_or_create_active_session(
    _: &Path,
    label: Option<String>,
) -> Result<SessionMeta, String> {
    if event(json!(["resolve", label])) == 3 {
        return Err("resolve failed".into());
    }
    Ok(serde_json::from_value(
        json!({"sessionId":"s","startedAt":"a","startedEpoch":0,"lastActivityEpoch":0}),
    )
    .unwrap())
}
struct Eval {
    meta: SessionMeta,
}
fn evaluate_session_audit(_: &Path, m: &SessionMeta) -> Eval {
    event(json!("evaluate"));
    Eval { meta: m.clone() }
}
fn fixture() -> StagedEnvelope {
    StagedEnvelope {
        payload: json!({"sessionId":if mode()==32{"invalid id"}else{"s"},"tier":if mode()==5{2}else{1}}),
        secret_matches: usize::from(mode() == 11),
        high_entropy_hits: 0,
        payload_sha256: "digest".into(),
    }
}
fn build_staged(
    _: &Path,
    _: &Eval,
    surface: bool,
    url: Option<&str>,
    agent: Option<&str>,
) -> Result<StagedEnvelope, String> {
    if event(json!(["build", surface, url, agent])) == 4 {
        Err("build failed".into())
    } else {
        Ok(fixture())
    }
}
fn seal_session(_: &Path, m: &mut SessionMeta) -> Result<(), String> {
    if event(json!(["seal", m.session_id])) == 19 {
        Err("seal failed".into())
    } else {
        Ok(())
    }
}
fn write_staged_in(_: &Path, subdir: &str, e: &StagedEnvelope) -> Result<PathBuf, String> {
    if matches!(event(json!(["write", subdir, e])), 13 | 18 | 36) {
        Err("write failed".into())
    } else {
        Ok(Path::new(subdir).join("s.json"))
    }
}
fn ingest_token() -> Option<String> {
    (event(json!("token")) != 10).then(|| "fixture".into())
}
fn prompt_dev_tty(s: &str) -> Result<bool, String> {
    match event(json!(["prompt", s])) {
        7 => Ok(false),
        8 => Err("prompt failed".into()),
        _ => Ok(true),
    }
}
fn collector_endpoint(s: Option<&str>) -> String {
    event(json!(["endpoint", s]));
    s.unwrap_or("https://example.invalid/").to_owned()
}
fn validate_collector_endpoint(s: &str) -> Result<(), String> {
    if event(json!(["validate", s])) == 14 {
        Err("invalid endpoint".into())
    } else {
        Ok(())
    }
}
fn now_rfc3339() -> String {
    "fixed".into()
}
fn curl_request(
    method: &str,
    url: &str,
    headers: &[(&str, &str)],
    body: Option<&[u8]>,
) -> Result<(u16, String), String> {
    let m = event(json!([
        method,
        url,
        headers,
        body.map(|v| std::str::from_utf8(v).unwrap())
    ]));
    if m == 15 {
        return Err("child failed".into());
    }
    let status = match m {
        16 | 36 => 429,
        17 | 18 => 500,
        20 => 400,
        21 | 35 => 201,
        22 => 204,
        27 => 499,
        28 => 503,
        29 => 0,
        _ => 200,
    };
    let value = match m {
        23 => "!",
        24 => "{}",
        25 => r#"{"id":"d"}"#,
        26 => r#"{"id":false,"deleteToken":"stub"}"#,
        _ => r#"{"id":"d","deleteToken":"stub"}"#,
    };
    Ok((status, value.into()))
}
fn records() -> Vec<SentReceipt> {
    ["first", "other", "last"]
        .iter()
        .map(|v| SentReceipt {
            id: if *v == "other" {
                "x"
            } else if mode() == 45 {
                "bad id"
            } else {
                "d"
            }
            .into(),
            delete_token: v.to_string(),
            session_id: "s".into(),
            sent_at: "fixed".into(),
            endpoint: "https://receipt.invalid//".into(),
        })
        .collect()
}
fn with_file_lock<T>(p: &Path, f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    if event(json!(["lock", p])) == 42 {
        Err("lock failed".into())
    } else {
        f()
    }
}
fn read_sent_receipts(p: &Path) -> Result<Vec<SentReceipt>, String> {
    match event(json!(["read", p])) {
        43 => Err("read failed".into()),
        44 => Ok(vec![]),
        _ => Ok(records()),
    }
}
fn update_sent_receipts<T>(
    _: &Path,
    f: impl FnOnce(&mut Vec<SentReceipt>) -> Result<T, String>,
) -> Result<T, String> {
    let mut all = records();
    let r = f(&mut all)?;
    if matches!(event(json!(["update", all])), 37 | 46) {
        Err("save failed".into())
    } else {
        Ok(r)
    }
}
macro_rules! calls {
    () => {
        pub fn apply(del: bool, r: &Request) -> Outcome {
            if del {
                act_delete(&r.cwd, r)
            } else {
                act_send(&r.cwd, r)
            }
        }
    };
}
mod old {
    use super::*;
    include!("orig_submit.rs");
    calls!();
}
mod new {
    use super::*;
    mod k {
        pub use super::abi::*;
        pub fn xcli_submit(
            del: bool,
            op: u32,
            ok: bool,
            code: u32,
            state: &mut [u32],
        ) -> Result<u32, LaserError> {
            let next = super::abi::xcli_submit(del, op, ok, code, state)?;
            if super::TRACE.with(|v| v.get()) {
                super::RUN.with(|v| v.borrow_mut().trace.push((op, ok, code, next)));
            }
            Ok(next)
        }
    }
    mod collector {
        use super::*;
        include!("ad_collector.rs");
        pub(super) fn word(i: u32) -> String {
            collector_word(i)
        }
        pub(super) fn url(s: &str, id: Option<&str>) -> String {
            diary_url(s, id)
        }
    }
    use collector::{url as diary_url, word as collector_word};
    include!("ad_policy.rs");
    include!("ad_name.rs");
    include!("ad_incoming.rs");
    include!("ad_submit.rs");
    calls!();
}
fn pair(
    del: bool,
    r: &Request,
    m: u32,
    f: fn(bool, &Request) -> Outcome,
) -> (Value, Vec<(u32, bool, u32, u32)>) {
    RUN.with(|v| {
        *v.borrow_mut() = Run {
            mode: m,
            ..Default::default()
        }
    });
    let o = f(del, r);
    RUN.with(|v| {
        let mut a = v.borrow_mut();
        (
            json!([o.result, o.text, o.findings, a.events]),
            std::mem::take(&mut a.trace),
        )
    })
}
fn request(m: u32) -> Request {
    let mut r = Request {
        verb: "feedback",
        target: None,
        host: None,
        cwd: ".".into(),
        argv: vec![],
        flags: [("surface", false)].into(),
        args: [
            ("repro-url", None),
            ("agent", None),
            ("staged", None),
            ("id", None),
            ("endpoint", None),
        ]
        .into(),
    };
    if m != 41 {
        r.args.insert(
            "id",
            Some(Arg::String(if m == 45 { "bad id" } else { "d" }.into())),
        );
    }
    if m == 47 {
        r.args.insert(
            "endpoint",
            Some(Arg::String("https://override.invalid/".into())),
        );
    }
    if matches!(m, 30..=35) {
        r.args.insert(
            "staged",
            Some(Arg::String(if m == 30 { "bad id" } else { "s" }.into())),
        );
    }
    r
}
fn main() {
    if let Some(arg) = std::env::args().nth(1) {
        TRACE.with(|v| v.set(false));
        let f = if arg == "k" { new::apply } else { old::apply };
        let r = request(0);
        let mut n = 0;
        let t = std::time::Instant::now();
        for _ in 0..400 {
            for (del, m) in [(false, 0), (false, 6), (false, 16), (true, 0), (true, 44)] {
                n += std::hint::black_box(pair(del, &r, m, f).0)[1]
                    .as_str()
                    .unwrap()
                    .len();
            }
        }
        println!("{} {n}", t.elapsed().as_nanos());
        return;
    }
    let root = feedback_root(Path::new(".")).join("staged");
    fs::create_dir_all(&root).unwrap();
    for del in [false, true] {
        for m in 0..=47 {
            if del && !matches!(m,0|14..=17|20..=22|29|41..=47) {
                continue;
            }
            if !del && m >= 38 {
                continue;
            }
            RUN.with(|v| v.borrow_mut().mode = m);
            let path = root.join("s.json");
            if m == 31 {
                let _ = fs::remove_file(path);
            } else if m == 33 {
                fs::write(path, b"{").unwrap()
            } else {
                fs::write(path, serde_json::to_vec(&fixture()).unwrap()).unwrap()
            }
            let r = request(m);
            let a = pair(del, &r, m, old::apply).0;
            let (b, trace) = pair(del, &r, m, new::apply);
            assert_eq!(a, b, "delete={del} mode={m}");
            println!("{}", json!([del, m, a, trace]))
        }
    }
}
