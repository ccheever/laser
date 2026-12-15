#![allow(dead_code, unused_imports)]
use exact_diag::Diagnostic;
use exact_op::{Outcome, Request};
use serde_json::json;
use std::{
    fs,
    hint::black_box,
    path::{Path, PathBuf},
};
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
mod parse;
use crate::{bridge::library as k, parse::Reader};
include!("migrate.rs");

fn cases() -> Vec<Request> {
    let root = Path::new("migration-input");
    fs::create_dir_all(root).unwrap();
    for name in [
        "plain", "rewrite", "bad", "mixed", "utf", "broken", "deep", "extra",
    ] {
        fs::create_dir_all(root.join(name)).unwrap();
    }
    let old="fn label(s: string) -> string = match s.trim() { case \"a\" => \"one\", else => \"other\" }\n";
    let clean = old.replace("else =>", "case _ =>");
    let bad = old.replace("\"other\"", ")");
    for (path, src) in [
        ("plain/app.contract", clean.as_str()),
        ("rewrite/change.contract", old),
        ("bad/b.contract", bad.as_str()),
        ("mixed/a.contract", &clean),
        ("mixed/c.contract", old),
        ("mixed/λ.contract", &bad),
        ("mixed/app.json", "{"),
        ("broken/app.json", "{\"id\":2,\"name\":null}"),
        ("a.txt", "ignored"),
        ("extra/app.json", "[]"),
        ("utf/first.contract", old),
    ] {
        fs::write(root.join(path), src).unwrap()
    }
    fs::write(root.join("utf/z.contract"), [0xff]).unwrap();
    let mut deep = root.join("deep");
    for _ in 0..130 {
        deep.push("d")
    }
    fs::create_dir_all(&deep).unwrap();
    fs::write(deep.join("old.contract"), old).unwrap();
    let mut cases = vec![];
    for name in [
        None,
        Some("plain"),
        Some("rewrite"),
        Some("bad"),
        Some("mixed"),
        Some("utf"),
        Some("broken"),
        Some("deep"),
        Some("extra"),
        Some("missing"),
        Some("a.txt"),
        Some("quote\"λ"),
    ] {
        for (inventory, prior) in [(false, false), (true, false), (true, true), (false, true)] {
            cases.push(Request {
                verb: "migrate",
                host: None,
                target: name.map(str::to_owned),
                argv: vec![],
                flags: [("from-exact2", prior), ("stability-inventory", inventory)].into(),
                args: Default::default(),
                cwd: if name.is_none() {
                    root.join("plain")
                } else {
                    root.to_owned()
                },
            });
        }
    }
    cases
}
fn main() {
    let op = exact_cli::grammar()
        .ops
        .iter()
        .find(|o| o.verb == "migrate")
        .unwrap();
    let cases = cases();
    if let Some(task) = std::env::args().nth(1) {
        let typed = std::env::args().nth(2).unwrap() == "adapter";
        let mut n = 0;
        let start = std::time::Instant::now();
        for _ in 0..if task == "walk" { 4 } else { 64 } {
            for r in &cases {
                if (task == "walk") != (!r.flag("stability-inventory") && r.flag("from-exact2")) {
                    continue;
                }
                black_box(if typed {
                    migrate(black_box(r))
                } else {
                    (op.handler)(black_box(r))
                });
                n += 1;
            }
        }
        println!("{} {n}", start.elapsed().as_nanos());
        return;
    }
    for (i, r) in cases.into_iter().enumerate() {
        let reference = (op.handler)(&r);
        let mut steps = vec![];
        let actual = migration_driver(&r, |s, reply, listed, cut, file, source, data, op| {
            steps.push(json!([s, reply, listed, cut, file, source, data, op]))
        });
        assert_eq!(
            (
                &reference.result,
                &reference.text,
                &reference.findings,
                &reference.next,
                &reference.artifacts
            ),
            (
                &actual.result,
                &actual.text,
                &actual.findings,
                &actual.next,
                &actual.artifacts
            ),
            "{i}"
        );
        let root = r.cwd.join(r.target.as_deref().unwrap_or("."));
        println!(
            "{}",
            json!([
                r.flag("stability-inventory"),
                r.flag("from-exact2"),
                root,
                steps,
                reference.result,
                reference.text,
                reference.findings
            ])
        )
    }
}
