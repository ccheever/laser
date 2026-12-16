#![allow(dead_code)]
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
#[path = "ad_session.rs"]
mod adapted;
pub mod identity;
#[path = "session.rs"]
mod original;
mod ops {
    pub mod feedback {
        pub use crate::identity;
    }
}
use serde_json::{json, Value};
use std::{env, fs, process::Command};

fn main() {
    let root = env::current_dir().unwrap().join("repository");
    fs::create_dir_all(&root).unwrap();
    env::set_var("GIT_CEILING_DIRECTORIES", root.parent().unwrap());
    env::set_var("GIT_CONFIG_GLOBAL", "/dev/null");
    env::set_var("GIT_CONFIG_NOSYSTEM", "1");
    env::set_var("HOME", &root);
    let dir = original::session_dir(&root, "test");
    fs::create_dir_all(&dir).unwrap();
    let input = json!({"sessionId":"test","startedAt":"test","startedEpoch":1,"lastActivityEpoch":1,"sealed":false});
    let a = serde_json::from_value(input.clone()).unwrap();
    let b = serde_json::from_value(input).unwrap();
    let data = fs::read_to_string("audit-input.jsonl").unwrap();
    for (index, line) in data.lines().enumerate() {
        let v: Value = serde_json::from_str(line).unwrap();
        let changed = v[3].as_u64().unwrap() as usize;
        if let Some(variant) = env::args().nth(1) {
            if index + 1 != data.lines().count() {
                continue;
            }
            let mut sum = 0;
            let start = std::time::Instant::now();
            for _ in 0..6 {
                let n = if variant == "k" {
                    let result = std::hint::black_box(adapted::evaluate_session_audit(&root, &b));
                    result.summary.total_receipts + result.cli_failures
                } else {
                    let result = std::hint::black_box(original::evaluate_session_audit(&root, &a));
                    result.summary.total_receipts + result.cli_failures
                };
                sum += n;
            }
            println!("{} {sum}", start.elapsed().as_nanos());
            return;
        }
        if changed > 0 && !root.join(".git").is_dir() {
            assert!(Command::new("git")
                .args(["init", "-q"])
                .current_dir(&root)
                .status()
                .unwrap()
                .success());
            for i in 0..changed {
                fs::write(root.join(format!("untracked-{i}")), "").unwrap()
            }
        }
        for (j, name) in ["telemetry.jsonl", "notes.jsonl", "acks.jsonl"]
            .iter()
            .enumerate()
        {
            let body = v[j]
                .as_array()
                .unwrap()
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            fs::write(dir.join(name), body).unwrap()
        }
        macro_rules! view {
            ($provider:ident,$meta:expr) => {{
                let r = $provider::evaluate_session_audit(&root, $meta);
                json!([
                    r.summary,
                    r.receipts,
                    r.telemetry_events,
                    r.cli_commands,
                    r.cli_failures,
                    r.uncoded_cli_failures
                ])
            }};
        }
        let expected = view!(original, &a);
        let actual = view!(adapted, &b);
        assert_eq!(expected, actual, "case {index}");
        let g = adapted::audit_tape(
            &serde_json::from_value::<Vec<_>>(v[0].clone()).unwrap(),
            &serde_json::from_value::<Vec<_>>(v[1].clone()).unwrap(),
            &serde_json::from_value::<Vec<_>>(v[2].clone()).unwrap(),
            changed,
        );
        println!("{}", json!([identity::hex_encode(&g), expected]));
    }
}
