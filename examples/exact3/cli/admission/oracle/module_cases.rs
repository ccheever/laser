#![allow(dead_code, unused_imports)]
mod module;
#[cfg(typed)]
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
#[cfg(typed)]
mod parse;
use exact_op::{Arg, Request};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::{symlink, PermissionsExt},
    path::Path,
};

fn request(cwd: &Path, target: &str, name: &str, receipt: Option<&str>) -> Request {
    Request {
        verb: "module",
        host: None,
        target: Some(target.into()),
        argv: vec!["exact".into(), "module".into(), target.into(), name.into()],
        flags: Default::default(),
        args: [
            ("app", None),
            ("name", Some(Arg::String(name.into()))),
            ("receipt", receipt.map(|s| Arg::String(s.into()))),
        ]
        .into(),
        cwd: cwd.into(),
    }
}

fn snapshot(root: &Path, dir: &Path, out: &mut BTreeMap<String, Value>) {
    for e in fs::read_dir(dir).unwrap() {
        let e = e.unwrap();
        let p = e.path();
        let name = p.strip_prefix(root).unwrap().display().to_string();
        let ty = e.file_type().unwrap();
        let value = if ty.is_dir() {
            snapshot(root, &p, out);
            json!("dir")
        } else if ty.is_symlink() {
            json!(["link", fs::read_link(&p).unwrap()])
        } else {
            json!([
                fs::metadata(&p).unwrap().permissions().mode() & 0o777,
                fs::read_to_string(&p).unwrap()
            ])
        };
        out.insert(name, value);
    }
}

fn compare(
    cwd: &Path,
    mode: &str,
    name: &str,
    receipt: Option<&str>,
    manifest: Option<&str>,
    setup: &str,
) {
    fs::create_dir(cwd).unwrap();
    let path = cwd.join("app.json");
    if let Some(raw) = manifest {
        fs::write(&path, raw).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    }
    match setup {
        "manifest-dir" => fs::create_dir(&path).unwrap(),
        "manifest-link" => {
            fs::write(cwd.join("other"), "{}").unwrap();
            symlink("other", &path).unwrap();
        }
        "modules-file" => fs::write(cwd.join("modules"), "contents").unwrap(),
        "modules-link" => {
            fs::create_dir(cwd.join("other")).unwrap();
            symlink("other", cwd.join("modules")).unwrap();
        }
        "exists" => {
            fs::create_dir_all(cwd.join("modules/barcode")).unwrap();
            fs::write(cwd.join("modules/barcode/module.contract"), "authored").unwrap();
        }
        "provider" => {
            let starter = module::run(&request(cwd, "new", "barcode", None));
            assert!(starter.findings.is_empty());
            fs::write(cwd.join("app.contract"),"use read from \"local/barcode\"\ncomponent App:\n  mutation answer as shape string\n  action start:\n    send answer = read()\n  view:\n    button \"Start\" press=start\n").unwrap();
        }
        "inspect" | "receipt" => {
            fs::write(
                cwd.join("app.contract"),
                "component App:\n  view:\n    text \"Dropped\"\n",
            )
            .unwrap();
            if setup == "receipt" {
                fs::write(cwd.join("existing"), "original").unwrap();
            }
        }
        "" => {}
        _ => unreachable!(),
    }
    let req = request(cwd, mode, name, receipt);
    let out = module::run(&req);
    let mut tree = BTreeMap::new();
    snapshot(cwd, cwd, &mut tree);
    let all = json!([out.result, out.text, out.findings, out.next, out.artifacts]);
    println!(
        "{}",
        json!([[mode, name, receipt, manifest, setup], all, tree])
    );
    fs::remove_dir_all(cwd).unwrap();
}

