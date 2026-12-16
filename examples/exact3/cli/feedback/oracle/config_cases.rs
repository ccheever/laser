#![allow(dead_code)]
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
#[path = "ad_identity.rs"]
mod adapted;
#[path = "identity.rs"]
mod original;
use original::{ConsentMode as Mode, FeedbackConfigFile as C};
use serde_json::json;
use std::{env, fs};

fn rust(raw: &[u8], op: u32, key: &str, label: &str, flag: bool) -> (Vec<u8>, [u32; 2]) {
    let mut cfg = serde_json::from_slice::<C>(raw).unwrap_or_default();
    if op == 1 {
        let mut out = vec![];
        let mut bits = 0;
        if flag {
            bits = 3
        } else if let Some(pc) = cfg.projects.get(key) {
            bits = match pc.mode {
                Mode::Ask => 0,
                Mode::Local => 1,
                Mode::Always => 2,
                Mode::Never => 3,
            };
            if pc.include_surface {
                bits |= 4
            }
            if let Some(l) = &pc.cohort_project_id {
                bits |= 8;
                out.extend_from_slice(l.as_bytes())
            }
        } else if let Some(wild) = cfg.projects.get("*") {
            bits = match wild.mode {
                Mode::Never => 3,
                Mode::Local => 1,
                _ => 0,
            }
        }
        return (out, [cfg.allow_source_disclosure as u32, bits]);
    }
    if op == 2 {
        cfg.allow_source_disclosure = flag
    }
    if op == 3 {
        cfg.projects
            .entry(key.to_owned())
            .or_default()
            .cohort_project_id = Some(label.to_owned())
    }
    if op >= 4 {
        let entry = cfg.projects.entry(key.to_owned()).or_default();
        let mode = match op {
            4 => Mode::Ask,
            5 => Mode::Local,
            6 => Mode::Always,
            7 => Mode::Never,
            _ => unreachable!(),
        };
        entry.mode = mode.clone();
        entry.include_surface = flag && mode == Mode::Always;
    }
    (
        serde_json::to_vec_pretty(&cfg).unwrap(),
        [cfg.allow_source_disclosure as u32, 0],
    )
}
fn check(s: &str, op: u32, key: &str, label: &str, flag: bool) {
    let a = rust(s.as_bytes(), op, key, label, flag);
    let b = adapted::config(op, s.as_bytes(), key, label, flag);
    assert_eq!(
        (&a.1, String::from_utf8_lossy(&a.0)),
        (&b.1, String::from_utf8_lossy(&b.0)),
        "input {s:?} op={op} key={key:?}"
    );
    println!(
        "{}",
        json!([
            s,
            op,
            key,
            label,
            flag,
            String::from_utf8(a.0).unwrap(),
            a.1
        ])
    )
}
fn main() {
    let source = r#"{"projects":{"z":{"mode":"local"},"*":{"mode":"never","include_surface":true},"a":{"mode":"always","cohort_project_id":"β","include_surface":true}},"allow_source_disclosure":true}"#;
    if let Some(v) = env::args().nth(1) {
        let mut checksum = 0;
        let start = std::time::Instant::now();
        for _ in 0..3000 {
            for op in [0, 1, 2, 3, 6] {
                let s = std::hint::black_box(source.as_bytes());
                let (d, info) = if v == "k" {
                    adapted::config(op, s, "a", "label", op != 1)
                } else {
                    rust(s, op, "a", "label", op != 1)
                };
                checksum += std::hint::black_box(d).len() + info[1] as usize
            }
        }
        println!("{} {checksum}", start.elapsed().as_nanos());
        return;
    }
    for op in 0..8 {
        for flag in [false, true] {
            check(source, op, "a", "λ\n\"", flag);
            check(source, op, "b", "", flag)
        }
    }
    for word in include_str!("config_inputs.jsonl").lines() {
        let s: String = serde_json::from_str(word).unwrap();
        check(&s, 0, "", "", false);
    }
    for mode in ["ask", "local", "always", "never"] {
        let s=json!({"projects":{"*":{"mode":mode,"cohort_project_id":"wild","include_surface":true}}}).to_string();
        check(&s, 1, "unknown", "", false);
        check(&s, 1, "*", "", false);
    }
    let root = env::current_dir().unwrap().join("private-config");
    env::set_var("EXACT3_FEEDBACK_CONFIG_DIR", &root);
    let path = original::consent_config_path();
    let cfg: C = serde_json::from_str(source).unwrap();
    let (buf, _) = adapted::config(0, source.as_bytes(), "", "", false);
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_file(&root);
    original::save_config(&cfg).unwrap();
    let expected = fs::read(&path).unwrap();
    fs::remove_dir_all(&root).unwrap();
    adapted::save_config(&buf).unwrap();
    assert_eq!(adapted::load_config(), expected);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert_eq!(
        original::save_config(&cfg).unwrap_err(),
        adapted::save_config(&buf).unwrap_err()
    );
    fs::remove_dir_all(&root).unwrap();
    fs::write(&root, b"").unwrap();
    assert_eq!(
        original::save_config(&cfg).unwrap_err(),
        adapted::save_config(&buf).unwrap_err()
    );
    fs::remove_file(&root).unwrap();
}
