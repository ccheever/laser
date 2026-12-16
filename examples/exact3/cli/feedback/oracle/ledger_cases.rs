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
use std::{env, fs, path::Path};

fn ledger(root: &Path, n: usize, step: usize, stored: &str, existing: &str, incoming: bool) {
    let mut text = String::new();
    let line = json!({"id":"","ts":"","epoch":0,"source":"cli","component":"exact3","verb":"check","exit":1,"ms":0});
    for i in 0..n {
        let mut v = line.clone();
        v["id"] = json!(if i == 0 {
            existing.to_owned()
        } else {
            format!("r-{i:03}")
        });
        v["ms"] = json!(i);
        if step != 0 && i % step == 0 {
            v["exit"] = json!(0)
        }
        text.push_str(&v.to_string());
        text.push('\n');
    }
    let mut data = line;
    data["ms"] = json!(n);
    data["exit"] = json!(if incoming { 0 } else { 1 });
    macro_rules! apply {
        ($provider:ident) => {{
            let path = root.join(stringify!($provider));
            let dir = $provider::session_dir(&path, "testing");
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("telemetry.jsonl"), &text).unwrap();
            fs::write(dir.join("telemetry.seq"), stored).unwrap();
            $provider::append_cli_telemetry(
                &path,
                "testing",
                serde_json::from_value(data.clone()).unwrap(),
            )
            .unwrap();
            (
                fs::read_to_string(dir.join("telemetry.jsonl")).unwrap(),
                fs::read_to_string(dir.join("telemetry.seq")).unwrap(),
            )
        }};
    }
    let a = apply!(original);
    let b = apply!(adapted);
    assert_eq!(a, b);
    let mut removed = vec![true; n + 1];
    let mut last = Value::Null;
    for l in a.0.lines() {
        last = serde_json::from_str(l).unwrap();
        removed[last["ms"].as_u64().unwrap() as usize] = false;
    }
    let gone = removed
        .iter()
        .enumerate()
        .filter_map(|(i, b)| b.then_some(i))
        .collect::<Vec<_>>();
    println!(
        "{}",
        json!(["ledger", n, step, stored, existing, incoming, a.1, gone, last["id"]])
    );
}