fn main() {
    let dir = Path::new("app");
    if let Some(task) = std::env::args().nth(1) {
        let mut duration = std::time::Duration::ZERO;
        for _ in 0..8 {
            fs::create_dir(dir).unwrap();
            fs::write(
                dir.join("app.json"),
                r#"{"app":{"id":"app.shop","name":"Shop"}}"#,
            )
            .unwrap();
            fs::write(
                dir.join("app.contract"),
                "component App:\n  view:\n    text \"Dropped\"\n",
            )
            .unwrap();
            let req = if task == "create" {
                request(dir, "new", "barcode", None)
            } else {
                request(dir, "inspect", "ios", Some("receipt.json"))
            };
            let start = std::time::Instant::now();
            let out = std::hint::black_box(module::run(&req));
            duration += start.elapsed();
            assert!(out.findings.is_empty());
            if task == "create" {
                assert_eq!(out.result["package"], "local/barcode");
                assert!(dir.join("modules/barcode/android/Barcode.kt").is_file());
            } else {
                let receipt: Value =
                    serde_json::from_slice(&fs::read(dir.join("receipt.json")).unwrap()).unwrap();
                assert_eq!(receipt, out.result["surface"]);
            }
            fs::remove_dir_all(dir).unwrap();
        }
        println!("{} 8", duration.as_nanos());
        return;
    }
    for name in [
        "barcode",
        "shop-carry",
        "as",
        "class",
        "return",
        "new1-z2",
        "a",
        "url-xl-t7",
        "-dash",
        "a-2",
        "a-",
        "../outside",
        "Banana",
        "a--b",
        "💡",
        "invalid\n",
        "",
        "two words",
    ] {
        compare(dir, "new", name, None, Some("{}"), "");
    }
    for raw in [
        r#"["@exact/clipboard"]"#,
        r#"{"@exact/clipboard":{}}"#,
        "null",
        "[]",
        "{}",
        "true",
        "123",
        r#""hello""#,
        r#"{"local/barcode":null}"#,
        r#"["local/barcode"]"#,
        r#"["local\u002fbarcode"]"#,
        r#"[["local/barcode"],1,false,{"local/barcode":null}]"#,
        r#"{"z":"x","a":"y"}"#,
    ] {
        compare(
            dir,
            "new",
            "barcode",
            None,
            Some(&format!(r#"{{"name":"Shop","packages":{raw}}}"#)),
            "",
        );
    }
    for raw in [
        r#"{"name":"Shop"}"#,
        r#"{"a":null,"p\u0061ckages":["a"],"x":3}"#,
        r#"{"packages":["local/barcode"],"packages":null}"#,
        r#"{"packages":{},"name":"彩","z":[true,1e20]}"#,
        r#"{"n":-0.0,"x":2.5}"#,
        "\n\t{ } ",
        "",
        "null",
        "[]",
        "0",
        r#""object""#,
        "{",
        "{}x",
    ] {
        compare(dir, "new", "barcode", None, Some(raw), "");
    }
    for setup in ["manifest-dir", "manifest-link", ""] {
        compare(dir, "new", "barcode", None, None, setup);
    }
    for setup in ["modules-file", "modules-link", "exists"] {
        compare(dir, "new", "barcode", None, Some("{}"), setup);
    }
    compare(dir, "new", "barcode", Some("x"), Some("{}"), "");
    compare(dir, "other", "barcode", None, Some("{}"), "");
    for host in ["windows", "web", "android", "ios", "macos", "x\\\"", "💡"] {
        for file in [None, Some("receipt.json")] {
            compare(
                dir,
                "inspect",
                host,
                file,
                Some(r#"{"app":{"id":"app.shop","name":"Shop"}}"#),
                "inspect",
            );
        }
    }
    compare(
        dir,
        "inspect",
        "ios",
        Some("existing"),
        Some(r#"{"app":{"id":"app.shop","name":"Shop"}}"#),
        "receipt",
    );

    for host in ["ios", "macos", "android", "web"] {
        let base = r#"{"app":{"id":"app.shop","name":"Shop"}}"#;
        compare(dir, "inspect", host, None, Some(base), "provider");
        compare(
            dir,
            "inspect",
            host,
            Some("candidate.json"),
            Some(base),
            "provider",
        );
    }
    compare(
        dir,
        "inspect",
        "ios",
        None,
        Some(
            r#"{"app":{"id":"app.shop","name":"Shop"},"link":["local/foo","@other","local/foo"]}"#,
        ),
        "inspect",
    );
    compare(
        dir,
        "inspect",
        "ios",
        Some("/"),
        Some(r#"{"app":{"id":"app.shop","name":"Shop"}}"#),
        "inspect",
    );

    compare(
        dir,
        "inspect",
        "ios",
        Some("linked.json"),
        Some(r#"{"app":{"id":"app.shop","name":"Shop"},"link":["local/barcode"]}"#),
        "provider",
    );
}
