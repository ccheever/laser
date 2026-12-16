#![allow(dead_code)]
use exact_diag::{ids, Diagnostic};
use exact_op::{Arg, Outcome, Request};
use serde_json::{json, Value};
use std::{cell::RefCell, path::Path};
mod identity;
use identity::{ConsentMode, FeedbackConfigFile, ProjectConsent};
mod k {
    include!("abi/manual.rs");
}
include!("malformed.rs");
#[derive(Default)]
struct Host {
    mode: u32,
    bits: u32,
    events: Vec<Value>,
    endpoints: u32,
}
thread_local! {static HOST:RefCell<Host>=RefCell::new(Host::default());}
fn event(op: u32) -> u32 {
    HOST.with(|v| {
        let mut h = v.borrow_mut();
        h.events.push(json!(op));
        h.bits
    })
}
fn mode(i: u32) -> ConsentMode {
    match i {
        0 => ConsentMode::Ask,
        1 => ConsentMode::Local,
        2 => ConsentMode::Always,
        _ => ConsentMode::Never,
    }
}
fn effective_consent(_: &Path) -> ProjectConsent {
    let bits = event(1);
    ProjectConsent {
        mode: mode(HOST.with(|h| h.borrow().mode)),
        include_surface: bits & 1 != 0,
        cohort_project_id: (bits & 4 != 0).then(|| "cohort\nβ".into()),
    }
}
fn config() -> FeedbackConfigFile {
    FeedbackConfigFile {
        projects: Default::default(),
        allow_source_disclosure: event(2) & 2 != 0,
    }
}
fn save(cfg: &FeedbackConfigFile) -> Result<(), String> {
    HOST.with(|h| h.borrow_mut().events.push(json!([13, cfg])));
    if HOST.with(|h| h.borrow().bits & 64 != 0) {
        Err("save failed".into())
    } else {
        Ok(())
    }
}
fn canonical_project_key(_: &Path) -> String {
    event(12);
    "project".into()
}
fn compute_workspace_id(_: &Path) -> String {
    event(3);
    "work\"1".into()
}
fn is_ephemeral_env() -> bool {
    event(4) & 8 != 0
}
fn is_agent_sandbox_env() -> bool {
    event(5) & 16 != 0
}
fn ingest_token() -> Option<String> {
    (event(6) & 32 != 0).then(|| "fixture".into())
}
fn collector_endpoint(_: Option<&str>) -> String {
    HOST.with(|h| {
        let mut h = h.borrow_mut();
        h.endpoints += 1;
        let n = h.endpoints;
        h.events.push(json!(6 + n));
        format!("endpoint{n}")
    })
}
fn reset_machine_salt() -> Result<String, String> {
    if event(11) & 64 == 0 {
        Ok("abc123".into())
    } else {
        Err("reset failed".into())
    }
}
macro_rules! calls {
    () => {
        pub fn call(kind: u32, i: u32, bits: u32, r: &Request) -> Outcome {
            match kind {
                0 => act_status(&r.cwd),
                1 => act_set_mode(&r.cwd, mode(i), bits & 1 != 0),
                2 => act_source_disclosure(bits & 2 != 0),
                3 => act_cohort(&r.cwd, r),
                4 => act_reset_id(),
                _ => unreachable!(),
            }
        }
    };
}
mod old {
    use super::*;
    fn load_config() -> FeedbackConfigFile {
        config()
    }
    fn save_config(cfg: &FeedbackConfigFile) -> Result<(), String> {
        save(cfg)
    }
    include!("orig_settings.rs");
    calls!();
}
mod new {
    use super::*;
    mod identity {
        use super::k;
        include!("settings_config.rs");
    }
    fn load_config() -> Vec<u8> {
        serde_json::to_vec(&config()).unwrap()
    }
    fn save_config(cfg: &[u8]) -> Result<(), String> {
        save(&serde_json::from_slice(cfg).unwrap())
    }
    include!("settings_local.rs");
    include!("settings_policy.rs");
    include!("ad_settings.rs");
    calls!();
}
fn pair(kind: u32, i: u32, bits: u32, f: fn(u32, u32, u32, &Request) -> Outcome) -> Value {
    let label = match bits & 3 {
        0 => None,
        1 => Some(Arg::String(" \n".into())),
        _ => Some(Arg::String(" β \" ".into())),
    };
    let r = Request {
        verb: "feedback",
        target: None,
        host: None,
        cwd: ".".into(),
        argv: vec![],
        flags: Default::default(),
        args: [("label", label)].into(),
    };
    HOST.with(|v| {
        *v.borrow_mut() = Host {
            mode: i,
            bits,
            ..Default::default()
        }
    });
    let o = f(kind, i, bits, &r);
    HOST.with(|v| json!([o.result, o.text, o.findings, v.borrow().events]))
}
fn main() {
    if let Some(arg) = std::env::args().nth(1) {
        let f = if arg == "k" { new::call } else { old::call };
        let mut n = 0;
        let t = std::time::Instant::now();
        for i in 0..5000 {
            n += std::hint::black_box(pair(i % 5, i % 4, 63, f))[1]
                .as_str()
                .unwrap()
                .len()
        }
        println!("{} {n}", t.elapsed().as_nanos());
        return;
    }
    for kind in 0..5 {
        for i in 0..4 {
            if kind > 1 && i != 0 {
                continue;
            }
            for bits in 0..128 {
                if kind == 0 && bits >= 64 {
                    continue;
                }
                if kind > 0 && bits & 63 > 3 {
                    continue;
                }
                let a = pair(kind, i, bits, old::call);
                let b = pair(kind, i, bits, new::call);
                assert_eq!(a, b, "{kind} {i} {bits}");
                println!("{}", json!([kind, i, bits, a]))
            }
        }
    }
}