fn main() {
    env::remove_var("EXACT3_FEEDBACK_SESSION");
    env::remove_var("EXPO_FEEDBACK_RUN_ID");
    let root = env::current_dir().unwrap().join("ledger");
    fs::create_dir_all(&root).unwrap();
    env::set_var("GIT_CEILING_DIRECTORIES", root.parent().unwrap());
    let times = [
        0,
        1,
        59,
        60,
        3599,
        3600,
        86399,
        86400,
        5097600,
        68169600,
        946684800,
        951782400,
        1582934400,
        1609459199,
        1709251200,
        4107542400,
        253402300799,
        253402300800,
        1 << 48,
        u64::MAX,
    ];
    if let Some(variant) = env::args().nth(1) {
        if env::args().nth(2).is_some() {
            let input = json!({"id":"r-012","ts":"","epoch":0,"source":"cli","component":"exact3","verb":"check","exit":0,"ms":0});
            let path = original::session_dir(&root, "timing");
            fs::create_dir_all(&path).unwrap();
            fs::write(
                path.join("telemetry.jsonl"),
                format!("{}\n", input).repeat(500),
            )
            .unwrap();
            fs::write(path.join("telemetry.seq"), "500").unwrap();
            let mut elapsed = 0;
            for _ in 0..12 {
                macro_rules! append {
                    ($provider:ident) => {{
                        let line = serde_json::from_value(input.clone()).unwrap();
                        let start = std::time::Instant::now();
                        $provider::append_cli_telemetry(&root, "timing", line).unwrap();
                        elapsed += start.elapsed().as_nanos();
                    }};
                }
                if variant == "k" {
                    append!(adapted)
                } else {
                    append!(original)
                }
            }
            let bytes = fs::read(path.join("telemetry.jsonl")).unwrap();
            assert_eq!(fs::read(path.join("telemetry.seq")).unwrap(), b"512");
            println!(
                "{} {}",
                elapsed,
                bytes.iter().map(|v| *v as u64).sum::<u64>()
            );
            return;
        }
        let start = std::time::Instant::now();
        let mut total = 0;
        for _ in 0..1000 {
            for t in times {
                total += std::hint::black_box(if variant == "k" {
                    adapted::format_utc_rfc3339(t)
                } else {
                    original::format_utc_rfc3339(t)
                })
                .len();
            }
        }
        println!("{} {total}", start.elapsed().as_nanos());
        return;
    }
    for t in times {
        let a = original::format_utc_rfc3339(t);
        assert_eq!(a, adapted::format_utc_rfc3339(t));
        println!("{}", json!(["utc", t, a]));
    }
    for i in 0..100000u64 {
        let t = i.wrapping_mul(0x9e3779b97f4a7c15);
        assert_eq!(
            original::format_utc_rfc3339(t),
            adapted::format_utc_rfc3339(t)
        );
    }
    for s in [
        "",
        "a",
        "ABC-def_01",
        "ß",
        "/",
        "..",
        "a.b",
        " x",
        "y\0",
        "_",
        "-",
        "0",
        "Z",
        "z",
        &"0".repeat(64),
        &"x".repeat(65),
    ] {
        let ok = original::is_safe_session_id(s);
        assert_eq!(ok, adapted::is_safe_session_id(s));
        println!("{}", json!(["safe", s, ok]));
    }
    for (n, step, stored, first, ok) in [
        (0, 0, "", "", false),
        (1, 0, " 42 ", "r-7", false),
        (2, 0, "9", "r-+801", false),
        (3, 0, "+77", "r-x", true),
        (1, 0, "-8", "n-999", false),
        (4, 1, "18446744073709551616", "r-18446744073709551616", true),
        (1, 0, "18446744073709551614", "", false),
        (1, 1, "", "r-18446744073709551615", false),
        (499, 1, "", "", true),
        (500, 0, "", "", true),
        (500, 0, "", "", false),
        (503, 2, "  555\n", "r-9999", false),
        (505, 502, "", "", false),
        (600, 7, "", "", true),
    ] {
        ledger(&root, n, step, stored, first, ok);
    }
    let note = json!({"id":"n-123","ts":"","component":"exact3","kind":"need","summary":"example"});
    for first in [
        "n-9",
        "n-+7",
        "n-042",
        "r-7",
        "n-",
        "n- 1",
        "n-٩",
        "n-18446744073709551616",
    ] {
        let mut item = note.clone();
        item["id"] = json!(first);
        macro_rules! append {
            ($provider:ident) => {{
                let dir = $provider::session_dir(&root, "notes");
                fs::create_dir_all(&dir).unwrap();
                fs::write(dir.join("notes.jsonl"), format!("{}\nbroken\n", item)).unwrap();
                $provider::append_note(
                    &root,
                    "notes",
                    serde_json::from_value(note.clone()).unwrap(),
                )
                .unwrap()
                .id
            }};
        }
        let a = append!(original);
        assert_eq!(a, append!(adapted));
        println!("{}", json!(["note", first, a]));
    }
    for explicit in [false, true] {
        for (sealed, last) in [(false, 0), (false, 1), (false, u64::MAX), (true, 0)] {
            macro_rules! resume{
                ($provider:ident)=>{{
                    let path=root.join(stringify!($provider));
                    let m=json!({"sessionId":"testing","startedAt":"x","startedEpoch":1,"lastActivityEpoch":last,"sealed":sealed});
                    $provider::save_session_meta(&path,&serde_json::from_value(m).unwrap()).unwrap();
                    fs::write($provider::feedback_root(&path).join("active-session")," testing \n").unwrap();
                    if explicit{env::set_var("EXACT3_FEEDBACK_SESSION","testing")}else{env::remove_var("EXACT3_FEEDBACK_SESSION")}
                    let v=$provider::resolve_or_create_active_session(&path,Some("fresh".into())).unwrap();
                    (v.cohort_project_id.is_some(),v.last_activity_epoch==last)
                }}
            }
            let a = resume!(original);
            assert_eq!(a, resume!(adapted));
            println!("{}", json!(["resume", explicit, sealed, last, a.0, a.1]));
        }
    }
}
