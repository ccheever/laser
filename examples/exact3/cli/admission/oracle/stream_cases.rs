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
use exact_op::{Arg, Request};
use serde_json::{json, Value};
use std::{fs, os::unix::fs::symlink, path::Path};
fn main() {
    let cwd = Path::new("editor");
    fs::create_dir(cwd).unwrap();
    fs::write(
        cwd.join("a.contract"),
        "component Example\n  view\n    text \"hi\"\n",
    )
    .unwrap();
    symlink("a.contract", cwd.join("via.contract")).unwrap();
    if let Some(task) = std::env::args().nth(1) {
        check::time_input(cwd, &task);
        fs::remove_dir_all(cwd).unwrap();
        return;
    }
    for (host, bits) in [
        (None, 0),
        (None, 32),
        (None, 48),
        (Some("web"), 32),
        (Some("ios"), 32),
        (Some("web"), 1),
        (Some("web"), 3),
        (Some("web"), 5),
        (Some("android"), 1),
        (Some("web"), 9),
        (Some("web"), 17),
        (Some("web"), 2),
        (None, 2),
        (None, 18),
        (None, 4),
        (None, 8),
        (None, 12),
    ] {
        let req = Request {
            verb: "check",
            host,
            target: (bits & 32 != 0).then(|| "a.contract".into()),
            argv: vec!["exact".into(), "check".into()],
            flags: [
                ("overlays-stdin", bits & 1 != 0),
                ("stdin", bits & 2 != 0),
                ("grammar-textmate", bits & 4 != 0),
                ("grammar-treesitter", bits & 8 != 0),
                ("strict", false),
            ]
            .into(),
            args: [(
                "stdin-as",
                (bits & 16 != 0).then(|| Arg::String("alias.contract".into())),
            )]
            .into(),
            cwd: cwd.into(),
        };
        let out = check::run(&req);
        let all = json!([out.result, out.text, out.findings, out.next, out.artifacts]);
        println!(
            "{}",
            json!([
                "handler",
                host,
                bits,
                exact_diag::revision(&serde_json::to_vec(&all).unwrap())
            ])
        );
    }
    check::probe(cwd);
    fs::remove_dir_all(cwd).unwrap();
}
