#![allow(dead_code, unused_imports)]
use exact_cli::{grammar, operation, parse::parse as parse_line};
use exact_op::{Arg, Outcome, Request};
use std::{env, fs};
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
mod parse;
mod update;

fn compare(handler: exact_op::Handler, r: &Request) {
    let expected = handler(r);
    let actual = update::run(r);
    assert_eq!(
        (
            expected.result,
            expected.text,
            expected.findings,
            expected.next,
            expected.artifacts
        ),
        (
            actual.result,
            actual.text,
            actual.findings,
            actual.next,
            actual.artifacts
        ),
        "{r:?}"
    );
}
fn main() {
    let root = env::current_dir().unwrap().join("empty");
    fs::create_dir(&root).unwrap();
    for key in [
        "EXACT_TOOLCHAIN_TRUST_ROOT",
        "EXACT_TOOLCHAIN_ORIGIN",
        "EXACT_TOOLCHAIN_AIRGAPPED_ORIGIN",
    ] {
        env::remove_var(key);
    }
    let lines = [
        "update --releases --json",
        "update --check --all-pages --json",
        "update --check --trust-root root.1.txt --json",
        "update --check --releases --json",
    ];
    for (i, line) in lines.iter().enumerate() {
        if i == 2 {
            fs::write(root.join("root.1.txt"), "placeholder").unwrap();
        }
        if i == 3 {
            let origin = root.join("origin");
            fs::create_dir(&origin).unwrap();
            env::set_var("EXACT_TOOLCHAIN_ORIGIN", &origin);
            env::set_var("EXACT_TOOLCHAIN_AIRGAPPED_ORIGIN", &origin);
        }
        let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
        let (op, r) = parse_line(&grammar(), &args, &root).unwrap();
        compare(op.handler, &r);
        if i == 2 {
            fs::remove_file(root.join("root.1.txt")).unwrap();
        }
        let mut files = fs::read_dir(&root)
            .unwrap()
            .map(|f| f.unwrap().file_name())
            .collect::<Vec<_>>();
        if i < 3 {
            assert!(files.is_empty())
        } else {
            assert_eq!(files.len(), 1);
            assert_eq!(files.pop().unwrap(), "origin");
            assert!(fs::read_dir(root.join("origin")).unwrap().next().is_none());
        }
    }
    env::remove_var("EXACT_TOOLCHAIN_ORIGIN");
    env::remove_var("EXACT_TOOLCHAIN_AIRGAPPED_ORIGIN");
    let handler = operation("update").unwrap().handler;
    let mut x = 0xd24bc9f6d9fc45e5u64;
    for _ in 0..1_000_000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let r = Request {
            verb: "update",
            host: None,
            target: None,
            flags: [
                ("check", x & 1 != 0),
                ("releases", x & 2 != 0),
                ("all-pages", x & 4 != 0),
            ]
            .into(),
            args: [(
                "trust-root",
                (x & 8 != 0).then(|| Arg::Path(format!("{:x}", x).into())),
            )]
            .into(),
            argv: vec![],
            cwd: root.clone(),
        };
        compare(handler, &r);
    }
    println!("4 1000000");
}
