#![allow(dead_code, unused_imports)]
use exact_cli::parse::CommandLine;
use exact_op::Request;
use serde_json::{json, Value};
use std::{fs, os::unix::fs::symlink, path::Path};
#[cfg(typed)]
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
mod fix;
#[cfg(typed)]
mod parse;
include!("target.rs");

fn invoke(bytes: Option<&[u8]>, dry: bool) -> Value {
    let cwd = Path::new("order-fixture");
    fs::create_dir(cwd).unwrap();
    for name in ["a", "b"] {
        fs::write(cwd.join(name), b"abc").unwrap();
    }
    symlink("a", cwd.join("via")).unwrap();
    if let Some(data) = bytes {
        fs::write(cwd.join("records"), data).unwrap();
    }
    let r = Request {
        verb: "fix",
        host: None,
        target: Some("records".into()),
        argv: ["exact", "fix", "records"].map(str::to_owned).to_vec(),
        flags: [("dry-run", dry)].into(),
        args: Default::default(),
        cwd: cwd.to_owned(),
    };
    let out = fix::run(&r);
    let result = json!([
        out.result,
        out.text,
        out.findings,
        out.next,
        out.artifacts,
        fs::read(cwd.join("a")).unwrap(),
        fs::read(cwd.join("b")).unwrap()
    ]);
    fs::remove_dir_all(cwd).unwrap();
    result
}
fn measure(task: &str) {
    let root = Path::new("order-fixture");
    fs::create_dir(root).unwrap();
    symlink("a", root.join("via")).unwrap();
    let mut data = serde_json::from_str::<Value>(include_str!("schedule.json")).unwrap();
    let roots = data[0].as_array_mut().unwrap().pop().unwrap()[0].take();
    let mut body =
        serde_json::to_vec(&json!({"findings":roots,"receipt":{"argv":["exact","check"]}}))
            .unwrap();
    let count = match task {
        "limit" => {
            body.clear();
            body.extend(b"[]");
            body.resize(16 * 1024 * 1024, b' ');
            2
        }
        "bad-input" => {
            body.push(b'!');
            32
        }
        "invalid-record" => {
            body = b"[false]".to_vec();
            32
        }
        "duplicate" => {
            let mut v: Value = serde_json::from_slice(&body).unwrap();
            let records = v["findings"].take();
            let encoded = serde_json::to_string(&records).unwrap();
            assert!(encoded.starts_with("[{"));
            body = encoded.replacen("[{", r#"[{"id":false,"#, 1).into_bytes();
            4
        }
        "handler" => 4,
        _ => unreachable!(),
    };
    fs::write(root.join("records"), &body).unwrap();
    let r = Request {
        verb: "fix",
        host: None,
        target: Some("records".into()),
        argv: ["exact", "fix", "records"].map(str::to_owned).to_vec(),
        flags: [("dry-run", false)].into(),
        args: Default::default(),
        cwd: root.to_owned(),
    };
    let mut elapsed = 0;
    for _ in 0..count {
        for name in ["a", "b"] {
            fs::write(root.join(name), b"abc").unwrap()
        }
        let start = std::time::Instant::now();
        let v = std::hint::black_box(fix::run(&r));
        elapsed += start.elapsed().as_nanos();
        if matches!(task, "bad-input" | "invalid-record") {
            assert_eq!(v.findings[0].id, "fix.records-malformed");
            assert!(v.result.is_null());
        }
        let applied = matches!(task, "handler" | "duplicate");
        assert_eq!(
            fs::read(root.join("a")).unwrap(),
            if applied { b"FbH" } else { b"abc" }
        );
        assert_eq!(
            fs::read(root.join("b")).unwrap(),
            if applied { b"aGc" } else { b"abc" }
        );
        assert_eq!(fs::read_dir(root).unwrap().count(), 4);
        if task == "limit" {
            assert!(v.findings.is_empty());
        }
    }
    fs::remove_dir_all(root).unwrap();
    println!("{elapsed} {count}");
}

fn main() {
    if let Some(task) = std::env::args().nth(1) {
        return measure(&task);
    }

    let mut rows = vec![invoke(None, false)];
    for line in include_str!("record-cases.jsonl").lines() {
        let (bytes, _): (Vec<u8>, Value) = serde_json::from_str(line).unwrap();
        rows.push(invoke(Some(&bytes), false));
    }
    let inputs: Value = serde_json::from_str(include_str!("schedule.json")).unwrap();
    for v in inputs[0].as_array().unwrap() {
        let dry = v[1].as_bool().unwrap();
        let data = &v[0];
        rows.push(invoke(Some(&serde_json::to_vec(data).unwrap()), dry));
        let envelope = json!({"receipt":{"argv":["exact","check"]},"findings":data});
        rows.push(invoke(Some(&serde_json::to_vec(&envelope).unwrap()), dry));
    }
    let mut bytes = b"[]".to_vec();
    bytes.resize(16 * 1024 * 1024, b' ');
    rows.push(invoke(Some(&bytes), true));
    bytes.push(b' ');
    rows.push(invoke(Some(&bytes), true));
    println!("{}", serde_json::to_string(&rows).unwrap());
}
