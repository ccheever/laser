#![allow(dead_code, unused_imports)]
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
pub mod identity;
mod redact;
mod ops {
    pub mod feedback {
        pub use crate::identity;
    }
}
#[path = "ad_session.rs"]
mod session;
use identity::sha256_hex;
use redact::{redact_text, sanitize_repro_url};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use session::*;
use std::{fs, io::IsTerminal, path::Path};
const VERSION: &str = "1.2-stage";
mod env {
    pub use std::env::var;
    pub mod consts {
        pub const OS: &str = "macos";
        pub const ARCH: &str = "aarch64";
    }
}
type Exact3SurfaceSummary = Value;
include!("staged_decl.rs");
fn effective_consent(_: &Path) -> identity::ProjectConsent {
    identity::ProjectConsent {
        cohort_project_id: Some("fallback".into()),
        ..Default::default()
    }
}
fn is_ephemeral_env() -> bool {
    true
}
fn compute_workspace_id(_: &Path) -> String {
    "abc012".into()
}
fn now_epoch_secs() -> u64 {
    946684800
}
fn compute_exact3_surface_summary(cwd: &Path) -> Result<Value, String> {
    if cwd.ends_with("unavailable") {
        Err("no app.contract found for --surface".into())
    } else {
        Ok(json!({"hostTargets":["web"],"screenCount":9,"kind":"exact3-structural-v1"}))
    }
}
mod original {
    use super::*;
    include!("orig_stage.rs");
    pub(super) fn run(
        cwd: &Path,
        e: &AuditEvaluation,
        surf: bool,
        u: Option<&str>,
        agent: Option<&str>,
    ) -> Result<StagedEnvelope, String> {
        build_staged(cwd, e, surf, u, agent)
    }
}
mod adapted {
    use super::*;
    use bridge::library as k;
    include!("ad_stage.rs");
    pub(super) fn run(
        cwd: &Path,
        e: &AuditEvaluation,
        surf: bool,
        u: Option<&str>,
        agent: Option<&str>,
    ) -> Result<StagedEnvelope, String> {
        build_staged(cwd, e, surf, u, agent)
    }
    pub(super) fn pretty(data: &[u8]) -> String {
        stage_pretty(data)
    }
    pub(super) fn packet(e: &AuditEvaluation, a: &Value) -> Vec<u8> {
        stage_input(
            e,
            Some("fallback"),
            a["endedAt"].as_str().unwrap(),
            "abc012",
            a["agent"].as_str().unwrap(),
            a["reproUrl"].as_str(),
            a.get("surfaceSummary"),
        )
    }
}
fn evaluation(full: bool) -> AuditEvaluation {
    let meta = SessionMeta {
        session_id: "session-1".into(),
        run_id: full.then(|| "run β".into()),
        started_at: "begin".into(),
        started_epoch: 2,
        last_activity_epoch: 3,
        ended_at: full.then(|| "end".into()),
        ended_epoch: None,
        sealed: full,
        cohort_project_id: full.then(String::new),
        base_git_head: None,
    };
    let mut e = AuditEvaluation {
        meta,
        receipts: vec![],
        summary: AuditSummary::default(),
        telemetry_events: vec![],
        cli_commands: 9,
        cli_failures: 7,
        uncoded_cli_failures: 2,
        notes: vec![],
        acks: vec![],
    };
    if full {
        e.notes.push(serde_json::from_value(json!({"id":"n-001","ts":"","component":"cli","kind":"rough","summary":"password=sample","detail":{"expected":"x\n\""},"secretMatches":3,"highEntropyHits":4})).unwrap());
        e.acks.push(serde_json::from_value(json!({"ts":"","receiptId":"r","reason":"ok","secretMatches":5,"highEntropyHits":6})).unwrap());
        e.telemetry_events.push(serde_json::from_value(json!({"component":"exact3","source":"cli","eventType":"build","verb":"verb","count":2,"recovered":false})).unwrap());
        e.summary.note_count = 1;
    }
    e
}
fn main() {
    let root = std::env::current_dir().unwrap().join("staging");
    fs::create_dir_all(&root).unwrap();
    std::env::set_var("EXACT3_FEEDBACK_AGENT", "  Éval-BOT\t");
    if let Some(mode) = std::env::args().nth(1) {
        let e = evaluation(true);
        let start = std::time::Instant::now();
        let mut sum = 0;
        for _ in 0..400 {
            let f = if mode == "k" {
                adapted::run
            } else {
                original::run
            };
            let v = std::hint::black_box(f(
                &root,
                &e,
                true,
                Some("https://site.test/path?q=ignored"),
                None,
            ))
            .unwrap();
            sum += v.payload_sha256.as_bytes()[0] as usize + v.secret_matches + v.high_entropy_hits;
        }
        println!("{} {sum}", start.elapsed().as_nanos());
        return;
    }
    for bits in 0..32 {
        let dir = root.join(bits.to_string());
        fs::create_dir_all(&dir).unwrap();
        if bits & 1 != 0 {
            fs::write(dir.join("schema.ts"), "").unwrap();
        }
        if bits & 2 != 0 {
            fs::write(dir.join("manifest.json"), "").unwrap();
        }
        if bits & 4 != 0 {
            fs::create_dir_all(dir.join(".ibex")).unwrap();
        }
        if bits & 8 != 0 {
            fs::create_dir_all(dir.join(".ibex3")).unwrap();
        }
        let e = evaluation(bits & 16 != 0);
        let src = match bits % 4 {
            0 => None,
            1 => Some(""),
            2 => Some("AGENT"),
            _ => Some("Écho \"B\""),
        };
        let url = if bits % 3 == 0 {
            None
        } else {
            Some("https://site.test/path/?q=ignored")
        };
        let surface = bits % 5 >= 2;
        let a = original::run(&dir, &e, surface, url, src).unwrap();
        let b = adapted::run(&dir, &e, surface, url, src).unwrap();
        assert_eq!(
            serde_json::to_value(&a).unwrap(),
            serde_json::to_value(&b).unwrap(),
            "case {bits}"
        );
        let payload = serde_json::to_vec(&a.payload).unwrap();
        assert_eq!(
            adapted::pretty(&payload),
            serde_json::to_string_pretty(&a.payload).unwrap()
        );
        let g = adapted::packet(&e, &a.payload);
        println!(
            "{}",
            json!([
                bits,
                identity::hex_encode(&g),
                a.payload_sha256,
                a.secret_matches,
                a.high_entropy_hits
            ])
        );
    }
    for value in [None, Some(""), Some(" \u{3000}"), Some("X")] {
        match value {
            None => std::env::remove_var("EXACT3_FEEDBACK_AGENT"),
            Some(v) => std::env::set_var("EXACT3_FEEDBACK_AGENT", v),
        }
        let e = evaluation(false);
        let a = original::run(&root, &e, false, None, None).unwrap();
        let b = adapted::run(&root, &e, false, None, None).unwrap();
        assert_eq!(
            serde_json::to_value(&a).unwrap(),
            serde_json::to_value(b).unwrap()
        );
    }
    for url in [None, Some("http://bad"), Some(" ")] {
        let e = evaluation(false);
        let dir = root.join("unavailable");
        assert_eq!(
            original::run(&dir, &e, true, url, None).unwrap_err(),
            adapted::run(&dir, &e, true, url, None).unwrap_err()
        );
    }
}
