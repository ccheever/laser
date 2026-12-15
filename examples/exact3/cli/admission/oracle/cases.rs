#![allow(dead_code)]
use exact_op::Request;
use serde_json::{json, Value};
use std::{fs, os::unix::fs::PermissionsExt, path::Path};
#[cfg(typed)]
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
mod fmt;
#[cfg(typed)]
mod parse;

fn request(name: Option<&str>, flags: u8) -> Request {
    Request {
        verb: "fmt",
        argv: vec!["exact".into(), "fmt".into()],
        host: None,
        target: name.map(str::to_owned),
        flags: [
            ("check", flags & 1 != 0),
            ("stdout", flags & 2 != 0),
            ("canonical", flags & 4 != 0),
        ]
        .into(),
        args: Default::default(),
        cwd: "work".into(),
    }
}

fn invoke(name: Option<&str>, src: Option<&str>, flags: u8) -> Value {
    let r = request(name, flags);
    let target = name.unwrap_or("app.contract");
    let path = r.cwd.join(target);
    fs::create_dir(&r.cwd).unwrap();
    let mut info = [0; 9];
    for (i, b) in [
        name.is_some(),
        flags & 4 != 0,
        flags & 1 != 0,
        flags & 2 != 0,
    ]
    .into_iter()
    .enumerate()
    {
        info[i + 1] = u32::from(b);
    }
    let (mut formatted, mut id, mut detail, mut display, mut file) = (
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
    );
    if let Some(s) = src {
        fs::write(&path, s).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        match contract::format_source_at(&path, s, flags & 4 != 0, |_| Ok(())) {
            Ok(out) => {
                formatted = out;
                info[0] = 2;
            }
            Err(e) => {
                display = e.to_string();
                info[0] = 3;
                info[5] = u32::from(e.file.is_some());
                info[6] = e.span.line;
                info[7] = e.span.col;
                info[8] = e.span.end_col;
                id = e.id;
                detail = e.message;
                if let Some(f) = e.file {
                    file = f.display().to_string();
                }
            }
        }
    } else {
        info[0] = 4;
        detail = fs::read_to_string(&path).unwrap_err().to_string();
    }
    let out = fmt::run(&r);
    let after = fs::read_to_string(&path).ok();
    if src.is_some() {
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o640
        );
    }
    assert_eq!(
        fs::read_dir(&r.cwd).unwrap().count(),
        usize::from(src.is_some())
    );
    fs::remove_dir_all(&r.cwd).unwrap();
    json!([
        [
            target,
            src.unwrap_or_default(),
            formatted,
            id,
            detail,
            display,
            path,
            file,
            info
        ],
        [
            out.result,
            out.text,
            out.findings,
            out.next,
            out.artifacts,
            after
        ]
    ])
}

fn timing(task: &str) {
    let r = request(None, if task == "check" { 1 } else { 0 });
    let path = r.cwd.join("app.contract");
    fs::create_dir(&r.cwd).unwrap();
    let s = "type A = {x: string}\r\n";
    let count = if task == "check" { 128 } else { 8 };
    let mut elapsed = 0;
    for _ in 0..count {
        fs::write(&path, s).unwrap();
        let start = std::time::Instant::now();
        let out = std::hint::black_box(fmt::run(&r));
        elapsed += start.elapsed().as_nanos();
        assert_eq!(out.result["changed"], true);
        if task == "check" {
            assert_eq!(out.findings[0].id, "fmt.unformatted");
        } else {
            assert_ne!(fs::read_to_string(&path).unwrap(), s);
        }
    }
    fs::remove_dir_all(&r.cwd).unwrap();
    println!("{elapsed} {count}");
}

fn main() {
    if let Some(task) = std::env::args().nth(1) {
        return timing(&task);
    }
    for src in [
        None,
        Some(""),
        Some("\n\n"),
        Some("component Example\n  view\n    text \"hi\"\n"),
        Some("component Example:\n  view:\n    text \"hi\"\n\n\n"),
        Some("component Example:\n  view:\n    text \"hi\"\n"),
        Some("type A = { x: number, }\n"),
        Some("component café:\n  view:\n    text 🐱\n"),
        Some("component X:\n  view:\n    text \"你好\"\n"),
        Some("!\n"),
        Some("// Header.\n\n\n"),
        Some("type A = {x: string}\r\n"),
    ] {
        for flags in 0..8 {
            let name = if flags % 3 == 0 {
                None
            } else {
                Some("s \"è\".contract")
            };
            println!("{}", invoke(name, src, flags));
        }
    }
}
