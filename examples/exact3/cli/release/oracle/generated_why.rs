#![allow(dead_code, unused_imports)]
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
mod parse;
mod stock;
mod why;
use exact_op::{Arg, Request};
use std::{env, fs};

fn main() {
    let mut x = 0x5a94830b7c6ed52bu64;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x as usize
    };
    let tokens: &[&[u8]] = &[
        b"/",
        b"///",
        b".",
        b"..",
        b"./",
        b"../",
        b"",
        b"a",
        b"b",
        b"\xff",
        b"\xe3\x80",
        "☀".as_bytes(),
        b":",
        b"\\",
        b"...",
        b".hidden",
        b" ",
    ];
    let mut roots = 0;
    let mut requests = 0;
    for _ in 0..1_000_000 {
        let mut data = Vec::new();
        for _ in 0..next() % 11 {
            data.extend_from_slice(tokens[next() % tokens.len()]);
        }
        let expected = stock::select(Some(&data), Some("source"), || unreachable!());
        let actual = why::select(Some(&data), Some("source"), || unreachable!());
        assert_eq!(expected, actual, "{data:?}");
        roots += usize::from(actual.is_ok());
        let subject = String::from_utf8_lossy(&data);
        let (host, property) = (next() % 5 == 0, next() % 7 == 0);
        let route = stock::route(&subject, host, property);
        assert_eq!(route, why::route(&subject, host, property));
        requests += usize::from(route.is_some());
    }
    let cwd = env::current_dir().unwrap().join("why-root");
    fs::create_dir(&cwd).unwrap();
    fs::create_dir(cwd.join("out")).unwrap();
    let mut calls = 0;
    for pin in ["toolchain/pin", "."] {
        env::set_var("EXACT_TOOLCHAIN_ROOT", pin);
        for app in [false, true] {
            if app {
                fs::write(cwd.join("app.contract"), "").unwrap();
            }
            for target in ["./missing", "./out", "../why-root/out"] {
                let r = Request {
                    verb: "why",
                    target: Some(target.to_owned()),
                    host: None,
                    args: [("property", None::<Arg>)].into(),
                    flags: Default::default(),
                    argv: vec![],
                    cwd: cwd.clone(),
                };
                let a = exact_cli::build_why::why(&r);
                let b = linked::why(&r);
                assert_eq!(
                    (a.result, a.text, a.findings, a.next, a.artifacts),
                    (b.result, b.text, b.findings, b.next, b.artifacts)
                );
                calls += 1;
            }
            if app {
                fs::remove_file(cwd.join("app.contract")).unwrap();
            }
        }
    }
    println!("1000000 {roots} {requests} {calls}");
}
mod linked;
