#![allow(dead_code)]
mod k {
    include!("abi/manual.rs");
}
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
};
include!("sent_decl.rs");
#[derive(Default)]
struct Host {
    raw: Option<String>,
    mode: u32,
    events: Vec<Value>,
}
thread_local! {static HOST:RefCell<Host>=RefCell::new(Host::default());}
fn event(v: Value) -> u32 {
    HOST.with(|h| {
        let mut h = h.borrow_mut();
        h.events.push(v);
        h.mode
    })
}
fn feedback_root(_: &Path) -> PathBuf {
    "synthetic".into()
}
mod fs {
    use super::*;
    pub fn read_to_string(path: &Path) -> std::io::Result<String> {
        if event(json!(["read", path])) == 1 {
            return Err(std::io::Error::other("read failed"));
        }
        HOST.with(|h| {
            h.borrow()
                .raw
                .clone()
                .ok_or_else(|| std::io::ErrorKind::NotFound.into())
        })
    }
}
fn with_file_lock<T>(p: &Path, f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    if event(json!(["lock", p])) == 2 {
        return Err("lock failed".into());
    }
    let result = f();
    event(json!(["unlock"]));
    result
}
fn write_atomic(p: &Path, b: &[u8]) -> Result<(), String> {
    if event(json!(["write", p, std::str::from_utf8(b).unwrap()])) == 4 {
        Err("write failed".into())
    } else {
        Ok(())
    }
}
fn row(i: usize) -> SentReceipt {
    SentReceipt {
        id: format!("d-{i}"),
        delete_token: "demo".into(),
        session_id: "s".into(),
        sent_at: "\nβ".into(),
        endpoint: "https://example.invalid".into(),
    }
}
macro_rules! calls {
    () => {
        pub fn run(edit: bool) -> Value {
            if !edit {
                return json!(read_sent_receipts(Path::new("synthetic/sent.json")));
            }
            json!(update_sent_receipts(Path::new("."), |v| {
                if event(json!(["edit", v])) == 3 {
                    return Err("callback failed".into());
                }
                v.push(row(v.len()));
                Ok(v.len())
            }))
        }
    };
}
mod old {
    use super::*;
    include!("orig_sent.rs");
    calls!();
}
mod new {
    use super::*;
    include!("ad_sent.rs");
    calls!();
    pub fn packet(v: &[SentReceipt]) -> String {
        sent_packet(v).iter().map(|v| format!("{v:02x}")).collect()
    }
    pub fn round(s: &str) -> Vec<u8> {
        encode_sent(&decode_sent(s).unwrap())
    }
}
fn pair(s: Option<&str>, mode: u32, edit: bool, f: fn(bool) -> Value) -> Value {
    HOST.with(|v| {
        *v.borrow_mut() = Host {
            raw: s.map(str::to_owned),
            mode,
            events: vec![],
        }
    });
    let res = f(edit);
    HOST.with(|v| json!([res, v.borrow().events]))
}
fn main() {
    if let Some(arg) = std::env::args().nth(1) {
        let input = serde_json::to_string(&((0..32).map(row).collect::<Vec<_>>())).unwrap();
        let f: fn(&str) -> Vec<u8> = if arg == "k" {
            new::round
        } else {
            |s| {
                serde_json::to_vec_pretty(&serde_json::from_str::<Vec<SentReceipt>>(s).unwrap())
                    .unwrap()
            }
        };
        let mut n = 0;
        let start = std::time::Instant::now();
        for _ in 0..500 {
            n += std::hint::black_box(f(&input)).len()
        }
        println!("{} {n}", start.elapsed().as_nanos());
        return;
    }
    let single = serde_json::to_string(&[row(0)]).unwrap();
    let many = serde_json::to_string_pretty(&(0..4).map(row).collect::<Vec<_>>()).unwrap();
    let extra = single.replace(
        "\"id\":",
        r#""unrecognizedKey":[{},null,{"ν":44}],"\u0069d":"#,
    );
    let mut inputs = vec!["[]".to_owned(), single.clone(), many, extra];
    for s in [
        r#"[["","","","",""]]"#,
        r#"[["i","b","c","d","e","f"]]"#,
        r#"[["i","d"]]"#,
        "[{}]",
        "[[]]",
        "[null]",
        "null",
        "[",
        "]",
        "{}",
        "[] true",
        " [  ]\t",
        "[,]",
        "[1]",
        "",
        r#"[{"id":0}]"#,
        r#"[{"id":"x","id":"d"}]"#,
    ] {
        inputs.push(s.into())
    }
    for k in ["id", "deleteToken", "sessionId", "sentAt", "endpoint"] {
        inputs.push(single.replace(
            &format!("\"{k}\":"),
            &format!("\"{k}\":\"duplicate\",\"{k}\":"),
        ));
        inputs.push(single.replace(k, "other"));
        inputs.push(single.replace(&format!("\"{k}\":"), &format!("\"{k}\":false,\"q\":")));
    }
    for (i, s) in inputs.iter().enumerate() {
        let rust = serde_json::from_str::<Vec<SentReceipt>>(s);
        let mut packet = None;
        let mut pretty = None;
        if let Ok(rows) = rust {
            packet = Some(new::packet(&rows));
            let bytes = serde_json::to_string_pretty(&rows).unwrap();
            assert_eq!(new::round(s), bytes.as_bytes());
            pretty = Some(bytes)
        }
        for edit in [false, true] {
            let a = pair(Some(s), 0, edit, old::run);
            assert_eq!(a, pair(Some(s), 0, edit, new::run), "{s}");
            println!("{}", json!([i, edit, 0, s, packet, pretty, a]))
        }
    }
    for s in [None, Some(single.as_str())] {
        for mode in 0..=4 {
            for edit in [true, false] {
                let a = pair(s, mode, edit, old::run);
                assert_eq!(a, pair(s, mode, edit, new::run));
                println!("{}", json!([null, edit, mode, s, null, null, a]));
            }
        }
    }
}
