#![allow(dead_code, unused_imports)]
mod check;
mod check_admit;
#[cfg(typed)]
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
#[cfg(typed)]
mod parse;
use exact_op::Request;
use serde_json::json;
use std::{fs, path::Path};
fn main() {
    let cwd = Path::new("admission");
    fs::create_dir(cwd).unwrap();
    let authored = include_str!("authored.rs");
    let example = |name: &str| {
        authored
            .split_once(name)
            .unwrap()
            .1
            .split_once("let source = r#\"")
            .unwrap()
            .1
            .split_once("\"#;")
            .unwrap()
            .0
    };
    if std::env::args().nth(1).as_deref() == Some("locations") {
        fs::write(
            cwd.join("app.contract"),
            example("fn conditional_root_drawing"),
        )
        .unwrap();
        check_admit::time_admit(cwd);
        fs::remove_dir_all(cwd).unwrap();
        return;
    }
    for (name, hosts) in [
        (
            "fn check_pairs_unsupported_bindings",
            &["ios", "macos", "android"][..],
        ),
        ("fn conditional_root_drawing", &["ios"][..]),
    ] {
        fs::write(cwd.join("app.contract"), example(name)).unwrap();
        for &host in hosts {
            let req = Request {
                verb: "check",
                host: Some(host),
                target: None,
                argv: vec!["exact".into(), "check".into(), host.into()],
                flags: [
                    ("overlays-stdin", false),
                    ("stdin", false),
                    ("grammar-textmate", false),
                    ("grammar-treesitter", false),
                    ("strict", false),
                ]
                .into(),
                args: [("stdin-as", None)].into(),
                cwd: cwd.into(),
            };
            let out = check::run(&req);
            assert!(!out.findings.is_empty());
            let all = json!([out.result, out.text, out.findings, out.next, out.artifacts]);
            println!(
                "{}",
                json!([
                    "authored",
                    name,
                    host,
                    exact_diag::revision(&serde_json::to_vec(&all).unwrap())
                ])
            );
        }
    }
    let mut keys = vec![
        "?",
        "style.field_sizing",
        "style.control_size",
        "prop.wakelock",
        "prop.orientationlock",
    ];
    keys.extend(include_str!("list_keys").lines());
    check_admit::probe_admit(cwd, &keys);
    fs::remove_dir_all(cwd).unwrap();
}
